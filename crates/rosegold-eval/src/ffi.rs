//! `extern rust|c|cpp|lua` calls. Rust, C, and C++ share the C ABI in a
//! library next to the script. Lua runs a source file and calls one global.
//! Arguments and results are `Int` (`long long` / integer), `Float`
//! (`double`), `String` (a UTF-8 C string), or no return value.

use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use std::path::{Component, Path, PathBuf};

use libloading::Library;
use mlua::{Function, Lua, MultiValue, Value as LuaValue};
use rosegold_syntax::FnDecl;

use crate::interp::{Halt, Interp};
use crate::value::Value;

#[derive(Default)]
pub struct Cache {
    libs: HashMap<PathBuf, Library>,
    lua: HashMap<PathBuf, Lua>,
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
}

struct Prepared {
    items: Vec<Arg>,
    _keep: Vec<CString>,
}

pub fn call(
    ip: &mut Interp,
    func: &FnDecl,
    args: &[Value],
    line: u32,
    col: u32,
) -> Result<Value, Halt> {
    let prepared = match prepare(args) {
        Ok(prepared) => prepared,
        Err(msg) => return Err(ip.runtime(&msg, line, col)),
    };
    let ret = match return_kind(&func.return_type) {
        Ok(ret) => ret,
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
    let result = match func.extern_lang.as_str() {
        "rust" | "c" | "cpp" => call_native(ip, &path, &func.extern_symbol, &prepared, ret),
        "lua" => call_lua(ip, &path, &func.extern_symbol, &prepared, ret),
        other => Err(format!(
            "ffi language must be rust, c, cpp, or lua, got '{other}'"
        )),
    };
    match result {
        Ok(value) => Ok(value),
        Err(msg) => Err(ip.runtime(&msg, line, col)),
    }
}

fn prepare(args: &[Value]) -> Result<Prepared, String> {
    if args.len() > 4 {
        return Err("ffi function takes at most 4 arguments".to_string());
    }
    let mut strings = Vec::new();
    let mut specs = Vec::with_capacity(args.len());
    for arg in args {
        match arg {
            Value::Int(n) => specs.push((Kind::Int, *n, 0.0, 0)),
            Value::Float(n) => specs.push((Kind::Float, 0, *n, 0)),
            Value::String(s) => {
                let owned = CString::new(s.as_str())
                    .map_err(|_| "ffi string cannot contain a zero byte".to_string())?;
                let index = strings.len();
                strings.push(owned);
                specs.push((Kind::Str, 0, 0.0, index));
            }
            _ => {
                return Err("ffi function parameters must be Int, Float, or String".to_string());
            }
        }
    }
    let ptrs: Vec<*const c_char> = strings.iter().map(|s| s.as_ptr()).collect();
    let items = specs
        .into_iter()
        .map(|(kind, int, float, index)| Arg {
            kind,
            int,
            float,
            ptr: if kind == Kind::Str {
                ptrs[index]
            } else {
                std::ptr::null()
            },
        })
        .collect();
    Ok(Prepared {
        items,
        _keep: strings,
    })
}

fn return_kind(ty: &str) -> Result<Ret, String> {
    match ty {
        "" | "Void" => Ok(Ret::Void),
        "Int" => Ok(Ret::Int),
        "Float" => Ok(Ret::Float),
        "String" => Ok(Ret::Str),
        _ => Err("ffi function must return Int, Float, String, or nothing".to_string()),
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
    if !full.is_file() {
        return Err(format!("cannot load ffi library {}", full.display()));
    }
    Ok(full)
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

macro_rules! kind_of {
    (Int) => {
        Kind::Int
    };
    (Float) => {
        Kind::Float
    };
    (Str) => {
        Kind::Str
    };
}
macro_rules! ctype {
    (Int) => {
        i64
    };
    (Float) => {
        f64
    };
    (Str) => {
        *const c_char
    };
}
macro_rules! pick {
    ($args:expr, 0, Int) => {
        $args.items[0].int
    };
    ($args:expr, 0, Float) => {
        $args.items[0].float
    };
    ($args:expr, 0, Str) => {
        $args.items[0].ptr
    };
    ($args:expr, 1, Int) => {
        $args.items[1].int
    };
    ($args:expr, 1, Float) => {
        $args.items[1].float
    };
    ($args:expr, 1, Str) => {
        $args.items[1].ptr
    };
    ($args:expr, 2, Int) => {
        $args.items[2].int
    };
    ($args:expr, 2, Float) => {
        $args.items[2].float
    };
    ($args:expr, 2, Str) => {
        $args.items[2].ptr
    };
    ($args:expr, 3, Int) => {
        $args.items[3].int
    };
    ($args:expr, 3, Float) => {
        $args.items[3].float
    };
    ($args:expr, 3, Str) => {
        $args.items[3].ptr
    };
}

macro_rules! matches_sig {
    ($args:expr, $($t:ident),*) => {{
        let kinds: &[Kind] = &[$(kind_of!($t)),*];
        $args.items.len() == kinds.len()
            && $args.items.iter().zip(kinds).all(|(arg, kind)| arg.kind == *kind)
    }};
    ($args:expr,) => {{
        $args.items.is_empty()
    }};
}

macro_rules! invoke {
    ($lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $($ty:ty : $val:expr),*) => {{
        match $ret {
            Ret::Void => {
                let func = unsafe { $lib.get::<unsafe extern "C" fn($($ty),*)>($name) }
                    .map_err(|err| missing($symbol, $path, err))?;
                unsafe { func($($val),*) };
                return Ok(Value::Void);
            }
            Ret::Int => {
                let func = unsafe { $lib.get::<unsafe extern "C" fn($($ty),*) -> i64>($name) }
                    .map_err(|err| missing($symbol, $path, err))?;
                return Ok(Value::Int(unsafe { func($($val),*) }));
            }
            Ret::Float => {
                let func = unsafe { $lib.get::<unsafe extern "C" fn($($ty),*) -> f64>($name) }
                    .map_err(|err| missing($symbol, $path, err))?;
                return Ok(Value::Float(unsafe { func($($val),*) }));
            }
            Ret::Str => {
                let func = unsafe {
                    $lib.get::<unsafe extern "C" fn($($ty),*) -> *const c_char>($name)
                }
                .map_err(|err| missing($symbol, $path, err))?;
                return c_string(unsafe { func($($val),*) });
            }
        }
    }};
}

macro_rules! dispatch_sigs {
    ($lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr) => {
        dispatch_sigs!(@0 $lib, $name, $symbol, $path, $ret, $args);
    };
    (@0 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr) => {
        dispatch_sigs!(@arm0 $lib, $name, $symbol, $path, $ret, $args);
        dispatch_sigs!(@1 $lib, $name, $symbol, $path, $ret, $args, Int);
        dispatch_sigs!(@1 $lib, $name, $symbol, $path, $ret, $args, Float);
        dispatch_sigs!(@1 $lib, $name, $symbol, $path, $ret, $args, Str);
    };
    (@1 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident) => {
        dispatch_sigs!(@arm1 $lib, $name, $symbol, $path, $ret, $args, $a);
        dispatch_sigs!(@2 $lib, $name, $symbol, $path, $ret, $args, $a, Int);
        dispatch_sigs!(@2 $lib, $name, $symbol, $path, $ret, $args, $a, Float);
        dispatch_sigs!(@2 $lib, $name, $symbol, $path, $ret, $args, $a, Str);
    };
    (@2 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident) => {
        dispatch_sigs!(@arm2 $lib, $name, $symbol, $path, $ret, $args, $a, $b);
        dispatch_sigs!(@3 $lib, $name, $symbol, $path, $ret, $args, $a, $b, Int);
        dispatch_sigs!(@3 $lib, $name, $symbol, $path, $ret, $args, $a, $b, Float);
        dispatch_sigs!(@3 $lib, $name, $symbol, $path, $ret, $args, $a, $b, Str);
    };
    (@3 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident, $c:ident) => {
        dispatch_sigs!(@arm3 $lib, $name, $symbol, $path, $ret, $args, $a, $b, $c);
        dispatch_sigs!(@4 $lib, $name, $symbol, $path, $ret, $args, $a, $b, $c, Int);
        dispatch_sigs!(@4 $lib, $name, $symbol, $path, $ret, $args, $a, $b, $c, Float);
        dispatch_sigs!(@4 $lib, $name, $symbol, $path, $ret, $args, $a, $b, $c, Str);
    };
    (@4 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident, $c:ident, $d:ident) => {
        dispatch_sigs!(@arm4 $lib, $name, $symbol, $path, $ret, $args, $a, $b, $c, $d);
    };
    (@arm0 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr) => {
        if matches_sig!($args,) {
            invoke!($lib, $name, $symbol, $path, $ret, $args,);
        }
    };
    (@arm1 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident) => {
        if matches_sig!($args, $a) {
            invoke!($lib, $name, $symbol, $path, $ret, $args, ctype!($a): pick!($args, 0, $a));
        }
    };
    (@arm2 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident) => {
        if matches_sig!($args, $a, $b) {
            invoke!(
                $lib, $name, $symbol, $path, $ret, $args,
                ctype!($a): pick!($args, 0, $a),
                ctype!($b): pick!($args, 1, $b)
            );
        }
    };
    (@arm3 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident, $c:ident) => {
        if matches_sig!($args, $a, $b, $c) {
            invoke!(
                $lib, $name, $symbol, $path, $ret, $args,
                ctype!($a): pick!($args, 0, $a),
                ctype!($b): pick!($args, 1, $b),
                ctype!($c): pick!($args, 2, $c)
            );
        }
    };
    (@arm4 $lib:expr, $name:expr, $symbol:expr, $path:expr, $ret:expr, $args:expr, $a:ident, $b:ident, $c:ident, $d:ident) => {
        if matches_sig!($args, $a, $b, $c, $d) {
            invoke!(
                $lib, $name, $symbol, $path, $ret, $args,
                ctype!($a): pick!($args, 0, $a),
                ctype!($b): pick!($args, 1, $b),
                ctype!($c): pick!($args, 2, $c),
                ctype!($d): pick!($args, 3, $d)
            );
        }
    };
}

fn call_native(
    ip: &mut Interp,
    path: &Path,
    symbol: &str,
    args: &Prepared,
    ret: Ret,
) -> Result<Value, String> {
    if !ip.ffi.libs.contains_key(path) {
        let lib = unsafe { Library::new(path) }
            .map_err(|err| format!("cannot load ffi library {}: {err}", path.display()))?;
        ip.ffi.libs.insert(path.to_path_buf(), lib);
    }
    let lib = ip.ffi.libs.get(path).expect("library was just inserted");
    let mut name = symbol.as_bytes().to_vec();
    name.push(0);
    dispatch_sigs!(lib, &name, symbol, path, ret, args);
    Err(format!("ffi symbol '{symbol}' has no matching signature"))
}

fn call_lua(
    ip: &mut Interp,
    path: &Path,
    symbol: &str,
    args: &Prepared,
    ret: Ret,
) -> Result<Value, String> {
    if !ip.ffi.lua.contains_key(path) {
        let source = std::fs::read_to_string(path)
            .map_err(|err| format!("cannot read lua file {}: {err}", path.display()))?;
        let lua = Lua::new();
        lua.load(&source)
            .exec()
            .map_err(|err| format!("lua error in {}: {err}", path.display()))?;
        ip.ffi.lua.insert(path.to_path_buf(), lua);
    }
    let lua = ip.ffi.lua.get(path).expect("lua state was just inserted");
    let func: Function = lua
        .globals()
        .get(symbol)
        .map_err(|err| format!("lua function '{symbol}' is missing: {err}"))?;
    let mut multi = MultiValue::new();
    for arg in &args.items {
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
    lua_result(symbol, ret, value)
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

#[cfg(test)]
mod tests {
    use crate::interp::run_source;

    fn run_lua(source_lua: &str, script: &str) -> crate::interp::Outcome {
        let dir = std::env::temp_dir().join(format!(
            "rg-ffi-lua-{}-{}",
            std::process::id(),
            script.len()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("add.lua"), source_lua).unwrap();
        let path = dir.join("main.rg");
        let outcome = run_source(script, &path.display().to_string(), &[]);
        let _ = std::fs::remove_dir_all(&dir);
        outcome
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
}
