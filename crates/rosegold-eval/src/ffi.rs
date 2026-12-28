//! `extern rust|c|cpp|lua` calls. Rust, C, and C++ share the C ABI in a
//! library next to the script. Lua runs a source file and calls one global.
//!
//! Scalars are `Int` (`long long`), `Float` (`double`), `Bool` (0 or 1 in a
//! `long long`), and `String` (a UTF-8 C string). `Ptr` is an address the
//! library keeps valid. A struct or class argument is a pointer to 8-byte
//! slots in declaration order. Nested structs and classes are inlined, and
//! inherited class fields come first. An `Array` is a pointer to one element
//! layout per item, not an inline C array. A struct or class result is
//! returned by value: one slot in a register, two slots by the platform ABI
//! (Windows x64 hidden pointer, System V AMD64 register pairs), and larger
//! aggregates through a hidden result pointer (first argument on x86_64,
//! `x8` on AArch64). Homogeneous AArch64 float returns of three or four
//! doubles use SIMD registers. A function result is a C
//! function pointer. A call takes at most six arguments. Callbacks take at
//! most four arguments of `Int`, `Float`, `Ptr`, or `String`. The library path
//! stays relative to the script and cannot contain `..`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use libloading::Library;
use mlua::{Function, Lua, MultiValue, Value as LuaValue};
use rosegold_syntax::FnDecl;

use crate::interp::{Halt, Interp};
use crate::value::{StructData, Value};

const CALLBACK_POOL: usize = 4;
const CALLBACK_SLOTS: usize = 6820;

thread_local! {
    static ACTIVE: RefCell<Vec<*mut Interp>> = const { RefCell::new(Vec::new()) };
}

struct ActiveGuard;

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        ACTIVE.with(|stack| {
            stack.borrow_mut().pop();
        });
    }
}

fn activate_ptr(ptr: *mut Interp) -> ActiveGuard {
    ACTIVE.with(|stack| stack.borrow_mut().push(ptr));
    ActiveGuard
}

unsafe fn interp_mut<'a>(ptr: *mut Interp) -> &'a mut Interp {
    &mut *ptr
}

fn active_interp() -> *mut Interp {
    ACTIVE.with(|stack| {
        stack
            .borrow()
            .last()
            .copied()
            .unwrap_or(std::ptr::null_mut())
    })
}

#[derive(Default)]
pub struct Cache {
    lua_fns: Vec<(PathBuf, mlua::RegistryKey)>,
    libs: HashMap<PathBuf, Rc<Library>>,
    lua: HashMap<PathBuf, Lua>,
    callbacks: Vec<Option<CbSlot>>,
    callback_error: Option<String>,
}

struct CbSlot {
    func: Value,
    ret: u8,
    ret_string: Option<CString>,
}

enum CbArg {
    Int(i64),
    Float(f64),
    Ptr(i64),
    Str(*const c_char),
}

enum CbOut {
    Void,
    Int(i64),
    Float(f64),
    Ptr(i64),
    Str(*const c_char),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Int,
    Float,
    Str,
}

enum Ret {
    Void,
    Int,
    Float,
    Str,
}

struct Arg {
    kind: Kind,
    int: i64,
    float: f64,
    ptr: *const c_char,
    sync: Option<Sync>,
    callback: Option<Value>,
    callback_kinds: Vec<u8>,
    callback_ret: u8,
    callback_slot: Option<usize>,
    as_bool: bool,
}

struct Sync {
    value: Value,
    lay: Lay,
}

#[derive(Clone)]
struct Field {
    name: String,
    lay: Lay,
}

#[derive(Clone)]
enum Lay {
    Scalar(String),
    Struct { name: String, fields: Vec<Field> },
    Array(Box<Lay>),
}

struct Keep {
    strings: Vec<CString>,
    buffers: Vec<Vec<u64>>,
}

struct Writeback {
    buf: Vec<u64>,
    value: Value,
    lay: Lay,
    keep: Keep,
}

struct Prepared {
    items: Vec<Arg>,
    _keep: Vec<CString>,
    writebacks: Vec<Writeback>,
    return_struct: String,
    return_lay: Option<Lay>,
}

/// Two-slot by-value returns. `extern "C"` lets rustc apply the platform ABI:
/// Windows x64 writes through a hidden pointer; System V AMD64 returns INTEGER
/// eightbytes in rax/rdx and SSE eightbytes in xmm0/xmm1.
#[repr(C)]
struct PairII {
    a: i64,
    b: i64,
}

#[repr(C)]
struct PairFF {
    a: f64,
    b: f64,
}

#[repr(C)]
struct PairIF {
    a: i64,
    b: f64,
}

#[repr(C)]
struct PairFI {
    a: f64,
    b: i64,
}

pub fn call(
    ip: &mut Interp,
    func: &FnDecl,
    args: &[Value],
    line: u32,
    col: u32,
) -> Result<Value, Halt> {
    let mut prepared = match prepare(ip, func, args) {
        Ok(prepared) => prepared,
        Err(msg) => return Err(ip.runtime(&msg, line, col)),
    };
    let script = if func.file.is_empty() {
        ip.file.as_str()
    } else {
        func.file.as_str()
    };
    let path = match library_path(script, &func.extern_lib) {
        Ok(path) => path,
        Err(msg) => return Err(ip.runtime(&msg, line, col)),
    };
    // Convert to a raw pointer before the foreign call. Callbacks re-enter the
    // interpreter through ACTIVE, and a live `&mut Interp` across that call
    // would alias the callback's mutable borrow.
    let ip_ptr = ip as *mut Interp;
    unsafe {
        interp_mut(ip_ptr).ffi.callback_error = None;
        let _active = activate_ptr(ip_ptr);
        let result = match func.extern_lang.as_str() {
            "rust" | "c" | "cpp" => call_native_any(
                ip_ptr,
                &path,
                &func.extern_symbol,
                &prepared,
                &func.return_type,
            ),
            "lua" => call_lua(
                ip_ptr,
                &path,
                &func.extern_symbol,
                &mut prepared,
                &func.return_type,
            ),
            other => Err(format!(
                "ffi language must be rust, c, cpp, or lua, got '{other}'"
            )),
        };
        drop(_active);
        let ip = interp_mut(ip_ptr);
        release_callbacks(ip, &prepared);
        let value = match result {
            Ok(value) => value,
            Err(msg) => return Err(ip.runtime(&msg, line, col)),
        };
        if let Err(msg) = sync_writebacks(&mut prepared) {
            return Err(ip.runtime(&msg, line, col));
        }
        if let Some(msg) = ip.ffi.callback_error.take() {
            return Err(ip.runtime(&msg, line, col));
        }
        match decode_return(&func.return_type, value) {
            Ok(value) => Ok(value),
            Err(msg) => Err(ip.runtime(&msg, line, col)),
        }
    }
}

pub(crate) fn call_value(
    ip: &mut Interp,
    name: &str,
    args: &[Value],
    line: u32,
    col: u32,
) -> Result<Value, Halt> {
    if let Some(spec) = name.strip_prefix("#ffi#") {
        return call_native_fn(spec, args).map_err(|msg| ip.runtime(&msg, line, col));
    }
    if let Some(spec) = name.strip_prefix("#lua#") {
        let ip_ptr = ip as *mut Interp;
        let _active = activate_ptr(ip_ptr);
        let result = call_stored_lua(ip_ptr, spec, args);
        drop(_active);
        return result.map_err(|msg| unsafe { interp_mut(ip_ptr).runtime(&msg, line, col) });
    }
    Err(ip.runtime("can only call a function", line, col))
}

fn prepare(ip: &mut Interp, func: &FnDecl, args: &[Value]) -> Result<Prepared, String> {
    if args.len() > 6 {
        return Err("ffi function takes at most 6 arguments".to_string());
    }
    if func.param_types.len() != args.len() {
        return Err("ffi argument count does not match".to_string());
    }
    let mut strings = Vec::new();
    let mut writebacks = Vec::new();
    let mut items = Vec::with_capacity(args.len());
    for (ty, arg) in func.param_types.iter().zip(args) {
        items.push(pack_arg(ip, ty, arg, &mut strings, &mut writebacks)?);
    }
    let return_lay = return_layout(ip, &func.return_type)?;
    let return_struct = if return_lay.is_some() {
        func.return_type.clone()
    } else {
        String::new()
    };
    Ok(Prepared {
        items,
        _keep: strings,
        writebacks,
        return_struct,
        return_lay,
    })
}

fn pack_arg(
    ip: &mut Interp,
    ty: &str,
    arg: &Value,
    strings: &mut Vec<CString>,
    writebacks: &mut Vec<Writeback>,
) -> Result<Arg, String> {
    let blank = Arg {
        kind: Kind::Int,
        int: 0,
        float: 0.0,
        ptr: std::ptr::null(),
        sync: None,
        callback: None,
        callback_kinds: Vec::new(),
        callback_ret: 0,
        callback_slot: None,
        as_bool: false,
    };
    if ty.starts_with("fn(") {
        let Value::FnRef { .. } = arg else {
            return Err("ffi callback expects a function".to_string());
        };
        let (kinds, ret) = callback_shape(ty)?;
        let (ptr, slot) = bind_callback(ip, &kinds, ret, arg.clone())?;
        let mut out = blank;
        out.int = ptr as i64;
        out.callback = Some(arg.clone());
        out.callback_kinds = kinds;
        out.callback_ret = ret;
        out.callback_slot = Some(slot);
        return Ok(out);
    }
    if let Some(lay) = layout_of(ip, ty)? {
        return pack_aggregate(ty, lay, arg, blank, writebacks);
    }
    match (ty, arg) {
        ("Int", Value::Int(n)) => {
            let mut out = blank;
            out.int = *n;
            Ok(out)
        }
        ("Float", Value::Float(n)) => {
            let mut out = blank;
            out.kind = Kind::Float;
            out.float = *n;
            Ok(out)
        }
        ("Float", Value::Int(n)) => {
            let mut out = blank;
            out.kind = Kind::Float;
            out.float = *n as f64;
            Ok(out)
        }
        ("String", Value::String(s)) => {
            let owned = CString::new(s.as_str())
                .map_err(|_| "ffi string cannot contain a zero byte".to_string())?;
            let mut out = blank;
            out.kind = Kind::Str;
            out.ptr = owned.as_ptr();
            strings.push(owned);
            Ok(out)
        }
        ("Ptr", Value::Ptr(p)) => {
            let mut out = blank;
            out.int = *p as i64;
            Ok(out)
        }
        ("Bool", Value::Bool(on)) => {
            let mut out = blank;
            out.int = if *on { 1 } else { 0 };
            out.as_bool = true;
            Ok(out)
        }
        _ => Err(
            "ffi function parameters must be Int, Float, String, Ptr, Bool, an Array of those, a struct or class of those, or a function"
                .to_string(),
        ),
    }
}

fn pack_aggregate(
    ty: &str,
    lay: Lay,
    arg: &Value,
    mut blank: Arg,
    writebacks: &mut Vec<Writeback>,
) -> Result<Arg, String> {
    let mut keep = Keep {
        strings: Vec::new(),
        buffers: Vec::new(),
    };
    let mut buf = Vec::new();
    match &lay {
        Lay::Array(elem) => pack_array(elem, arg, &mut buf, &mut keep)?,
        Lay::Struct { .. } => pack_elem(&lay, arg, &mut buf, &mut keep)?,
        Lay::Scalar(_) => return Err(format!("'{ty}' is not an ffi aggregate")),
    }
    writebacks.push(Writeback {
        buf,
        value: arg.clone(),
        lay: lay.clone(),
        keep,
    });
    let ptr = writebacks.last().unwrap().buf.as_ptr() as usize;
    blank.int = ptr as i64;
    blank.sync = Some(Sync {
        value: arg.clone(),
        lay,
    });
    Ok(blank)
}

fn pack_array(elem: &Lay, arg: &Value, buf: &mut Vec<u64>, keep: &mut Keep) -> Result<(), String> {
    let Value::Array(items) = arg else {
        return Err("ffi argument expects an Array".to_string());
    };
    for item in items.borrow().iter() {
        pack_elem(elem, item, buf, keep)?;
    }
    if buf.is_empty() {
        buf.push(0);
    }
    Ok(())
}

fn pack_elem(lay: &Lay, value: &Value, buf: &mut Vec<u64>, keep: &mut Keep) -> Result<(), String> {
    match lay {
        Lay::Scalar(ty) => {
            let mut slot = 0u64;
            store_scalar(&mut slot, ty, value, keep)?;
            buf.push(slot);
        }
        Lay::Struct { name, fields } => {
            let Value::Struct(rec) = value else {
                return Err(format!("ffi argument expects struct or class {name}"));
            };
            if rec.borrow().name != *name {
                return Err(format!("ffi argument expects struct or class {name}"));
            }
            for field in fields {
                let child = rec
                    .borrow()
                    .fields
                    .get(&field.name)
                    .cloned()
                    .unwrap_or(Value::Void);
                pack_elem(&field.lay, &child, buf, keep)?;
            }
        }
        Lay::Array(elem) => {
            let Value::Array(items) = value else {
                return Err("ffi field expects an Array".to_string());
            };
            let mut side = Vec::new();
            for item in items.borrow().iter() {
                pack_elem(elem, item, &mut side, keep)?;
            }
            if side.is_empty() {
                side.push(0);
            }
            let ptr = side.as_ptr() as u64;
            keep.buffers.push(side);
            buf.push(ptr);
        }
    }
    Ok(())
}

fn store_scalar(slot: &mut u64, ty: &str, value: &Value, keep: &mut Keep) -> Result<(), String> {
    match ty {
        "Int" => {
            let Value::Int(n) = value else {
                return Err("ffi field expects Int".to_string());
            };
            *slot = *n as u64;
        }
        "Float" => {
            let n = match value {
                Value::Float(n) => *n,
                Value::Int(n) => *n as f64,
                _ => return Err("ffi field expects Float".to_string()),
            };
            *slot = n.to_bits();
        }
        "Ptr" => {
            let Value::Ptr(p) = value else {
                return Err("ffi field expects Ptr".to_string());
            };
            *slot = *p as u64;
        }
        "Bool" => {
            let Value::Bool(on) = value else {
                return Err("ffi field expects Bool".to_string());
            };
            *slot = if *on { 1 } else { 0 };
        }
        "String" => {
            let Value::String(s) = value else {
                return Err("ffi field expects String".to_string());
            };
            let owned = CString::new(s.as_str())
                .map_err(|_| "ffi string cannot contain a zero byte".to_string())?;
            *slot = owned.as_ptr() as u64;
            keep.strings.push(owned);
        }
        _ => return Err(format!("ffi field type '{ty}' cannot cross ffi")),
    }
    Ok(())
}

fn abi_ret(ty: &str) -> Result<Ret, String> {
    match ty {
        "" | "Void" => Ok(Ret::Void),
        "Float" => Ok(Ret::Float),
        "String" => Ok(Ret::Str),
        "Int" | "Ptr" | "Bool" => Ok(Ret::Int),
        _ => Err(
            "ffi function must return Int, Float, String, Ptr, Bool, a struct or class of those, a function, or nothing"
                .to_string(),
        ),
    }
}

fn scalar_slot(ty: &str) -> bool {
    matches!(ty, "Int" | "Float" | "String" | "Ptr" | "Bool")
}

fn array_elem_ty(ty: &str) -> Option<String> {
    let rest = ty.strip_prefix("Array[")?.strip_suffix(']')?;
    if rest.is_empty() {
        None
    } else {
        Some(rest.to_string())
    }
}

fn layout_of(ip: &Interp, ty: &str) -> Result<Option<Lay>, String> {
    if scalar_slot(ty) || ty.is_empty() || ty == "Void" || ty.starts_with("fn(") {
        return Ok(None);
    }
    if array_elem_ty(ty).is_some() || ip.ffi_struct_fields(ty).is_some() {
        return Ok(Some(build_lay(ip, ty, &mut Vec::new())?));
    }
    Ok(None)
}

fn return_layout(ip: &Interp, ty: &str) -> Result<Option<Lay>, String> {
    let Some(lay) = layout_of(ip, ty)? else {
        return Ok(None);
    };
    if contains_array(&lay) {
        return Err("ffi struct returned by value cannot contain an array".to_string());
    }
    Ok(Some(lay))
}

fn build_lay(ip: &Interp, ty: &str, stack: &mut Vec<String>) -> Result<Lay, String> {
    if scalar_slot(ty) {
        return Ok(Lay::Scalar(ty.to_string()));
    }
    if let Some(elem) = array_elem_ty(ty) {
        return Ok(Lay::Array(Box::new(build_lay(ip, &elem, stack)?)));
    }
    if ty.starts_with("fn(") {
        return Err(format!("ffi field '{ty}' cannot be a function"));
    }
    if stack.iter().any(|name| name == ty) {
        return Err(format!("ffi struct '{ty}' contains itself"));
    }
    let Some((names, types)) = ip.ffi_struct_fields(ty) else {
        return Err(format!("'{ty}' is not an ffi struct or class"));
    };
    if names.is_empty() {
        return Err(format!("ffi struct or class '{ty}' has no fields"));
    }
    stack.push(ty.to_string());
    let mut fields = Vec::new();
    for (name, field_ty) in names.into_iter().zip(types) {
        fields.push(Field {
            name,
            lay: build_lay(ip, &field_ty, stack)?,
        });
    }
    stack.pop();
    Ok(Lay::Struct {
        name: ty.to_string(),
        fields,
    })
}

fn contains_array(lay: &Lay) -> bool {
    match lay {
        Lay::Array(_) => true,
        Lay::Scalar(_) => false,
        Lay::Struct { fields, .. } => fields.iter().any(|field| contains_array(&field.lay)),
    }
}

fn slot_width(lay: &Lay) -> usize {
    match lay {
        Lay::Scalar(_) | Lay::Array(_) => 1,
        Lay::Struct { fields, .. } => fields.iter().map(|field| slot_width(&field.lay)).sum(),
    }
}

fn only_scalar(lay: &Lay) -> Option<&str> {
    match lay {
        Lay::Scalar(ty) => Some(ty.as_str()),
        Lay::Array(_) => None,
        Lay::Struct { fields, .. } if fields.len() == 1 => only_scalar(&fields[0].lay),
        Lay::Struct { .. } => None,
    }
}

fn load_scalar(bits: u64, ty: &str) -> Result<Value, String> {
    match ty {
        "Int" => Ok(Value::Int(bits as i64)),
        "Float" => Ok(Value::Float(f64::from_bits(bits))),
        "Ptr" => Ok(Value::Ptr(bits as usize)),
        "String" => {
            let ptr = bits as *const c_char;
            if ptr.is_null() {
                Ok(Value::String(String::new()))
            } else {
                c_string(ptr)
            }
        }
        "Bool" => Ok(Value::Bool(bits != 0)),
        _ => Err(format!("ffi field type '{ty}' cannot be read")),
    }
}

fn sync_writebacks(prepared: &mut Prepared) -> Result<(), String> {
    for back in &prepared.writebacks {
        let _keep = &back.keep;
        match &back.lay {
            Lay::Array(elem) => sync_elems(elem, &back.buf, &back.value)?,
            other => {
                let mut dest = back.value.clone();
                sync_place(other, &back.buf, &mut dest)?;
            }
        }
    }
    Ok(())
}

fn sync_elems(elem: &Lay, buf: &[u64], value: &Value) -> Result<(), String> {
    let Value::Array(items) = value else {
        return Ok(());
    };
    let len = items.borrow().len();
    let width = slot_width(elem);
    if width == 0 || len == 0 {
        return Ok(());
    }
    for i in 0..len {
        let mut child = items.borrow()[i].clone();
        sync_place(elem, &buf[i * width..], &mut child)?;
        items.borrow_mut()[i] = child;
    }
    Ok(())
}

fn sync_place(lay: &Lay, slots: &[u64], dest: &mut Value) -> Result<usize, String> {
    match lay {
        Lay::Scalar(ty) => {
            *dest = load_scalar(slots.first().copied().unwrap_or(0), ty)?;
            Ok(1)
        }
        Lay::Struct { fields, .. } => {
            let mut at = 0usize;
            for field in fields {
                let mut child = if let Value::Struct(rec) = &*dest {
                    rec.borrow()
                        .fields
                        .get(&field.name)
                        .cloned()
                        .unwrap_or_else(|| blank_lay(&field.lay))
                } else {
                    blank_lay(&field.lay)
                };
                let n = sync_place(&field.lay, &slots[at..], &mut child)?;
                if let Value::Struct(rec) = &*dest {
                    rec.borrow_mut().fields.insert(field.name.clone(), child);
                }
                at += n;
            }
            Ok(at)
        }
        Lay::Array(elem) => {
            let ptr = slots.first().copied().unwrap_or(0) as *const u64;
            let Value::Array(items) = &*dest else {
                return Err("ffi field expects an Array".to_string());
            };
            let len = items.borrow().len();
            let width = slot_width(elem);
            if len > 0 && width > 0 && !ptr.is_null() {
                let data = unsafe { std::slice::from_raw_parts(ptr, len * width) };
                for i in 0..len {
                    let mut child = items.borrow()[i].clone();
                    sync_place(elem, &data[i * width..], &mut child)?;
                    items.borrow_mut()[i] = child;
                }
            }
            Ok(1)
        }
    }
}

fn blank_lay(lay: &Lay) -> Value {
    match lay {
        Lay::Scalar(ty) => match ty.as_str() {
            "Bool" => Value::Bool(false),
            "Float" => Value::Float(0.0),
            "String" => Value::String(String::new()),
            "Ptr" => Value::Ptr(0),
            _ => Value::Int(0),
        },
        Lay::Array(_) => Value::array(Vec::new()),
        Lay::Struct { name, fields } => {
            let mut data = StructData {
                name: name.clone(),
                order: fields.iter().map(|field| field.name.clone()).collect(),
                fields: HashMap::new(),
                listeners: HashMap::new(),
            };
            for field in fields {
                data.fields
                    .insert(field.name.clone(), blank_lay(&field.lay));
            }
            Value::struc(data)
        }
    }
}

fn value_from_slots(lay: &Lay, slots: &[u64]) -> Result<Value, String> {
    let mut dest = blank_lay(lay);
    sync_place(lay, slots, &mut dest)?;
    Ok(dest)
}

fn decode_return(ty: &str, value: Value) -> Result<Value, String> {
    if matches!(value, Value::Struct(_)) {
        return Ok(value);
    }
    if let Value::FnRef { name, .. } = &value {
        if name.starts_with("#ffi#") || name.starts_with("#lua#") {
            return Ok(value);
        }
    }
    match ty {
        "" | "Void" => Ok(Value::Void),
        "Bool" => match value {
            Value::Int(n) => Ok(Value::Bool(n != 0)),
            Value::Bool(on) => Ok(Value::Bool(on)),
            _ => Err("ffi function did not return a Bool".to_string()),
        },
        "Ptr" => match value {
            Value::Int(n) => Ok(Value::Ptr(n as usize)),
            Value::Ptr(p) => Ok(Value::Ptr(p)),
            _ => Err("ffi function did not return a Ptr".to_string()),
        },
        _ => Ok(value),
    }
}

fn callback_shape(ty: &str) -> Result<(Vec<u8>, u8), String> {
    let Some((params, ret)) = split_fn_type(ty) else {
        return Err("ffi callback type is not a function".to_string());
    };
    if params.len() > 4 {
        return Err("ffi callback takes at most 4 arguments".to_string());
    }
    let mut kinds = Vec::new();
    for param in params {
        kinds.push(scalar_code(&param)?);
    }
    Ok((kinds, return_code(&ret)?))
}

fn split_fn_type(ty: &str) -> Option<(Vec<String>, String)> {
    let rest = ty.strip_prefix("fn(")?;
    let end = rest.find(')')?;
    let params = rest[..end].trim();
    let after = &rest[end + 1..];
    let ret = if let Some(ret) = after.strip_prefix(':') {
        ret.trim().to_string()
    } else if after.trim().is_empty() {
        String::new()
    } else {
        return None;
    };
    let params = if params.is_empty() {
        Vec::new()
    } else {
        params
            .split(',')
            .map(|part| part.trim().to_string())
            .collect()
    };
    Some((params, ret))
}

fn scalar_code(ty: &str) -> Result<u8, String> {
    match ty {
        "Int" => Ok(0),
        "Float" => Ok(1),
        "Ptr" => Ok(2),
        "String" => Ok(3),
        _ => Err("ffi callback arguments must be Int, Float, Ptr, or String".to_string()),
    }
}

fn return_code(ty: &str) -> Result<u8, String> {
    match ty {
        "" | "Void" => Ok(0),
        "Int" => Ok(1),
        "Float" => Ok(2),
        "Ptr" => Ok(3),
        "String" => Ok(4),
        _ => Err("ffi callback must return Int, Float, String, Ptr, or nothing".to_string()),
    }
}

fn callback_sig(kinds: &[u8], ret: u8) -> Option<usize> {
    if kinds.len() > 4 || ret > 4 || kinds.iter().any(|kind| *kind > 3) {
        return None;
    }
    let base = [0usize, 5, 25, 105, 425][kinds.len()];
    let mut index = 0usize;
    for &kind in kinds {
        index = index * 4 + kind as usize;
    }
    Some(base + index * 5 + ret as usize)
}

fn bind_callback(
    ip: &mut Interp,
    kinds: &[u8],
    ret: u8,
    func: Value,
) -> Result<(usize, usize), String> {
    let sig = callback_sig(kinds, ret)
        .ok_or_else(|| "ffi callback shape is not supported".to_string())?;
    if ip.ffi.callbacks.len() < CALLBACK_SLOTS {
        ip.ffi.callbacks.resize_with(CALLBACK_SLOTS, || None);
    }
    for nth in 0..CALLBACK_POOL {
        let slot = sig * CALLBACK_POOL + nth;
        if ip.ffi.callbacks[slot].is_some() {
            continue;
        }
        let ptr = callback_ptr(kinds, ret, nth)
            .ok_or_else(|| "ffi callback shape is not supported".to_string())?;
        ip.ffi.callbacks[slot] = Some(CbSlot {
            func,
            ret,
            ret_string: None,
        });
        return Ok((ptr, slot));
    }
    Err("too many live ffi callbacks of this shape".to_string())
}

fn release_callbacks(ip: &mut Interp, prepared: &Prepared) {
    for item in &prepared.items {
        if let Some(slot) = item.callback_slot {
            if let Some(entry) = ip.ffi.callbacks.get_mut(slot) {
                *entry = None;
            }
        }
    }
}

fn library_path(script: &str, rel: &str) -> Result<PathBuf, String> {
    if rel.is_empty() || rel.contains('\0') {
        return Err("ffi library path is empty".to_string());
    }
    let relative = Path::new(rel);
    if relative.is_absolute() {
        return Err("ffi library must be a relative path next to the script".to_string());
    }
    if relative
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err("ffi library path cannot contain '..'".to_string());
    }
    let dir = Path::new(script)
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let full = dir.join(relative);
    if let Some(found) = resolve_native_library(&full) {
        return Ok(found);
    }
    Err(format!("cannot load ffi library {}", full.display()))
}

fn native_lib_suffix() -> &'static str {
    if cfg!(windows) {
        ".dll"
    } else if cfg!(target_os = "macos") {
        ".dylib"
    } else {
        ".so"
    }
}

fn resolve_native_library(full: &Path) -> Option<PathBuf> {
    if full.is_file() {
        return Some(full.to_path_buf());
    }
    let name = full.file_name()?.to_str()?;
    let lower = name.to_ascii_lowercase();
    let stem = [".dll", ".so", ".dylib"].iter().find_map(|suffix| {
        lower
            .strip_suffix(suffix)
            .map(|_| &name[..name.len() - suffix.len()])
    })?;
    let parent = full.parent().unwrap_or_else(|| Path::new("."));
    let suffix = native_lib_suffix();
    let mapped = parent.join(format!("{stem}{suffix}"));
    if mapped.is_file() {
        return Some(mapped);
    }
    if !cfg!(windows) {
        let prefixed = parent.join(format!("lib{stem}{suffix}"));
        if prefixed.is_file() {
            return Some(prefixed);
        }
    }
    None
}

fn c_string(ptr: *const c_char) -> Result<Value, String> {
    if ptr.is_null() {
        return Err("ffi function returned a null string".to_string());
    }
    let text = unsafe { CStr::from_ptr(ptr) };
    match text.to_str() {
        Ok(s) => Ok(Value::String(s.to_string())),
        Err(_) => Err("ffi string is not utf-8".to_string()),
    }
}

fn missing(symbol: &str, path: &Path, err: libloading::Error) -> String {
    format!(
        "ffi symbol '{symbol}' is missing in {}: {err}",
        path.display()
    )
}

fn call_native_any(
    ip: *mut Interp,
    path: &Path,
    symbol: &str,
    args: &Prepared,
    ty: &str,
) -> Result<Value, String> {
    if ty.starts_with("fn(") {
        let (kinds, retc) = callback_shape(ty)?;
        let value = call_native(ip, path, symbol, args, Ret::Int)?;
        let Value::Int(ptr) = value else {
            return Err("ffi function did not return a function".to_string());
        };
        if ptr == 0 {
            return Err("ffi function returned a null function".to_string());
        }
        let digits: String = kinds.iter().map(|kind| char::from(b'0' + kind)).collect();
        return Ok(Value::fn_ref(format!("#ffi#{ptr}#{digits}#{retc}")));
    }
    if let Some(lay) = &args.return_lay {
        return call_by_value(ip, path, symbol, args, lay);
    }
    let ret = abi_ret(ty)?;
    call_native(ip, path, symbol, args, ret)
}

fn call_by_value(
    ip: *mut Interp,
    path: &Path,
    symbol: &str,
    args: &Prepared,
    lay: &Lay,
) -> Result<Value, String> {
    let slots = slot_width(lay);
    if slots == 0 {
        return Err("ffi struct or class has no fields".to_string());
    }
    if slots == 1 {
        let float = only_scalar(lay) == Some("Float");
        let ret = if float { Ret::Float } else { Ret::Int };
        let value = call_native(ip, path, symbol, args, ret)?;
        let bits = match value {
            Value::Float(n) => n.to_bits(),
            Value::Int(n) => n as u64,
            _ => return Err("ffi function did not return a struct".to_string()),
        };
        return value_from_slots(lay, &[bits]);
    }
    let lib = load_lib(ip, path)?;
    let mut name = symbol.as_bytes().to_vec();
    name.push(0);
    if slots == 2 {
        let class = pair_class(lay)?;
        let pair = dispatch_pair(&lib, &name, symbol, path, class, args)?;
        return value_from_slots(lay, &pair);
    }
    let mut buf = vec![0u64; slots];
    #[cfg(target_arch = "aarch64")]
    {
        call_sret_aarch64(&lib, &name, symbol, path, buf.as_mut_ptr(), args, hfa_float_count(lay))?;
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        dispatch_sret(&lib, &name, symbol, path, buf.as_mut_ptr(), args)?;
    }
    value_from_slots(lay, &buf)
}

#[cfg(target_arch = "aarch64")]
fn hfa_float_count(lay: &Lay) -> i32 {
    let mut slots = Vec::new();
    flatten_scalars(lay, &mut slots);
    if (slots.len() == 3 || slots.len() == 4) && slots.iter().all(|ty| ty == "Float") {
        slots.len() as i32
    } else {
        0
    }
}

#[cfg(target_arch = "aarch64")]
fn call_sret_aarch64(
    lib: &Library,
    name: &[u8],
    symbol: &str,
    path: &Path,
    buf: *mut u64,
    args: &Prepared,
    hfa_n: i32,
) -> Result<(), String> {
    if args.items.len() > 6 {
        return Err("ffi function takes at most 6 arguments".to_string());
    }
    let func = unsafe { lib.get::<unsafe extern "C" fn()>(name) }
        .map_err(|err| missing(symbol, path, err))?;
    let mut kinds = [0i32; 6];
    let mut ints = [0u64; 6];
    let mut floats = [0f64; 6];
    for (i, item) in args.items.iter().enumerate() {
        match item.kind {
            Kind::Float => {
                kinds[i] = 1;
                floats[i] = item.float;
            }
            Kind::Str => {
                kinds[i] = 2;
                ints[i] = item.ptr as u64;
            }
            Kind::Int => {
                kinds[i] = 0;
                ints[i] = item.int as u64;
            }
        }
    }
    unsafe {
        rg_ffi_call_sret_aarch64(
            *func as *const () as *mut std::ffi::c_void,
            buf,
            args.items.len() as i32,
            kinds.as_ptr(),
            ints.as_ptr(),
            floats.as_ptr(),
            hfa_n,
        );
    }
    Ok(())
}

#[cfg(target_arch = "aarch64")]
extern "C" {
    fn rg_ffi_call_sret_aarch64(
        func: *mut std::ffi::c_void,
        buf: *mut u64,
        nargs: i32,
        kinds: *const i32,
        ints: *const u64,
        floats: *const f64,
        hfa_n: i32,
    );
}

fn flatten_scalars(lay: &Lay, out: &mut Vec<String>) {
    match lay {
        Lay::Scalar(ty) => out.push(ty.clone()),
        Lay::Struct { fields, .. } => {
            for field in fields {
                flatten_scalars(&field.lay, out);
            }
        }
        Lay::Array(_) => {}
    }
}

fn pair_class(lay: &Lay) -> Result<u8, String> {
    let mut slots = Vec::new();
    flatten_scalars(lay, &mut slots);
    if slots.len() != 2 {
        return Err("ffi 2-slot return layout is invalid".to_string());
    }
    Ok(match (slots[0] == "Float", slots[1] == "Float") {
        (false, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (true, false) => 3,
    })
}

fn load_lib(ip: *mut Interp, path: &Path) -> Result<Rc<Library>, String> {
    let interp = unsafe { interp_mut(ip) };
    if !interp.ffi.libs.contains_key(path) {
        let lib = unsafe { Library::new(path) }
            .map_err(|err| format!("cannot load ffi library {}: {err}", path.display()))?;
        interp.ffi.libs.insert(path.to_path_buf(), Rc::new(lib));
    }
    Ok(Rc::clone(
        interp
            .ffi
            .libs
            .get(path)
            .expect("library was just inserted"),
    ))
}

fn call_native(
    ip: *mut Interp,
    path: &Path,
    symbol: &str,
    args: &Prepared,
    ret: Ret,
) -> Result<Value, String> {
    let lib = load_lib(ip, path)?;
    let mut name = symbol.as_bytes().to_vec();
    name.push(0);
    let code = match ret {
        Ret::Void => 0,
        Ret::Int => 1,
        Ret::Float => 2,
        Ret::Str => 3,
    };
    dispatch_call(&lib, &name, symbol, path, code, args)
}

fn call_native_fn(spec: &str, args: &[Value]) -> Result<Value, String> {
    let mut parts = spec.split('#');
    let ptr: usize = parts
        .next()
        .unwrap_or("0")
        .parse()
        .map_err(|_| "ffi function pointer is invalid".to_string())?;
    let digits = parts.next().unwrap_or("");
    let ret: u8 = parts
        .next()
        .unwrap_or("0")
        .parse()
        .map_err(|_| "ffi function return is invalid".to_string())?;
    let kinds: Vec<u8> = digits
        .bytes()
        .map(|byte| byte.saturating_sub(b'0'))
        .collect();
    if args.len() != kinds.len() {
        return Err("ffi function argument count does not match".to_string());
    }
    let mut kept = Vec::new();
    let mut cb = Vec::new();
    for (kind, arg) in kinds.iter().zip(args) {
        cb.push(cb_arg(*kind, arg, &mut kept)?);
    }
    let out = call_returned(ptr, &kinds, ret, &cb)
        .ok_or_else(|| "ffi function shape is not supported".to_string())?;
    cb_value(ret, out)
}

fn cb_arg(kind: u8, arg: &Value, kept: &mut Vec<CString>) -> Result<CbArg, String> {
    match kind {
        1 => {
            let n = match arg {
                Value::Float(n) => *n,
                Value::Int(n) => *n as f64,
                _ => return Err("ffi function expects a Float".to_string()),
            };
            Ok(CbArg::Float(n))
        }
        2 => {
            let Value::Ptr(p) = arg else {
                return Err("ffi function expects a Ptr".to_string());
            };
            Ok(CbArg::Ptr(*p as i64))
        }
        3 => {
            let Value::String(s) = arg else {
                return Err("ffi function expects a String".to_string());
            };
            let owned = CString::new(s.as_str())
                .map_err(|_| "ffi string cannot contain a zero byte".to_string())?;
            let ptr = owned.as_ptr();
            kept.push(owned);
            Ok(CbArg::Str(ptr))
        }
        _ => {
            let Value::Int(n) = arg else {
                return Err("ffi function expects an Int".to_string());
            };
            Ok(CbArg::Int(*n))
        }
    }
}

fn cb_value(ret: u8, out: CbOut) -> Result<Value, String> {
    match (ret, out) {
        (0, _) => Ok(Value::Void),
        (1, CbOut::Int(n)) => Ok(Value::Int(n)),
        (2, CbOut::Float(n)) => Ok(Value::Float(n)),
        (3, CbOut::Ptr(n)) => Ok(Value::Ptr(n as usize)),
        (4, CbOut::Str(ptr)) => {
            if ptr.is_null() {
                Ok(Value::String(String::new()))
            } else {
                c_string(ptr)
            }
        }
        _ => Err("ffi function returned an unexpected value".to_string()),
    }
}

fn cached_lua(ip: *mut Interp, path: &Path) -> Result<Lua, String> {
    let interp = unsafe { interp_mut(ip) };
    if !interp.ffi.lua.contains_key(path) {
        let source = std::fs::read_to_string(path)
            .map_err(|err| format!("cannot read lua file {}: {err}", path.display()))?;
        let lua = Lua::new();
        lua.load(&source)
            .exec()
            .map_err(|err| format!("lua error in {}: {err}", path.display()))?;
        interp.ffi.lua.insert(path.to_path_buf(), lua);
    }
    Ok(interp
        .ffi
        .lua
        .get(path)
        .expect("lua state was just inserted")
        .clone())
}

fn call_lua(
    ip: *mut Interp,
    path: &Path,
    symbol: &str,
    args: &mut Prepared,
    ty: &str,
) -> Result<Value, String> {
    let lua = cached_lua(ip, path)?;
    let value = {
        let func: Function = lua
            .globals()
            .get(symbol)
            .map_err(|err| format!("lua function '{symbol}' is missing: {err}"))?;
        let mut multi = MultiValue::new();
        let mut tables: Vec<(Value, mlua::Table, Lay)> = Vec::new();
        for arg in &args.items {
            if let Some(sync) = &arg.sync {
                let LuaValue::Table(table) = lua_lay(&lua, &sync.lay, &sync.value)? else {
                    return Err("ffi aggregate did not become a lua table".to_string());
                };
                tables.push((sync.value.clone(), table.clone(), sync.lay.clone()));
                multi.push_back(LuaValue::Table(table));
                continue;
            }
            if arg.as_bool {
                multi.push_back(LuaValue::Boolean(arg.int != 0));
                continue;
            }
            if let Some(callback) = &arg.callback {
                multi.push_back(lua_callback(
                    &lua,
                    callback.clone(),
                    &arg.callback_kinds,
                    arg.callback_ret,
                )?);
                continue;
            }
            let value = match arg.kind {
                Kind::Int => LuaValue::Integer(arg.int),
                Kind::Float => LuaValue::Number(arg.float),
                Kind::Str => {
                    let text = unsafe { CStr::from_ptr(arg.ptr) };
                    LuaValue::String(
                        lua.create_string(text.to_bytes())
                            .map_err(|err| format!("lua string argument failed: {err}"))?,
                    )
                }
            };
            multi.push_back(value);
        }
        let value: LuaValue = func
            .call(multi)
            .map_err(|err| format!("lua function '{symbol}' failed: {err}"))?;
        for (owner, table, lay) in tables {
            let mut dest = owner;
            apply_lua(&lay, LuaValue::Table(table), &mut dest)?;
        }
        value
    };
    args.writebacks.clear();
    if ty.starts_with("fn(") {
        let LuaValue::Function(func) = value else {
            return Err(format!("lua function '{symbol}' did not return a function"));
        };
        let (kinds, retc) = callback_shape(ty)?;
        let key = lua
            .create_registry_value(func)
            .map_err(|err| format!("lua function result failed: {err}"))?;
        let interp = unsafe { interp_mut(ip) };
        let index = interp.ffi.lua_fns.len();
        interp.ffi.lua_fns.push((path.to_path_buf(), key));
        let digits: String = kinds.iter().map(|kind| char::from(b'0' + kind)).collect();
        return Ok(Value::fn_ref(format!("#lua#{index}#{digits}#{retc}")));
    }
    if let Some(lay) = args.return_lay.clone() {
        let LuaValue::Table(table) = value else {
            return Err(format!(
                "lua function '{symbol}' did not return a table for {}",
                args.return_struct
            ));
        };
        return lua_from_table(&lay, &table);
    }
    if ty == "Bool" {
        return match value {
            LuaValue::Boolean(on) => Ok(Value::Bool(on)),
            LuaValue::Integer(n) => Ok(Value::Bool(n != 0)),
            _ => Err(format!("lua function '{symbol}' did not return a Bool")),
        };
    }
    let ret = abi_ret(ty)?;
    lua_result(symbol, ret, value)
}

fn call_stored_lua(ip: *mut Interp, spec: &str, args: &[Value]) -> Result<Value, String> {
    let mut parts = spec.split('#');
    let index: usize = parts
        .next()
        .unwrap_or("0")
        .parse()
        .map_err(|_| "ffi function is gone".to_string())?;
    let digits = parts.next().unwrap_or("").to_string();
    let ret: u8 = parts
        .next()
        .unwrap_or("0")
        .parse()
        .map_err(|_| "ffi function return is invalid".to_string())?;
    let kinds: Vec<u8> = digits
        .bytes()
        .map(|byte| byte.saturating_sub(b'0'))
        .collect();
    if args.len() != kinds.len() {
        return Err("ffi function argument count does not match".to_string());
    }
    let interp = unsafe { interp_mut(ip) };
    if index >= interp.ffi.lua_fns.len() {
        return Err("ffi function is gone".to_string());
    }
    let path = interp.ffi.lua_fns[index].0.clone();
    let lua = interp
        .ffi
        .lua
        .get(&path)
        .ok_or_else(|| "lua state is gone".to_string())?
        .clone();
    let func: Function = lua
        .registry_value(&interp.ffi.lua_fns[index].1)
        .map_err(|err| format!("lua function is gone: {err}"))?;
    let mut multi = MultiValue::new();
    for (kind, arg) in kinds.iter().zip(args) {
        let ty = match kind {
            1 => "Float",
            2 => "Ptr",
            3 => "String",
            _ => "Int",
        };
        multi.push_back(rg_to_lua(&lua, ty, arg)?);
    }
    let value: LuaValue = func
        .call(multi)
        .map_err(|err| format!("lua function failed: {err}"))?;
    lua_result_code(ret, value)
}

fn lua_result(symbol: &str, ret: Ret, value: LuaValue) -> Result<Value, String> {
    match ret {
        Ret::Void => Ok(Value::Void),
        Ret::Int => match value {
            LuaValue::Integer(n) => Ok(Value::Int(n)),
            LuaValue::Number(n) if n.is_finite() && n.fract() == 0.0 => Ok(Value::Int(n as i64)),
            _ => Err(format!("lua function '{symbol}' did not return an Int")),
        },
        Ret::Float => match value {
            LuaValue::Number(n) => Ok(Value::Float(n)),
            LuaValue::Integer(n) => Ok(Value::Float(n as f64)),
            _ => Err(format!("lua function '{symbol}' did not return a Float")),
        },
        Ret::Str => match value {
            LuaValue::String(s) => s
                .to_str()
                .map(|text| Value::String(text.to_string()))
                .map_err(|_| format!("lua function '{symbol}' returned a non-utf-8 string")),
            _ => Err(format!("lua function '{symbol}' did not return a String")),
        },
    }
}

fn lua_result_code(ret: u8, value: LuaValue) -> Result<Value, String> {
    let kind = match ret {
        0 => Ret::Void,
        2 => Ret::Float,
        4 => Ret::Str,
        3 => {
            return match value {
                LuaValue::Integer(n) => Ok(Value::Ptr(n as usize)),
                _ => Err("lua function did not return a Ptr".to_string()),
            };
        }
        _ => Ret::Int,
    };
    lua_result("ffi", kind, value)
}

fn lua_lay(lua: &Lua, lay: &Lay, value: &Value) -> Result<LuaValue, String> {
    match lay {
        Lay::Scalar(ty) => rg_to_lua(lua, ty, value),
        Lay::Struct { name, fields } => {
            let Value::Struct(rec) = value else {
                return Err(format!("ffi argument expects struct or class {name}"));
            };
            let table = lua
                .create_table()
                .map_err(|err| format!("lua struct table failed: {err}"))?;
            for field in fields {
                let child = rec
                    .borrow()
                    .fields
                    .get(&field.name)
                    .cloned()
                    .unwrap_or(Value::Void);
                table
                    .set(field.name.as_str(), lua_lay(lua, &field.lay, &child)?)
                    .map_err(|err| format!("lua struct field failed: {err}"))?;
            }
            Ok(LuaValue::Table(table))
        }
        Lay::Array(elem) => {
            let Value::Array(items) = value else {
                return Err("ffi argument expects an Array".to_string());
            };
            let table = lua
                .create_table()
                .map_err(|err| format!("lua array table failed: {err}"))?;
            for (i, item) in items.borrow().iter().enumerate() {
                table
                    .set(i + 1, lua_lay(lua, elem, item)?)
                    .map_err(|err| format!("lua array item failed: {err}"))?;
            }
            Ok(LuaValue::Table(table))
        }
    }
}

fn apply_lua(lay: &Lay, value: LuaValue, dest: &mut Value) -> Result<(), String> {
    match lay {
        Lay::Scalar(ty) => {
            *dest = lua_to_rg(ty, value)?;
            Ok(())
        }
        Lay::Struct { fields, .. } => {
            let LuaValue::Table(table) = value else {
                return Err("lua struct result was not a table".to_string());
            };
            for field in fields {
                let got: LuaValue = table
                    .get(field.name.as_str())
                    .map_err(|err| format!("lua struct field '{}' failed: {err}", field.name))?;
                let mut child = if let Value::Struct(rec) = &*dest {
                    rec.borrow()
                        .fields
                        .get(&field.name)
                        .cloned()
                        .unwrap_or_else(|| blank_lay(&field.lay))
                } else {
                    blank_lay(&field.lay)
                };
                apply_lua(&field.lay, got, &mut child)?;
                if let Value::Struct(rec) = &*dest {
                    rec.borrow_mut().fields.insert(field.name.clone(), child);
                }
            }
            Ok(())
        }
        Lay::Array(elem) => {
            let LuaValue::Table(table) = value else {
                return Err("lua array result was not a table".to_string());
            };
            let Value::Array(items) = &*dest else {
                return Ok(());
            };
            let len = items.borrow().len();
            for i in 0..len {
                let got: LuaValue = table
                    .get(i + 1)
                    .map_err(|err| format!("lua array item failed: {err}"))?;
                let mut child = items.borrow()[i].clone();
                apply_lua(elem, got, &mut child)?;
                items.borrow_mut()[i] = child;
            }
            Ok(())
        }
    }
}

fn lua_from_table(lay: &Lay, table: &mlua::Table) -> Result<Value, String> {
    let mut dest = blank_lay(lay);
    apply_lua(lay, LuaValue::Table(table.clone()), &mut dest)?;
    Ok(dest)
}

fn rg_to_lua(lua: &Lua, ty: &str, value: &Value) -> Result<LuaValue, String> {
    if ty == "String" {
        let Value::String(s) = value else {
            return Ok(LuaValue::Nil);
        };
        return lua
            .create_string(s.as_bytes())
            .map(LuaValue::String)
            .map_err(|err| format!("lua string failed: {err}"));
    }
    if ty == "Float" {
        let n = match value {
            Value::Float(n) => *n,
            Value::Int(n) => *n as f64,
            _ => return Ok(LuaValue::Nil),
        };
        return Ok(LuaValue::Number(n));
    }
    if ty == "Ptr" {
        let n = match value {
            Value::Ptr(n) => *n as i64,
            Value::Int(n) => *n,
            _ => return Ok(LuaValue::Nil),
        };
        return Ok(LuaValue::Integer(n));
    }
    if ty == "Bool" {
        let Value::Bool(on) = value else {
            return Ok(LuaValue::Nil);
        };
        return Ok(LuaValue::Boolean(*on));
    }
    match value {
        Value::Int(n) => Ok(LuaValue::Integer(*n)),
        Value::Float(n) => Ok(LuaValue::Number(*n)),
        Value::String(s) => lua
            .create_string(s.as_bytes())
            .map(LuaValue::String)
            .map_err(|err| format!("lua string failed: {err}")),
        Value::Ptr(n) => Ok(LuaValue::Integer(*n as i64)),
        Value::Bool(on) => Ok(LuaValue::Boolean(*on)),
        _ => Ok(LuaValue::Nil),
    }
}

fn lua_to_rg(ty: &str, value: LuaValue) -> Result<Value, String> {
    match value {
        LuaValue::Boolean(on) if ty == "Bool" => Ok(Value::Bool(on)),
        LuaValue::Integer(n) if ty == "Bool" => Ok(Value::Bool(n != 0)),
        LuaValue::Nil if ty == "Bool" => Ok(Value::Bool(false)),
        LuaValue::Integer(n) if ty == "Ptr" => Ok(Value::Ptr(n as usize)),
        LuaValue::Integer(n) if ty == "Float" => Ok(Value::Float(n as f64)),
        LuaValue::Integer(n) => Ok(Value::Int(n)),
        LuaValue::Number(n) if ty == "Int" && n.fract() == 0.0 => Ok(Value::Int(n as i64)),
        LuaValue::Number(n) => Ok(Value::Float(n)),
        LuaValue::String(s) => s
            .to_str()
            .map(|text| Value::String(text.to_string()))
            .map_err(|_| "lua string is not utf-8".to_string()),
        LuaValue::Nil if ty == "String" => Ok(Value::String(String::new())),
        LuaValue::Nil if ty == "Ptr" => Ok(Value::Ptr(0)),
        LuaValue::Boolean(on) if ty == "Int" => Ok(Value::Int(if on { 1 } else { 0 })),
        _ => Err(format!("lua value is not a {ty}")),
    }
}

fn lua_callback(lua: &Lua, func: Value, kinds: &[u8], ret: u8) -> Result<LuaValue, String> {
    let kinds = kinds.to_vec();
    let function = lua
        .create_function(move |lua, vals: MultiValue| -> mlua::Result<LuaValue> {
            let ip = active_interp();
            if ip.is_null() {
                return Err(mlua::Error::external(
                    "ffi callback ran outside an extern call",
                ));
            }
            let got: Vec<LuaValue> = vals.into_iter().collect();
            let mut values = Vec::new();
            for (i, kind) in kinds.iter().enumerate() {
                let ty = match kind {
                    1 => "Float",
                    2 => "Ptr",
                    3 => "String",
                    _ => "Int",
                };
                let value = got.get(i).cloned().unwrap_or(LuaValue::Nil);
                values.push(lua_to_rg(ty, value).map_err(mlua::Error::external)?);
            }
            let interp = unsafe { &mut *ip };
            match interp.call_fn_value(func.clone(), values, 1, 1) {
                Ok(value) => lua_callback_out(lua, ret, &value),
                Err(halt) => {
                    let msg = halt_text(halt);
                    interp.ffi.callback_error = Some(msg.clone());
                    Err(mlua::Error::external(msg))
                }
            }
        })
        .map_err(|err| format!("lua callback failed: {err}"))?;
    Ok(LuaValue::Function(function))
}

fn lua_callback_out(lua: &Lua, ret: u8, value: &Value) -> mlua::Result<LuaValue> {
    if ret == 0 {
        return Ok(LuaValue::Nil);
    }
    let ty = match ret {
        2 => "Float",
        3 => "Ptr",
        4 => "String",
        _ => "Int",
    };
    rg_to_lua(lua, ty, value).map_err(mlua::Error::external)
}

fn halt_text(halt: Halt) -> String {
    match halt {
        Halt::Runtime(msg) => msg,
        Halt::Throw { value, .. } => format!("ffi callback threw {}", value.to_print()),
    }
}

fn callback_fire(slot: usize, args: &[CbArg]) -> CbOut {
    let ip = active_interp();
    if ip.is_null() {
        return CbOut::Int(0);
    }
    unsafe { fire_callback(ip, slot, args) }
}

unsafe fn fire_callback(ip: *mut Interp, slot: usize, args: &[CbArg]) -> CbOut {
    let interp = &mut *ip;
    let Some(saved) = interp
        .ffi
        .callbacks
        .get(slot)
        .and_then(|item| item.as_ref())
    else {
        interp.ffi.callback_error = Some("ffi callback is not active".to_string());
        return CbOut::Int(0);
    };
    let func = saved.func.clone();
    let ret = saved.ret;
    let mut values = Vec::new();
    for arg in args {
        match arg {
            CbArg::Int(n) => values.push(Value::Int(*n)),
            CbArg::Float(n) => values.push(Value::Float(*n)),
            CbArg::Ptr(n) => values.push(Value::Ptr(*n as usize)),
            CbArg::Str(ptr) => {
                if ptr.is_null() {
                    values.push(Value::String(String::new()));
                } else {
                    match CStr::from_ptr(*ptr).to_str() {
                        Ok(text) => values.push(Value::String(text.to_string())),
                        Err(_) => {
                            interp.ffi.callback_error =
                                Some("ffi callback string is not utf-8".to_string());
                            return CbOut::Int(0);
                        }
                    }
                }
            }
        }
    }
    match interp.call_fn_value(func, values, 1, 1) {
        Ok(value) => encode_callback(interp, slot, ret, value),
        Err(halt) => {
            interp.ffi.callback_error = Some(halt_text(halt));
            CbOut::Int(0)
        }
    }
}

fn encode_callback(ip: &mut Interp, slot: usize, ret: u8, value: Value) -> CbOut {
    match ret {
        0 => CbOut::Void,
        2 => match value {
            Value::Float(n) => CbOut::Float(n),
            Value::Int(n) => CbOut::Float(n as f64),
            _ => {
                ip.ffi.callback_error = Some("ffi callback did not return a Float".to_string());
                CbOut::Float(0.0)
            }
        },
        3 => match value {
            Value::Ptr(p) => CbOut::Ptr(p as i64),
            Value::Int(n) => CbOut::Ptr(n),
            _ => {
                ip.ffi.callback_error = Some("ffi callback did not return a Ptr".to_string());
                CbOut::Ptr(0)
            }
        },
        4 => match value {
            Value::String(text) => match CString::new(text) {
                Ok(owned) => {
                    let ptr = owned.as_ptr();
                    if let Some(Some(saved)) = ip.ffi.callbacks.get_mut(slot) {
                        saved.ret_string = Some(owned);
                    }
                    CbOut::Str(ptr)
                }
                Err(_) => {
                    ip.ffi.callback_error =
                        Some("ffi callback string contains a zero byte".to_string());
                    CbOut::Str(std::ptr::null())
                }
            },
            _ => {
                ip.ffi.callback_error = Some("ffi callback did not return a String".to_string());
                CbOut::Str(std::ptr::null())
            }
        },
        _ => match value {
            Value::Int(n) => CbOut::Int(n),
            _ => {
                ip.ffi.callback_error = Some("ffi callback did not return an Int".to_string());
                CbOut::Int(0)
            }
        },
    }
}

include!(concat!(env!("OUT_DIR"), "/ffi_cb.rs"));
include!(concat!(env!("OUT_DIR"), "/ffi_call.rs"));

#[cfg(test)]
mod tests {
    use super::{native_c_script, native_script, run_c, run_in};
    use crate::interp::run_source;

    fn run_lua(source_lua: &str, script: &str) -> crate::interp::Outcome {
        let dir = std::env::temp_dir().join(format!(
            "rg-ffi-lua-{}-{}",
            std::process::id(),
            script.len()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("add.lua"), source_lua).unwrap();
        let path = dir.join("main.rg");
        let outcome = run_source(script, &path.display().to_string(), &[]);
        let _ = std::fs::remove_dir_all(&dir);
        outcome
    }

    #[test]
    fn dll_name_resolves_platform_library() {
        let dir = std::env::temp_dir().join(format!("rg-ffi-suffix-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lib = dir.join(super::native_lib_name());
        let rs = dir.join("native.rs");
        std::fs::write(
            &rs,
            "#[no_mangle]\npub extern \"C\" fn add(a: i64, b: i64) -> i64 { a + b }\n",
        )
        .unwrap();
        let out = std::process::Command::new("rustc")
            .args([
                "--crate-type",
                "cdylib",
                "-o",
                &lib.display().to_string(),
                &rs.display().to_string(),
            ])
            .output()
            .expect("rustc");
        assert!(
            out.status.success(),
            "rustc failed\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let path = dir.join("main.rg");
        let outcome = run_source(
            "extern rust \"native.dll\" \"add\" fn add(a: Int, b: Int): Int;\nfn main(): Int {\n    print(add(2, 3));\n    return 0;\n}\n",
            &path.display().to_string(),
            &[],
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "5\n");
    }

    #[test]
    fn lua_file_adds() {
        let outcome = run_lua(
            "function add(a, b)\n  return a + b + 4\nend\n",
            "extern lua \"add.lua\" \"add\" fn lua_add(a: Int, b: Int): Int;\nfn main(): Int {\n    print(lua_add(2, 3));\n    return 0;\n}\n",
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "9\n");
    }

    #[test]
    fn lua_string_float_and_void() {
        let outcome = run_lua(
            "function label(s)\n  return \"lua \" .. s\nend\nfunction half(n)\n  return n / 2\nend\nfunction mark()\nend\n",
            "extern lua \"add.lua\" \"label\" fn label(s: String): String;\nextern lua \"add.lua\" \"half\" fn half(n: Float): Float;\nextern lua \"add.lua\" \"mark\" fn mark();\nfn main(): Int {\n    print(label(\"hi\"));\n    print(half(1.0));\n    mark();\n    print(\"void\");\n    return 0;\n}\n",
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "lua hi\n0.5\nvoid\n");
    }

    #[test]
    fn lua_nested_array_bool_and_wide_call() {
        let outcome = run_lua(
            "function lift(p, dz)\n  p.p.y = p.p.y + dz\n  p.z = p.z + 1\nend\nfunction bump(ps, n)\n  for i = 1, n do\n    ps[i].x = ps[i].x + 1\n  end\nend\nfunction when(on, n)\n  if on then return n else return 0 end\nend\nfunction sum5(a, b, c, d, e)\n  return a + b + c + d + e\nend\nfunction apply4(f, a)\n  return f(a, a + 1, a + 2, a + 3)\nend\n",
            "struct Point { x: Int; y: Int; }\nstruct Point3 { p: Point; z: Int; }\nextern lua \"add.lua\" \"lift\" fn lift(p: Point3, dz: Int);\nextern lua \"add.lua\" \"bump\" fn bump(ps: Array[Point], n: Int);\nextern lua \"add.lua\" \"when\" fn when(on: Bool, n: Int): Int;\nextern lua \"add.lua\" \"sum5\" fn sum5(a: Int, b: Int, c: Int, d: Int, e: Int): Int;\nextern lua \"add.lua\" \"apply4\" fn apply4(f: fn(Int, Int, Int, Int): Int, a: Int): Int;\nfn add4(a: Int, b: Int, c: Int, d: Int): Int { return a + b + c + d; }\nfn main(): Int {\n    var q = Point3 { p: Point { x: 1, y: 2 }, z: 3 };\n    lift(q, 4);\n    print(q.p.y);\n    print(q.z);\n    var ps = [Point { x: 1, y: 0 }, Point { x: 3, y: 0 }];\n    bump(ps, 2);\n    print(ps[0].x);\n    print(ps[1].x);\n    print(when(true, 7));\n    print(when(false, 7));\n    print(sum5(1, 2, 3, 4, 5));\n    print(apply4(add4, 1));\n    return 0;\n}\n",
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "6\n4\n2\n4\n7\n0\n15\n10\n");
    }

    #[test]
    fn native_layout_bool_class_and_return() {
        let outcome = run_in(super::NATIVE_RS, &native_script());
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "6\n4\n2\n4\n8\n9\n5\n15\n7\n0\n2\ntrue\n11\n1.5\n2.5\n3\n4.5\n5.5\n6\n7\n8\n9\n12\n"
        );
    }

    #[test]
    fn native_c_two_slot_and_wide_returns() {
        let Some(outcome) = run_c(super::NATIVE_C, &native_c_script()) else {
            return;
        };
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "8\n9\n1.5\n2.5\n3\n4.5\n7\n8\n9\n");
    }

    #[test]
    fn callback_can_reenter_extern_and_mutate_interp() {
        let src = r#"
#include <stdint.h>
#ifdef _WIN32
#define RG_EXPORT __declspec(dllexport)
#else
#define RG_EXPORT
#endif
typedef long long (*RgUn)(long long);
RG_EXPORT long long apply1(RgUn fn, long long n) { return fn(n); }
RG_EXPORT long long add1(long long n) { return n + 1; }
"#;
        let script = r#"
extern c "native_c.dll" "apply1" fn apply1(f: fn(Int): Int, n: Int): Int;
extern c "native_c.dll" "add1" fn add1(n: Int): Int;
fn bump(n: Int): Int {
    var xs = [n, n];
    print(xs);
    return add1(n);
}
fn main(): Int {
    print(apply1(bump, 4));
    return 0;
}
"#
        .replace(
            "native_c.dll",
            &super::native_lib_name().replace("native.", "native_c."),
        );
        let Some(outcome) = run_c(src, &script) else {
            return;
        };
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "[4, 4]\n5\n");
    }
}

#[cfg(test)]
fn native_lib_name() -> &'static str {
    if cfg!(windows) {
        "native.dll"
    } else if cfg!(target_os = "macos") {
        "native.dylib"
    } else {
        "native.so"
    }
}

#[cfg(test)]
fn native_script() -> String {
    NATIVE_RG.replace("native.dll", native_lib_name())
}

#[cfg(test)]
fn native_c_script() -> String {
    NATIVE_C_RG.replace(
        "native_c.dll",
        &native_lib_name().replace("native.", "native_c."),
    )
}

#[cfg(test)]
fn run_in(rust_src: &str, script: &str) -> crate::interp::Outcome {
    let dir = std::env::temp_dir().join(format!("rg-ffi-native-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rs = dir.join("native.rs");
    let lib = dir.join(native_lib_name());
    std::fs::write(&rs, rust_src).unwrap();
    let out = std::process::Command::new("rustc")
        .args([
            "--crate-type",
            "cdylib",
            "-o",
            &lib.display().to_string(),
            &rs.display().to_string(),
        ])
        .output()
        .expect("rustc");
    assert!(
        out.status.success(),
        "rustc failed\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let path = dir.join("main.rg");
    let outcome = crate::interp::run_source(script, &path.display().to_string(), &[]);
    let _ = std::fs::remove_dir_all(&dir);
    outcome
}

#[cfg(test)]
fn run_c(c_src: &str, script: &str) -> Option<crate::interp::Outcome> {
    let dir = std::env::temp_dir().join(format!(
        "rg-ffi-native-c-{}-{}-{}",
        std::process::id(),
        c_src.len(),
        script.len()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("native_c.c");
    let lib = dir.join(native_lib_name().replace("native.", "native_c."));
    std::fs::write(&src, c_src).unwrap();
    let compilers: &[&str] = if cfg!(windows) {
        &["clang", "gcc"]
    } else {
        &["clang", "cc", "gcc"]
    };
    let mut compiled = None;
    for compiler in compilers {
        let mut cmd = std::process::Command::new(compiler);
        cmd.args(["-shared", "-O0", "-o"])
            .arg(lib.display().to_string())
            .arg(src.display().to_string());
        if !cfg!(windows) {
            cmd.arg("-fPIC");
        }
        match cmd.output() {
            Ok(out) if out.status.success() => {
                compiled = Some(out);
                break;
            }
            Ok(_) | Err(_) => continue,
        }
    }
    if compiled.is_none() {
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    }
    let path = dir.join("main.rg");
    let outcome = crate::interp::run_source(script, &path.display().to_string(), &[]);
    let _ = std::fs::remove_dir_all(&dir);
    Some(outcome)
}

#[cfg(test)]
const NATIVE_RS: &str = r#"
#[repr(C)]
pub struct Point { pub x: i64, pub y: i64 }
#[repr(C)]
pub struct Point3 { pub p: Point, pub z: i64 }
#[repr(C)]
pub struct Button { pub id: i64, pub on: i64 }
#[repr(C)]
pub struct Vec2 { pub x: f64, pub y: f64 }
#[repr(C)]
pub struct Mixed { pub n: i64, pub f: f64 }
#[repr(C)]
pub struct Mixed2 { pub f: f64, pub n: i64 }
#[repr(C)]
pub struct OneFloat { pub x: f64 }

#[no_mangle]
pub extern "C" fn lift(p: *mut Point3, dz: i64) {
    unsafe { (*p).p.y += dz; (*p).z += 1; }
}
#[no_mangle]
pub extern "C" fn bump_all(ps: *mut Point, n: i64) {
    let n = n.max(0) as usize;
    for i in 0..n {
        unsafe { (*ps.add(i)).x += 1; }
    }
}
#[no_mangle]
pub extern "C" fn make_point(x: i64, y: i64) -> Point { Point { x, y } }
#[no_mangle]
pub extern "C" fn make_vec2(x: f64, y: f64) -> Vec2 { Vec2 { x, y } }
#[no_mangle]
pub extern "C" fn make_mixed(n: i64, f: f64) -> Mixed { Mixed { n, f } }
#[no_mangle]
pub extern "C" fn make_mixed2(f: f64, n: i64) -> Mixed2 { Mixed2 { f, n } }
#[no_mangle]
pub extern "C" fn make_point3(x: i64, y: i64, z: i64) -> Point3 {
    Point3 { p: Point { x, y }, z }
}
#[no_mangle]
pub extern "C" fn make_one_float(x: f64) -> OneFloat { OneFloat { x } }
extern "C" fn c_bin(a: i64, b: i64) -> i64 { a + b }
#[no_mangle]
pub extern "C" fn bin_add() -> extern "C" fn(i64, i64) -> i64 { c_bin }
#[no_mangle]
pub extern "C" fn sum5(a: i64, b: i64, c: i64, d: i64, e: i64) -> i64 { a + b + c + d + e }
#[no_mangle]
pub extern "C" fn when_on(on: i64, n: i64) -> i64 { if on != 0 { n } else { 0 } }
#[no_mangle]
pub extern "C" fn press(b: *mut Button) {
    unsafe { (*b).id += 1; (*b).on = 1; }
}
static mut BOX: i64 = 0;
#[no_mangle]
pub extern "C" fn box_int(n: i64) -> *mut i64 {
    unsafe { BOX = n; &mut BOX }
}
#[no_mangle]
pub extern "C" fn unbox_int(p: *mut i64) -> i64 { unsafe { *p } }
"#;

#[cfg(test)]
const NATIVE_RG: &str = r#"
struct Point { x: Int; y: Int; }
struct Point3 { p: Point; z: Int; }
struct Vec2 { x: Float; y: Float; }
struct Mixed { n: Int; f: Float; }
struct Mixed2 { f: Float; n: Int; }
struct OneFloat { x: Float; }
class Widget { var id: Int = 0; }
class Button extends Widget { var on: Bool = false; }
extern rust "native.dll" "lift" fn lift(p: Point3, dz: Int);
extern rust "native.dll" "bump_all" fn bump_all(ps: Array[Point], n: Int);
extern rust "native.dll" "make_point" fn make_point(x: Int, y: Int): Point;
extern rust "native.dll" "bin_add" fn bin_add(): fn(Int, Int): Int;
extern rust "native.dll" "sum5" fn sum5(a: Int, b: Int, c: Int, d: Int, e: Int): Int;
extern rust "native.dll" "when_on" fn when_on(on: Bool, n: Int): Int;
extern rust "native.dll" "press" fn press(b: Button);
extern rust "native.dll" "box_int" fn box_int(n: Int): Ptr;
extern rust "native.dll" "unbox_int" fn unbox_int(p: Ptr): Int;
extern rust "native.dll" "make_vec2" fn make_vec2(x: Float, y: Float): Vec2;
extern rust "native.dll" "make_mixed" fn make_mixed(n: Int, f: Float): Mixed;
extern rust "native.dll" "make_mixed2" fn make_mixed2(f: Float, n: Int): Mixed2;
extern rust "native.dll" "make_point3" fn make_point3(x: Int, y: Int, z: Int): Point3;
extern rust "native.dll" "make_one_float" fn make_one_float(x: Float): OneFloat;
fn main(): Int {
    var q = Point3 { p: Point { x: 1, y: 2 }, z: 3 };
    lift(q, 4);
    print(q.p.y);
    print(q.z);
    var ps = [Point { x: 1, y: 0 }, Point { x: 3, y: 0 }];
    bump_all(ps, 2);
    print(ps[0].x);
    print(ps[1].x);
    var made = make_point(8, 9);
    print(made.x);
    print(made.y);
    print(bin_add()(2, 3));
    print(sum5(1, 2, 3, 4, 5));
    print(when_on(true, 7));
    print(when_on(false, 7));
    var b = Button { id: 1, on: false };
    press(b);
    print(b.id);
    print(b.on);
    print(unbox_int(box_int(11)));
    var v = make_vec2(1.5, 2.5);
    print(v.x);
    print(v.y);
    var m = make_mixed(3, 4.5);
    print(m.n);
    print(m.f);
    var m2 = make_mixed2(5.5, 6);
    print(m2.f);
    print(m2.n);
    var p3 = make_point3(7, 8, 9);
    print(p3.p.x);
    print(p3.p.y);
    print(p3.z);
    print(make_one_float(12.0).x);
    return 0;
}
"#;

#[cfg(test)]
const NATIVE_C: &str = r#"
#include <stdint.h>
#ifdef _WIN32
#define RG_EXPORT __declspec(dllexport)
#else
#define RG_EXPORT
#endif

typedef struct { int64_t x; int64_t y; } Point;
typedef struct { double x; double y; } Vec2;
typedef struct { int64_t n; double f; } Mixed;
typedef struct { Point p; int64_t z; } Point3;

RG_EXPORT Point make_point(int64_t x, int64_t y) {
    Point p; p.x = x; p.y = y; return p;
}
RG_EXPORT Vec2 make_vec2(double x, double y) {
    Vec2 v; v.x = x; v.y = y; return v;
}
RG_EXPORT Mixed make_mixed(int64_t n, double f) {
    Mixed m; m.n = n; m.f = f; return m;
}
RG_EXPORT Point3 make_point3(int64_t x, int64_t y, int64_t z) {
    Point3 p; p.p.x = x; p.p.y = y; p.z = z; return p;
}
"#;

#[cfg(test)]
const NATIVE_C_RG: &str = r#"
struct Point { x: Int; y: Int; }
struct Vec2 { x: Float; y: Float; }
struct Mixed { n: Int; f: Float; }
struct Point3 { p: Point; z: Int; }
extern c "native_c.dll" "make_point" fn make_point(x: Int, y: Int): Point;
extern c "native_c.dll" "make_vec2" fn make_vec2(x: Float, y: Float): Vec2;
extern c "native_c.dll" "make_mixed" fn make_mixed(n: Int, f: Float): Mixed;
extern c "native_c.dll" "make_point3" fn make_point3(x: Int, y: Int, z: Int): Point3;
fn main(): Int {
    var p = make_point(8, 9);
    print(p.x);
    print(p.y);
    var v = make_vec2(1.5, 2.5);
    print(v.x);
    print(v.y);
    var m = make_mixed(3, 4.5);
    print(m.n);
    print(m.f);
    var p3 = make_point3(7, 8, 9);
    print(p3.p.x);
    print(p3.p.y);
    print(p3.z);
    return 0;
}
"#;
