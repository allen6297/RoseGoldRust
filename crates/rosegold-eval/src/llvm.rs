//! LLVM IR and clang link for programs that lower, including `llvm --godot`
//! shared libraries.

use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

use rosegold_check::{type_head, Checker, FnRc};
use rosegold_syntax::{ClassDecl, Expr, ExprKind, FnDecl, ModDecl, Program};

use crate::bytecode::{Const, Fn as BcFn, Op};

use super::compile;

const HEADER: &str = "\
; RoseGold LLVM snapshot - RGValue is { i8 kind, i64 bits, ptr }
; kind: 0 void, 1 bool, 2 int, 3 float, 4 string, 5 array, 6 range, 7 map, 8 struct, 9 enum type, 10 enum, 11 fn, 12 future, 13 signal, 14 object
; link with native/runtime.c

%RGValue = type { i8, i64, ptr }

declare void @rg_set_void(ptr)
declare void @rg_set_bool(ptr, i32)
declare void @rg_set_int(ptr, i64)
declare void @rg_set_float(ptr, double)
declare void @rg_set_string(ptr, ptr)
declare void @rg_copy(ptr, ptr)
declare void @rg_drop(ptr)
declare void @rg_zero(ptr, i32)
declare void @rg_print(ptr, i32)
declare i64 @rg_to_exit(ptr)
declare i32 @rg_truthy(ptr)
declare void @rg_bin(ptr, ptr, ptr, i32)
declare void @rg_unary(ptr, ptr, i32)
declare void @rg_array(ptr, ptr, i32)
declare void @rg_range(ptr, ptr, ptr, i32)
declare void @rg_index_get(ptr, ptr, ptr)
declare void @rg_index_set(ptr, ptr, ptr)
declare void @rg_iter_items(ptr, ptr)
declare void @rg_len(ptr, ptr)
declare void @rg_assert(ptr, ptr, i32)
declare void @rg_test_ok(ptr)
declare void @rg_test_fail(ptr, ptr)
declare void @rg_test_summary(i32, i32)
declare void @rg_map(ptr, ptr, i32)
declare void @rg_method(ptr, ptr, i32, i32)
declare void @rg_struct(ptr, ptr, ptr, i32, ptr, i32)
declare void @rg_member(ptr, ptr, ptr)
declare void @rg_member_raw(ptr, ptr, ptr)
declare void @rg_field_set(ptr, ptr, ptr)
declare void @rg_field_set_raw(ptr, ptr, ptr)
declare void @rg_register_method(ptr, ptr, ptr)
declare void @rg_register_async_method(ptr, ptr, ptr)
declare void @rg_register_parent(ptr, ptr)
declare void @rg_call_method(ptr, ptr, i32, ptr)
declare void @rg_enum_type(ptr, ptr)
declare void @rg_register_enum(ptr, ptr, i32, ptr)
declare void @rg_match_lit(ptr, ptr, ptr)
declare void @rg_match_var(ptr, ptr, ptr)
declare void @rg_payload(ptr, ptr, i32, ptr)
declare void @rg_fn_ref(ptr, ptr, i32, ptr)
declare void @rg_fmt(ptr, ptr, i32)
declare void @rg_assert_src(ptr, ptr, i32)
declare void @rg_debug_derived(ptr, ptr, i32)
declare void @rg_clone_derived(ptr, ptr, i32)
declare void @rg_eq_derived(ptr, ptr, i32)
declare void @rg_closure(ptr, ptr, i32, ptr, i32)
declare void @rg_call_val(ptr, ptr, i32)
declare void @rg_throw(ptr)
declare i32 @rg_has_throw()
declare void @rg_catch(ptr)
declare void @rg_check_uncaught()
declare void @rg_spawn(ptr, ptr, ptr, i32)
declare void @rg_await(ptr, ptr)
declare void @rg_signal(ptr, ptr, i32)
declare void @rg_godot_singleton(ptr, ptr)
declare void @rg_godot_static(ptr, ptr, ptr, ptr, i32)
declare void @rg_register_type_signal(ptr, ptr, i32)
declare void @rg_flush_deferred()
declare void @rg_host_call(ptr, ptr, ptr, ptr, i32)
declare void @rg_set_argv(i32, ptr)
declare void @rg_godot_bind(ptr, i64)
declare void @rg_godot_call(ptr, ptr, ptr, i32)
declare void @rg_register_local(ptr, ptr)
declare void @rg_ffi_set_script(ptr)
declare void @rg_ffi_type(ptr, ptr, ptr, i32)
declare void @rg_ffi_invoke(ptr, ptr, i32, ptr, ptr, ptr, ptr, ptr)

";

struct Selection {
    fns: Vec<String>,
    methods: Vec<String>,
    mod_fns: Vec<String>,
}

struct Lam {
    proto: usize,
    func: FnRc,
    code: Rc<BcFn>,
    name: String,
    ncopy: i32,
}

pub fn emit(checker: &Checker, test: bool) -> String {
    emit_mode(checker, test, false)
}

pub fn emit_godot(checker: &Checker) -> String {
    emit_mode(checker, false, true)
}

fn emit_mode(checker: &Checker, test: bool, godot: bool) -> String {
    let compiled = compile::attach(checker);
    let sel = select(checker, &compiled);
    let lams = collect_lambdas(checker, &compiled, &sel);
    let mut strings = Vec::new();
    let entry = compile::entry_fns(checker);
    for func in &entry {
        if let Some(code) = code_of(&compiled, func) {
            if sel.fns.iter().any(|n| n == &func.name) {
                collect_strings(code, &mut strings);
            }
        }
    }
    for key in &sel.methods {
        if let Some(func) = type_method(checker, key) {
            if let Some(code) = code_of(&compiled, &func) {
                collect_strings(code, &mut strings);
            }
        }
        intern(&mut strings, &method_type(key));
        intern(&mut strings, &method_name(key));
    }
    for key in &sel.mod_fns {
        if let Some(func) = module_fn_key(checker, key) {
            if let Some(code) = code_of(&compiled, &func) {
                collect_strings(code, &mut strings);
            }
        }
    }
    let layouts = layouts(checker);
    for (ty, fields) in &layouts {
        intern(&mut strings, ty);
        for field in fields {
            intern(&mut strings, field);
        }
    }
    for (child, parent) in ordered_parents(checker) {
        intern(&mut strings, &child);
        intern(&mut strings, &type_head(&parent));
    }
    intern_type_signals(checker, &mut strings);
    intern_enums(checker, &mut strings);
    let model = if godot { godot_model(checker) } else { None };
    let mut godot_types = Vec::new();
    if let Some(model) = &model {
        intern(&mut strings, "");
        intern_godot_defaults(checker, &model.class_name, &mut strings, &mut godot_types);
    }
    if test {
        for name in test_fns(checker, &compiled, &sel) {
            intern(&mut strings, &name);
        }
    }
    for lam in &lams {
        collect_strings(&lam.code, &mut strings);
    }
    for key in &sel.methods {
        if let Some(func) = type_method(checker, key) {
            if godot_stub(&func) {
                intern(&mut strings, &method_name(key));
            }
        }
    }
    for (ty, name, func) in ordered_static(checker) {
        let _ = (ty, name);
        if let Some(code) = code_of(&compiled, &func) {
            if !godot_stub(&func) {
                collect_strings(code, &mut strings);
            }
        }
    }
    intern_deprecated(checker, &sel, &mut strings);
    intern_ffi(checker, &mut strings);
    let mut ir = String::from(HEADER);
    for (i, s) in strings.iter().enumerate() {
        emit_string_global(&mut ir, i, s);
    }
    if !strings.is_empty() {
        ir.push('\n');
    }
    let mut used = Vec::new();
    let mut used_set = HashSet::new();
    let note_structs = |code: &BcFn, used: &mut Vec<String>, seen: &mut HashSet<String>| {
        for inst in &code.insts {
            if inst.op == Op::Struct && !inst.s.is_empty() && seen.insert(inst.s.clone()) {
                used.push(inst.s.clone());
            }
        }
    };
    for func in &entry {
        if sel.fns.iter().any(|n| n == &func.name) {
            if let Some(code) = code_of(&compiled, func) {
                note_structs(code, &mut used, &mut used_set);
            }
        }
    }
    for key in &sel.methods {
        if let Some(func) = type_method(checker, key) {
            if let Some(code) = code_of(&compiled, &func) {
                note_structs(code, &mut used, &mut used_set);
            }
        }
    }
    for (_, _, func) in ordered_static(checker) {
        if let Some(code) = code_of(&compiled, &func) {
            if !godot_stub(&func) {
                note_structs(code, &mut used, &mut used_set);
            }
        }
    }
    for key in &sel.mod_fns {
        if let Some(func) = module_fn_key(checker, key) {
            if let Some(code) = code_of(&compiled, &func) {
                note_structs(code, &mut used, &mut used_set);
            }
        }
    }
    for lam in &lams {
        note_structs(&lam.code, &mut used, &mut used_set);
    }
    for ty in &godot_types {
        if used_set.insert(ty.clone()) {
            used.push(ty.clone());
        }
    }
    for ty in &used {
        emit_field_table(
            &mut ir,
            ty,
            layouts.get(ty).map(Vec::as_slice).unwrap_or(&[]),
            &mut strings,
        );
    }
    if !used.is_empty() {
        ir.push('\n');
    }
    emit_ffi_tables(&mut ir, checker, &mut strings);
    for en in ordered_enums(checker) {
        emit_enum_tables(&mut ir, &en, &mut strings);
    }
    let mut dbg = Dbg::new(&checker.file);
    let lam_by_ptr: HashMap<usize, &Lam> = lams.iter().map(|l| (l.proto, l)).collect();
    for func in &entry {
        if !func.module.is_empty() {
            continue;
        }
        match code_of(&compiled, func) {
            Some(code) if sel.fns.iter().any(|n| n == &func.name) => {
                emit_fn(
                    &mut ir,
                    code,
                    &mut strings,
                    &mangle(&func.name),
                    checker,
                    &layouts,
                    &lam_by_ptr,
                    code.arity as i32,
                    &mut dbg,
                    Some(func),
                );
                ir.push('\n');
            }
            Some(_) => {
                ir.push_str(&format!("; fn {} {{ not lowered to llvm }}\n\n", func.name));
            }
            None => {
                ir.push_str(&format!("; fn {} {{ tree-walk }}\n\n", func.name));
            }
        }
    }
    for key in &sel.mod_fns {
        let Some(func) = module_fn_key(checker, key) else {
            continue;
        };
        let Some(code) = code_of(&compiled, &func) else {
            continue;
        };
        let (module, name) = split_key(key);
        emit_fn(
            &mut ir,
            code,
            &mut strings,
            &mangle_mod(&module, &name),
            checker,
            &layouts,
            &lam_by_ptr,
            code.arity as i32,
            &mut dbg,
            Some(&func),
        );
        ir.push('\n');
    }
    for key in &sel.methods {
        let Some(func) = type_method(checker, key) else {
            continue;
        };
        if godot_stub(&func) {
            emit_godot_forward(&mut ir, &method_type(key), &method_name(key), &mut strings);
        } else if let Some(code) = code_of(&compiled, &func) {
            emit_fn(
                &mut ir,
                code,
                &mut strings,
                &mangle_method(&method_type(key), &method_name(key)),
                checker,
                &layouts,
                &lam_by_ptr,
                code.arity as i32,
                &mut dbg,
                Some(&func),
            );
        } else {
            continue;
        }
        ir.push('\n');
    }
    for (ty, name, func) in ordered_static(checker) {
        let Some(code) = code_of(&compiled, &func) else {
            continue;
        };
        if godot_stub(&func) || !ops_ok(code, checker, &compiled) {
            continue;
        }
        emit_fn(
            &mut ir,
            code,
            &mut strings,
            &mangle_method(&ty, &name),
            checker,
            &layouts,
            &lam_by_ptr,
            code.arity as i32,
            &mut dbg,
            Some(&func),
        );
        ir.push('\n');
    }
    for lam in &lams {
        emit_fn(
            &mut ir,
            &lam.code,
            &mut strings,
            &lam.name,
            checker,
            &layouts,
            &lam_by_ptr,
            lam.ncopy,
            &mut dbg,
            Some(&lam.func),
        );
        ir.push('\n');
    }
    let need_init = !sel.methods.is_empty()
        || !ordered_enums(checker).is_empty()
        || !ordered_parents(checker).is_empty()
        || has_type_signals(checker)
        || model.is_some();
    if need_init {
        ir.push_str("define void @rg_init_methods() {\nentry:\n");
        for key in &sel.methods {
            let t = intern(&mut strings, &method_type(key));
            let m = intern(&mut strings, &method_name(key));
            let async_fn = type_method(checker, key).is_some_and(|func| func.is_async);
            let reg = if async_fn {
                "rg_register_async_method"
            } else {
                "rg_register_method"
            };
            ir.push_str(&format!(
                "  call void @{reg}(ptr @str{t}, ptr @str{m}, ptr @{})\n",
                mangle_method(&method_type(key), &method_name(key))
            ));
        }
        for (child, parent) in ordered_parents(checker) {
            let parent = type_head(&parent);
            if parent.is_empty() {
                continue;
            }
            let c = intern(&mut strings, &child);
            let p = intern(&mut strings, &parent);
            ir.push_str(&format!(
                "  call void @rg_register_parent(ptr @str{c}, ptr @str{p})\n"
            ));
        }
        emit_type_signals(&mut ir, checker, &mut strings);
        for en in ordered_enums(checker) {
            emit_enum_regs(&mut ir, &en, &mut strings);
        }
        if let Some(model) = &model {
            emit_local_fields(&mut ir, checker, &model.class_name, &mut strings);
        }
        if godot {
            emit_ffi_init(&mut ir, checker, &mut strings);
        }
        ir.push_str("  ret void\n}\n\n");
    }
    if let Some(model) = &model {
        emit_godot_new(&mut ir, checker, model, &layouts, &mut strings);
    } else if test {
        emit_test_main(&mut ir, checker, &compiled, &sel, &mut strings, need_init);
    } else if sel.fns.iter().any(|n| n == "main") {
        ir.push_str("define i32 @main(i32 %argc, ptr %argv) {\nentry:\n");
        ir.push_str("  call void @rg_set_argv(i32 %argc, ptr %argv)\n");
        emit_ffi_init(&mut ir, checker, &mut strings);
        ir.push_str("  %ret = alloca %RGValue\n");
        ir.push_str("  call void @rg_zero(ptr %ret, i32 1)\n");
        if need_init {
            ir.push_str("  call void @rg_init_methods()\n");
        }
        if is_async(checker, "main") {
            ir.push_str("  %fut = alloca %RGValue\n");
            ir.push_str("  call void @rg_zero(ptr %fut, i32 1)\n");
            ir.push_str("  call void @rg_spawn(ptr %fut, ptr @rg_fn_main, ptr null, i32 0)\n");
            ir.push_str("  call void @rg_await(ptr %ret, ptr %fut)\n");
        } else {
            ir.push_str("  call void @rg_fn_main(ptr %ret, ptr null, i32 0)\n");
        }
        ir.push_str("  call void @rg_flush_deferred()\n");
        ir.push_str("  call void @rg_check_uncaught()\n");
        ir.push_str("  %code = call i64 @rg_to_exit(ptr %ret)\n");
        ir.push_str("  %e = trunc i64 %code to i32\n");
        ir.push_str("  ret i32 %e\n}\n");
    }
    for (i, s) in strings.iter().enumerate() {
        emit_string_global(&mut ir, i, s);
    }
    dbg.emit(&mut ir);
    ir
}

fn emit_fn(
    ir: &mut String,
    func: &BcFn,
    strings: &mut Vec<String>,
    llvm_name: &str,
    checker: &Checker,
    layouts: &IndexMap<String, Vec<String>>,
    lams: &HashMap<usize, &Lam>,
    ncopy: i32,
    dbg: &mut Dbg,
    src: Option<&FnDecl>,
) {
    let nregs = func.nregs.max(1);
    let n = func.insts.len();
    let start = block_starts(func);
    let sp = dbg.subprogram(
        src.map(|f| f.name.as_str()).unwrap_or(llvm_name),
        src.map(|f| f.file.as_str()).unwrap_or(&checker.file),
        src.map(|f| f.span.line).unwrap_or(1),
    );
    let src_line = src.map(|f| f.span.line).filter(|l| *l >= 1).unwrap_or(1);
    ir.push_str(&format!(
        "define void @{llvm_name}(ptr %out, ptr %args, i32 %argc) !dbg !{sp} {{\n"
    ));
    ir.push_str("entry:\n");
    ir.push_str(&format!("  %regs = alloca [{nregs} x %RGValue]\n"));
    attach_dbg(ir, dbg, sp, src_line, 1);
    ir.push_str(&format!("  call void @rg_zero(ptr %regs, i32 {nregs})\n"));
    let copy = ncopy.max(0).min(nregs as i32);
    for i in 0..copy {
        ir.push_str(&format!(
            "  %arg{i} = getelementptr %RGValue, ptr %args, i32 {i}\n"
        ));
        attach_dbg(ir, dbg, sp, src_line, 1);
        ir.push_str(&format!(
            "  %dst{i} = getelementptr inbounds [{nregs} x %RGValue], ptr %regs, i32 0, i32 {i}\n"
        ));
        attach_dbg(ir, dbg, sp, src_line, 1);
        ir.push_str(&format!("  call void @rg_copy(ptr %dst{i}, ptr %arg{i})\n"));
        attach_dbg(ir, dbg, sp, src_line, 1);
    }
    if let Some(func) = src {
        if func.is_deprecated {
            let msg = deprecated_text(&func.name);
            let id = intern(strings, &msg);
            ir.push_str("  %depwarn = alloca %RGValue\n");
            ir.push_str("  call void @rg_zero(ptr %depwarn, i32 1)\n");
            ir.push_str(&format!(
                "  call void @rg_set_string(ptr %depwarn, ptr @str{id})\n"
            ));
            ir.push_str("  call void @rg_print(ptr %depwarn, i32 1)\n");
            attach_dbg(ir, dbg, sp, src_line, 1);
        }
    }
    ir.push_str("  br label %b0\n");
    attach_dbg(ir, dbg, sp, src_line, 1);
    let mut tmp = 0i32;
    let mut propagate = false;
    let mut terminated = true;
    for i in 0..n {
        if start[i] {
            if !terminated {
                ir.push_str(&format!("  br label %b{i}\n"));
                attach_dbg(ir, dbg, sp, src_line, 1);
            }
            ir.push_str(&format!("b{i}:\n"));
            terminated = false;
        }
        if terminated {
            continue;
        }
        let inst = &func.insts[i];
        if inst.op == Op::Debug {
            continue;
        }
        let from = ir.len();
        terminated = emit_inst(
            ir,
            func,
            i,
            nregs,
            &mut tmp,
            strings,
            checker,
            layouts,
            lams,
            &mut propagate,
        );
        attach_new_lines(ir, from, dbg, sp, inst.line, inst.col);
        if !terminated && may_throw(inst.op) {
            let from = ir.len();
            terminated = emit_throw_edge(ir, func, i, &mut tmp, &mut propagate);
            attach_new_lines(ir, from, dbg, sp, inst.line, inst.col);
        }
    }
    if start[n] {
        if !terminated {
            ir.push_str(&format!("  br label %b{n}\n"));
            attach_dbg(ir, dbg, sp, src_line, 1);
        }
        ir.push_str(&format!("b{n}:\n"));
        terminated = false;
    }
    if !terminated {
        ir.push_str("  call void @rg_set_void(ptr %out)\n");
        attach_dbg(ir, dbg, sp, src_line, 1);
        emit_drop_regs(ir, nregs, &mut tmp);
        ir.push_str("  ret void\n");
        attach_dbg(ir, dbg, sp, src_line, 1);
    }
    emit_catch_pads(ir, func, nregs, &mut tmp, propagate, dbg, sp, src_line);
    ir.push_str("}\n");
}

fn emit_inst(
    ir: &mut String,
    func: &BcFn,
    pc: usize,
    nregs: usize,
    tmp: &mut i32,
    strings: &mut Vec<String>,
    checker: &Checker,
    layouts: &IndexMap<String, Vec<String>>,
    lams: &HashMap<usize, &Lam>,
    propagate: &mut bool,
) -> bool {
    let inst = &func.insts[pc];
    match inst.op {
        Op::LoadConst => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let k = &func.constants[inst.b as usize];
            match k {
                Const::Bool(b) => ir.push_str(&format!(
                    "  call void @rg_set_bool(ptr {dest}, i32 {})\n",
                    if *b { 1 } else { 0 }
                )),
                Const::Int(n) => {
                    ir.push_str(&format!("  call void @rg_set_int(ptr {dest}, i64 {n})\n"))
                }
                Const::Float(n) => ir.push_str(&format!(
                    "  call void @rg_set_float(ptr {dest}, double {})\n",
                    llvm_double(*n)
                )),
                Const::Str(s) => {
                    let id = intern(strings, s);
                    ir.push_str(&format!(
                        "  call void @rg_set_string(ptr {dest}, ptr @str{id})\n"
                    ));
                }
                Const::Void => ir.push_str(&format!("  call void @rg_set_void(ptr {dest})\n")),
            }
            false
        }
        Op::Move => {
            let dst = slot(ir, nregs, inst.a, tmp);
            let src = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!("  call void @rg_copy(ptr {dst}, ptr {src})\n"));
            false
        }
        Op::Bin => {
            let d = slot(ir, nregs, inst.a, tmp);
            let l = slot(ir, nregs, inst.b, tmp);
            let r = slot(ir, nregs, inst.c, tmp);
            ir.push_str(&format!(
                "  call void @rg_bin(ptr {d}, ptr {l}, ptr {r}, i32 {})\n",
                bin_op_id(&inst.s)
            ));
            false
        }
        Op::Unary => {
            let d = slot(ir, nregs, inst.a, tmp);
            let s = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!(
                "  call void @rg_unary(ptr {d}, ptr {s}, i32 {})\n",
                unary_op_id(&inst.s)
            ));
            false
        }
        Op::Truthy => {
            let src = slot(ir, nregs, inst.b, tmp);
            let t = bump(tmp);
            ir.push_str(&format!("  %t{t} = call i32 @rg_truthy(ptr {src})\n"));
            let dest = slot(ir, nregs, inst.a, tmp);
            ir.push_str(&format!(
                "  call void @rg_set_bool(ptr {dest}, i32 %t{t})\n"
            ));
            false
        }
        Op::Call => {
            let dp = slot(ir, nregs, inst.a, tmp);
            let bp = slot(ir, nregs, inst.b, tmp);
            if inst.s == "print" {
                ir.push_str(&format!(
                    "  call void @rg_print(ptr {bp}, i32 {})\n",
                    inst.c
                ));
                ir.push_str(&format!("  call void @rg_set_void(ptr {dp})\n"));
            } else if inst.s == "len" {
                ir.push_str(&format!("  call void @rg_len(ptr {dp}, ptr {bp})\n"));
            } else if inst.s == "assert" {
                ir.push_str(&format!(
                    "  call void @rg_assert(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if inst.module.is_empty() && inst.s == "__fmt" {
                ir.push_str(&format!(
                    "  call void @rg_fmt(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if inst.module.is_empty() && inst.s == "__assert" {
                ir.push_str(&format!(
                    "  call void @rg_assert_src(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if inst.module.is_empty() && inst.s == "__debug" {
                ir.push_str(&format!(
                    "  call void @rg_debug_derived(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if inst.module.is_empty() && inst.s == "__clone" {
                ir.push_str(&format!(
                    "  call void @rg_clone_derived(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if inst.module.is_empty() && inst.s == "__eq" {
                ir.push_str(&format!(
                    "  call void @rg_eq_derived(ptr {dp}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if is_host_call(&inst.module, &inst.s) {
                let mid = intern(strings, &inst.module);
                let nid = intern(strings, &inst.s);
                ir.push_str(&format!(
                    "  call void @rg_host_call(ptr {dp}, ptr @str{mid}, ptr @str{nid}, ptr {bp}, i32 {})\n",
                    inst.c
                ));
            } else if !inst.module.is_empty() {
                let name = call_symbol(checker, &inst.module, &inst.s);
                if callee_async(checker, &inst.module, &inst.s) {
                    ir.push_str(&format!(
                        "  call void @rg_spawn(ptr {dp}, ptr @{name}, ptr {bp}, i32 {})\n",
                        inst.c
                    ));
                } else {
                    ir.push_str(&format!(
                        "  call void @{name}(ptr {dp}, ptr {bp}, i32 {})\n",
                        inst.c
                    ));
                }
            } else if callee_async(checker, "", &inst.s) {
                ir.push_str(&format!(
                    "  call void @rg_spawn(ptr {dp}, ptr @{}, ptr {bp}, i32 {})\n",
                    mangle(&inst.s),
                    inst.c
                ));
            } else {
                ir.push_str(&format!(
                    "  call void @{}(ptr {dp}, ptr {bp}, i32 {})\n",
                    mangle(&inst.s),
                    inst.c
                ));
            }
            false
        }
        Op::Array => {
            let dest = slot(ir, nregs, inst.a, tmp);
            if inst.c <= 0 {
                ir.push_str(&format!(
                    "  call void @rg_array(ptr {dest}, ptr null, i32 0)\n"
                ));
            } else {
                let base = slot(ir, nregs, inst.b, tmp);
                ir.push_str(&format!(
                    "  call void @rg_array(ptr {dest}, ptr {base}, i32 {})\n",
                    inst.c
                ));
            }
            false
        }
        Op::Range => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            let b = slot(ir, nregs, inst.c, tmp);
            let flag = if inst.s == "..=" { 1 } else { 0 };
            ir.push_str(&format!(
                "  call void @rg_range(ptr {d}, ptr {a}, ptr {b}, i32 {flag})\n"
            ));
            false
        }
        Op::IndexGet => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            let b = slot(ir, nregs, inst.c, tmp);
            ir.push_str(&format!(
                "  call void @rg_index_get(ptr {d}, ptr {a}, ptr {b})\n"
            ));
            false
        }
        Op::IndexSet => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            let b = slot(ir, nregs, inst.c, tmp);
            ir.push_str(&format!(
                "  call void @rg_index_set(ptr {d}, ptr {a}, ptr {b})\n"
            ));
            false
        }
        Op::IterItems => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!("  call void @rg_iter_items(ptr {d}, ptr {a})\n"));
            false
        }
        Op::Len => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!("  call void @rg_len(ptr {d}, ptr {a})\n"));
            false
        }
        Op::Map => {
            let dest = slot(ir, nregs, inst.a, tmp);
            if inst.c <= 0 {
                ir.push_str(&format!(
                    "  call void @rg_map(ptr {dest}, ptr null, i32 0)\n"
                ));
            } else {
                let base = slot(ir, nregs, inst.b, tmp);
                ir.push_str(&format!(
                    "  call void @rg_map(ptr {dest}, ptr {base}, i32 {})\n",
                    inst.c
                ));
            }
            false
        }
        Op::Method => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let op = method_op_id(&inst.s);
            if op >= 0 {
                ir.push_str(&format!(
                    "  call void @rg_method(ptr {d}, ptr {b}, i32 {}, i32 {op})\n",
                    inst.c
                ));
            } else {
                let id = intern(strings, &inst.s);
                ir.push_str(&format!(
                    "  call void @rg_call_method(ptr {d}, ptr {b}, i32 {}, ptr @str{id})\n",
                    inst.c
                ));
            }
            false
        }
        Op::Super => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let (defined, async_fn) = super_hit(checker, &inst.module, &inst.s);
            let defined = if defined.is_empty() {
                inst.module.clone()
            } else {
                defined
            };
            let name = mangle_method(&defined, &inst.s);
            if async_fn {
                ir.push_str(&format!(
                    "  call void @rg_spawn(ptr {d}, ptr @{name}, ptr {b}, i32 {})\n",
                    inst.c
                ));
            } else {
                ir.push_str(&format!(
                    "  call void @{name}(ptr {d}, ptr {b}, i32 {})\n",
                    inst.c
                ));
            }
            false
        }
        Op::Struct => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let type_id = intern(strings, &inst.s);
            let is_data = if checker.is_data_type(&inst.s) { 1 } else { 0 };
            let fields = layouts.get(&inst.s).map(Vec::as_slice).unwrap_or(&[]);
            let field_ptr = if fields.is_empty() {
                "null".to_string()
            } else {
                format!("@fields_{}", ident(&inst.s))
            };
            if inst.c <= 0 {
                ir.push_str(&format!(
                    "  call void @rg_struct(ptr {dest}, ptr @str{type_id}, ptr null, i32 0, ptr {field_ptr}, i32 {is_data})\n"
                ));
            } else {
                let base = slot(ir, nregs, inst.b, tmp);
                ir.push_str(&format!(
                    "  call void @rg_struct(ptr {dest}, ptr @str{type_id}, ptr {base}, i32 {}, ptr {field_ptr}, i32 {is_data})\n",
                    inst.c
                ));
            }
            false
        }
        Op::Member => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let id = intern(strings, &inst.s);
            let func = if inst.c != 0 {
                "rg_member_raw"
            } else {
                "rg_member"
            };
            ir.push_str(&format!(
                "  call void @{func}(ptr {d}, ptr {b}, ptr @str{id})\n"
            ));
            false
        }
        Op::FieldSet => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let id = intern(strings, &inst.s);
            let func = if inst.c != 0 {
                "rg_field_set_raw"
            } else {
                "rg_field_set"
            };
            ir.push_str(&format!(
                "  call void @{func}(ptr {d}, ptr @str{id}, ptr {b})\n"
            ));
            false
        }
        Op::LoadEnum => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let id = intern(strings, &inst.s);
            ir.push_str(&format!(
                "  call void @rg_enum_type(ptr {dest}, ptr @str{id})\n"
            ));
            false
        }
        Op::LoadSignal => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let id = intern(strings, &inst.s);
            let arity = checker
                .signal_arity
                .borrow()
                .get(&inst.s)
                .copied()
                .unwrap_or(0);
            ir.push_str(&format!(
                "  call void @rg_signal(ptr {dest}, ptr @str{id}, i32 {arity})\n"
            ));
            false
        }
        Op::LoadSingleton => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let id = intern(strings, &inst.s);
            ir.push_str(&format!(
                "  call void @rg_godot_singleton(ptr {dest}, ptr @str{id})\n"
            ));
            false
        }
        Op::Static => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let cls = intern(strings, &inst.module);
            let name = intern(strings, &inst.s);
            ir.push_str(&format!(
                "  call void @rg_godot_static(ptr {d}, ptr @str{cls}, ptr @str{name}, ptr {b}, i32 {})\n",
                inst.c
            ));
            false
        }
        Op::MatchLit => {
            let d = slot(ir, nregs, inst.a, tmp);
            let a = slot(ir, nregs, inst.b, tmp);
            let b = slot(ir, nregs, inst.c, tmp);
            ir.push_str(&format!(
                "  call void @rg_match_lit(ptr {d}, ptr {a}, ptr {b})\n"
            ));
            false
        }
        Op::MatchVar => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let id = intern(strings, &inst.s);
            ir.push_str(&format!(
                "  call void @rg_match_var(ptr {d}, ptr {b}, ptr @str{id})\n"
            ));
            false
        }
        Op::Payload => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            let field = if inst.s.is_empty() {
                "null".to_string()
            } else {
                format!("@str{}", intern(strings, &inst.s))
            };
            ir.push_str(&format!(
                "  call void @rg_payload(ptr {d}, ptr {b}, i32 {}, ptr {field})\n",
                inst.c
            ));
            false
        }
        Op::LoadFn => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let arity = checker
                .fns
                .borrow()
                .get(&inst.s)
                .map(|f| f.params.len())
                .unwrap_or(0);
            let nid = intern(strings, &inst.s);
            ir.push_str(&format!(
                "  call void @rg_fn_ref(ptr {dest}, ptr @{}, i32 {arity}, ptr @str{nid})\n",
                mangle(&inst.s)
            ));
            false
        }
        Op::Closure => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let ptr = inst
                .proto
                .as_ref()
                .map(|p| Rc::as_ptr(p) as usize)
                .unwrap_or(0);
            let (name, arity) = lams
                .get(&ptr)
                .map(|l| (l.name.clone(), l.code.arity as i32))
                .unwrap_or_else(|| ("rg_fn_lam0".to_string(), 0));
            if inst.c <= 0 {
                ir.push_str(&format!(
                    "  call void @rg_closure(ptr {dest}, ptr @{name}, i32 {arity}, ptr null, i32 0)\n"
                ));
            } else {
                let base = slot(ir, nregs, inst.b, tmp);
                ir.push_str(&format!(
                    "  call void @rg_closure(ptr {dest}, ptr @{name}, i32 {arity}, ptr {base}, i32 {})\n",
                    inst.c
                ));
            }
            false
        }
        Op::CallVal => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!(
                "  call void @rg_call_val(ptr {d}, ptr {b}, i32 {})\n",
                inst.c
            ));
            false
        }
        Op::Await => {
            let d = slot(ir, nregs, inst.a, tmp);
            let b = slot(ir, nregs, inst.b, tmp);
            ir.push_str(&format!("  call void @rg_await(ptr {d}, ptr {b})\n"));
            false
        }
        Op::Extern => {
            let dest = slot(ir, nregs, inst.a, tmp);
            let base = if inst.c <= 0 {
                "null".to_string()
            } else {
                slot(ir, nregs, inst.b, tmp)
            };
            let Some(func) = inst.proto.as_deref() else {
                ir.push_str("; extern missing prototype\n");
                return false;
            };
            let lang = intern(strings, &func.extern_lang);
            let lib = intern(strings, &func.extern_lib);
            let symbol = intern(strings, &func.extern_symbol);
            let params = intern(strings, &func.param_types.join("|"));
            let ret = intern(strings, &func.return_type);
            ir.push_str(&format!(
                "  call void @rg_ffi_invoke(ptr {dest}, ptr {base}, i32 {}, ptr @str{lang}, ptr @str{lib}, ptr @str{symbol}, ptr @str{params}, ptr @str{ret})\n",
                inst.c
            ));
            false
        }
        Op::Throw => {
            let dest = slot(ir, nregs, inst.a, tmp);
            ir.push_str(&format!("  call void @rg_throw(ptr {dest})\n"));
            ir.push_str(&format!(
                "  br label {}\n",
                throw_target(func, pc, propagate)
            ));
            true
        }
        Op::Jump => {
            ir.push_str(&format!("  br label %b{}\n", inst.a));
            true
        }
        Op::JumpF | Op::JumpT => {
            let src = slot(ir, nregs, inst.a, tmp);
            let t = bump(tmp);
            let c = bump(tmp);
            ir.push_str(&format!("  %t{t} = call i32 @rg_truthy(ptr {src})\n"));
            ir.push_str(&format!("  %t{c} = icmp ne i32 %t{t}, 0\n"));
            let fall = pc + 1;
            if inst.op == Op::JumpF {
                ir.push_str(&format!(
                    "  br i1 %t{c}, label %b{fall}, label %b{}\n",
                    inst.b
                ));
            } else {
                ir.push_str(&format!(
                    "  br i1 %t{c}, label %b{}, label %b{fall}\n",
                    inst.b
                ));
            }
            true
        }
        Op::Ret => {
            let src = slot(ir, nregs, inst.a, tmp);
            ir.push_str(&format!("  call void @rg_copy(ptr %out, ptr {src})\n"));
            emit_drop_regs(ir, nregs, tmp);
            ir.push_str("  ret void\n");
            true
        }
        Op::RetVoid => {
            ir.push_str("  call void @rg_set_void(ptr %out)\n");
            emit_drop_regs(ir, nregs, tmp);
            ir.push_str("  ret void\n");
            true
        }
        Op::Debug => false,
    }
}

fn slot(ir: &mut String, nregs: usize, index: i32, tmp: &mut i32) -> String {
    let id = bump(tmp);
    ir.push_str(&format!(
        "  %slot{id} = getelementptr inbounds [{nregs} x %RGValue], ptr %regs, i32 0, i32 {index}\n"
    ));
    format!("%slot{id}")
}

fn bump(tmp: &mut i32) -> i32 {
    let id = *tmp;
    *tmp += 1;
    id
}

fn block_starts(func: &BcFn) -> Vec<bool> {
    let n = func.insts.len();
    let mut start = vec![false; n + 1];
    start[0] = true;
    for (i, inst) in func.insts.iter().enumerate() {
        match inst.op {
            Op::Jump => mark(&mut start, inst.a),
            Op::JumpF | Op::JumpT => {
                mark(&mut start, inst.b);
                mark(&mut start, (i + 1) as i32);
            }
            op if may_throw(op) => mark(&mut start, (i + 1) as i32),
            _ => {}
        }
    }
    for h in &func.handlers {
        mark(&mut start, h.handler as i32);
    }
    start
}

fn mark(start: &mut [bool], pc: i32) {
    if pc >= 0 && (pc as usize) < start.len() {
        start[pc as usize] = true;
    }
}

fn may_throw(op: Op) -> bool {
    matches!(
        op,
        Op::Call
            | Op::CallVal
            | Op::Method
            | Op::Await
            | Op::Super
            | Op::Extern
            | Op::Bin
            | Op::Unary
            | Op::IndexGet
            | Op::IndexSet
            | Op::Member
            | Op::Len
            | Op::IterItems
            | Op::Range
            | Op::FieldSet
            | Op::Static
            | Op::MatchLit
            | Op::MatchVar
            | Op::Payload
    )
}

fn throw_target(func: &BcFn, pc: usize, propagate: &mut bool) -> String {
    for (i, h) in func.handlers.iter().enumerate() {
        if pc >= h.start && pc < h.end {
            return format!("%catch{i}");
        }
    }
    *propagate = true;
    "%propagate".to_string()
}

fn emit_throw_edge(
    ir: &mut String,
    func: &BcFn,
    pc: usize,
    tmp: &mut i32,
    propagate: &mut bool,
) -> bool {
    let t = bump(tmp);
    let c = bump(tmp);
    ir.push_str(&format!("  %t{t} = call i32 @rg_has_throw()\n"));
    ir.push_str(&format!("  %t{c} = icmp ne i32 %t{t}, 0\n"));
    ir.push_str(&format!(
        "  br i1 %t{c}, label {}, label %b{}\n",
        throw_target(func, pc, propagate),
        pc + 1
    ));
    true
}

fn emit_drop_regs(ir: &mut String, nregs: usize, tmp: &mut i32) {
    for i in 0..nregs {
        let id = *tmp;
        *tmp += 1;
        ir.push_str(&format!(
            "  %d{id} = getelementptr inbounds [{nregs} x %RGValue], ptr %regs, i32 0, i32 {i}\n"
        ));
        ir.push_str(&format!("  call void @rg_drop(ptr %d{id})\n"));
    }
}

fn emit_catch_pads(
    ir: &mut String,
    func: &BcFn,
    nregs: usize,
    tmp: &mut i32,
    propagate: bool,
    dbg: &mut Dbg,
    sp: i32,
    src_line: u32,
) {
    for (i, h) in func.handlers.iter().enumerate() {
        ir.push_str(&format!("catch{i}:\n"));
        if h.dest >= 0 {
            let from = ir.len();
            let dest = slot(ir, nregs, h.dest, tmp);
            ir.push_str(&format!("  call void @rg_catch(ptr {dest})\n"));
            attach_new_lines(ir, from, dbg, sp, src_line, 1);
        }
        ir.push_str(&format!("  br label %b{}\n", h.handler));
        attach_dbg(ir, dbg, sp, src_line, 1);
    }
    if propagate {
        ir.push_str("propagate:\n");
        emit_drop_regs(ir, nregs, tmp);
        ir.push_str("  ret void\n");
        attach_dbg(ir, dbg, sp, src_line, 1);
    }
}

fn select(checker: &Checker, compiled: &HashMap<String, Option<Rc<BcFn>>>) -> Selection {
    let mut sel = Selection {
        fns: Vec::new(),
        methods: Vec::new(),
        mod_fns: Vec::new(),
    };
    for func in compile::entry_fns(checker) {
        if let Some(code) = code_of(compiled, &func) {
            if ops_ok(code, checker, compiled) {
                sel.fns.push(func.name.clone());
            }
        }
    }
    for (key, func) in ordered_method_pairs(checker) {
        if let Some(code) = code_of(compiled, &func) {
            if ops_ok(code, checker, compiled) {
                sel.methods.push(key);
            }
        }
    }
    loop {
        let before = sel.mod_fns.len();
        let names = sel.fns.clone();
        for name in &names {
            if let Some(func) = checker.fns.borrow().get(name).cloned() {
                if let Some(code) = code_of(compiled, &func) {
                    add_module_refs(code, &mut sel, checker, compiled);
                }
            }
        }
        let methods = sel.methods.clone();
        for key in &methods {
            if let Some(func) = type_method(checker, key) {
                if let Some(code) = code_of(compiled, &func) {
                    add_module_refs(code, &mut sel, checker, compiled);
                }
            }
        }
        let mods = sel.mod_fns.clone();
        for key in &mods {
            if let Some(func) = module_fn_key(checker, key) {
                if let Some(code) = code_of(compiled, &func) {
                    add_module_refs(code, &mut sel, checker, compiled);
                }
            }
        }
        let mut changed = sel.mod_fns.len() != before;
        let mut next_fns = Vec::new();
        for name in &sel.fns {
            let ok = checker.fns.borrow().get(name).cloned().is_some_and(|func| {
                code_of(compiled, &func).is_some_and(|code| calls_ok(code, &sel, checker, compiled))
            });
            if ok {
                next_fns.push(name.clone());
            } else {
                changed = true;
            }
        }
        let mut next_methods = Vec::new();
        for key in &sel.methods {
            let ok = type_method(checker, key).is_some_and(|func| {
                code_of(compiled, &func).is_some_and(|code| calls_ok(code, &sel, checker, compiled))
            });
            if ok {
                next_methods.push(key.clone());
            } else {
                changed = true;
            }
        }
        let mut next_mods = Vec::new();
        for key in &sel.mod_fns {
            let ok = module_fn_key(checker, key).is_some_and(|func| {
                code_of(compiled, &func).is_some_and(|code| calls_ok(code, &sel, checker, compiled))
            });
            if ok {
                next_mods.push(key.clone());
            } else {
                changed = true;
            }
        }
        sel.fns = next_fns;
        sel.methods = next_methods;
        sel.mod_fns = next_mods;
        if !changed {
            break;
        }
    }
    sel
}

fn add_module_refs(
    func: &BcFn,
    sel: &mut Selection,
    checker: &Checker,
    compiled: &HashMap<String, Option<Rc<BcFn>>>,
) {
    for inst in &func.insts {
        if inst.op == Op::Call && !inst.module.is_empty() && !is_host_call(&inst.module, &inst.s) {
            if let Some(target) = module_fn(checker, &inst.module, &inst.s) {
                if let Some(code) = code_of(compiled, &target) {
                    if ops_ok(code, checker, compiled) {
                        let key = format!("{}.{}", inst.module, inst.s);
                        if !sel.mod_fns.iter().any(|k| k == &key) {
                            sel.mod_fns.push(key);
                            add_module_refs(code, sel, checker, compiled);
                        }
                    }
                }
            }
        }
        if inst.op == Op::Closure {
            if let Some(code) = inst.code.as_deref() {
                add_module_refs(code, sel, checker, compiled);
            }
        }
    }
}

fn ops_ok(func: &BcFn, checker: &Checker, compiled: &HashMap<String, Option<Rc<BcFn>>>) -> bool {
    let n = func.insts.len() as i32;
    for inst in &func.insts {
        if matches!(inst.op, Op::LoadConst) {
            let Some(k) = func.constants.get(inst.b as usize) else {
                return false;
            };
            let _ = k;
        }
        if inst.op == Op::Call && !inst.module.is_empty() {
            if !is_host_call(&inst.module, &inst.s)
                && module_fn(checker, &inst.module, &inst.s).is_none()
                && checker.lookup_static(&inst.module, &inst.s).1.is_none()
            {
                return false;
            }
        }
        if inst.op == Op::Static
            && (inst.s.is_empty()
                || inst.module.is_empty()
                || checker.lookup_static(&inst.module, &inst.s).1.is_none())
        {
            return false;
        }
        if inst.op == Op::Bin && bin_op_id(&inst.s) < 0 {
            return false;
        }
        if inst.op == Op::Unary && unary_op_id(&inst.s) < 0 {
            return false;
        }
        if inst.op == Op::Struct
            && (inst.s.is_empty() || checker.all_types.borrow().get(&inst.s).is_none())
        {
            return false;
        }
        if inst.op == Op::LoadEnum && inst.s.is_empty() {
            return false;
        }
        if inst.op == Op::LoadFn && inst.s.is_empty() {
            return false;
        }
        if inst.op == Op::LoadSignal
            && (inst.s.is_empty() || !checker.signal_arity.borrow().contains_key(&inst.s))
        {
            return false;
        }
        if inst.op == Op::LoadSingleton
            && (inst.s.is_empty() || !checker.singletons.borrow().contains(&inst.s))
        {
            return false;
        }
        if inst.op == Op::Closure {
            let Some(code) = inst.code.as_deref() else {
                return false;
            };
            if !ops_ok(code, checker, compiled) {
                return false;
            }
        }
        if inst.op == Op::Jump && (inst.a < 0 || inst.a > n) {
            return false;
        }
        if matches!(inst.op, Op::JumpF | Op::JumpT) && (inst.b < 0 || inst.b > n) {
            return false;
        }
        if inst.op == Op::Super && super_hit(checker, &inst.module, &inst.s).0.is_empty() {
            return false;
        }
    }
    true
}

fn calls_ok(
    func: &BcFn,
    sel: &Selection,
    checker: &Checker,
    compiled: &HashMap<String, Option<Rc<BcFn>>>,
) -> bool {
    for inst in &func.insts {
        match inst.op {
            Op::Call => {
                if is_builtin_call(&inst.module, &inst.s) || is_host_call(&inst.module, &inst.s) {
                    continue;
                }
                if !inst.module.is_empty() {
                    let key = format!("{}.{}", inst.module, inst.s);
                    if sel.mod_fns.iter().any(|k| k == &key)
                        || checker.lookup_static(&inst.module, &inst.s).1.is_some()
                    {
                        continue;
                    }
                    return false;
                }
                if !sel.fns.iter().any(|n| n == &inst.s) {
                    return false;
                }
            }
            Op::LoadFn => {
                if !sel.fns.iter().any(|n| n == &inst.s) {
                    return false;
                }
            }
            Op::Method => {
                if method_op_id(&inst.s) >= 0
                    || sel.methods.iter().any(|k| method_name(k) == inst.s)
                    || is_enum_variant(checker, &inst.s)
                    || is_signal_method(&inst.s)
                    || inst.s == "cancel"
                {
                    continue;
                }
                return false;
            }
            Op::Super => {
                let (defined, _) = super_hit(checker, &inst.module, &inst.s);
                let key = format!("{defined}.{}", inst.s);
                if defined.is_empty() || !sel.methods.iter().any(|k| k == &key) {
                    return false;
                }
            }
            Op::Closure => {
                if let Some(code) = inst.code.as_deref() {
                    if !calls_ok(code, sel, checker, compiled) {
                        return false;
                    }
                }
            }
            _ => {}
        }
    }
    true
}

fn collect_lambdas(
    checker: &Checker,
    compiled: &HashMap<String, Option<Rc<BcFn>>>,
    sel: &Selection,
) -> Vec<Lam> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut next = 0i32;
    for func in compile::entry_fns(checker) {
        if sel.fns.iter().any(|n| n == &func.name) {
            if let Some(code) = code_of(compiled, &func) {
                collect_lams_from(code, &mut out, &mut seen, &mut next);
            }
        }
    }
    for key in &sel.methods {
        if let Some(func) = type_method(checker, key) {
            if let Some(code) = code_of(compiled, &func) {
                collect_lams_from(code, &mut out, &mut seen, &mut next);
            }
        }
    }
    for key in &sel.mod_fns {
        if let Some(func) = module_fn_key(checker, key) {
            if let Some(code) = code_of(compiled, &func) {
                collect_lams_from(code, &mut out, &mut seen, &mut next);
            }
        }
    }
    out
}

fn collect_lams_from(func: &BcFn, out: &mut Vec<Lam>, seen: &mut HashSet<usize>, next: &mut i32) {
    for inst in &func.insts {
        if inst.op != Op::Closure {
            continue;
        }
        let (Some(proto), Some(code)) = (inst.proto.clone(), inst.code.clone()) else {
            continue;
        };
        let ptr = Rc::as_ptr(&proto) as usize;
        if !seen.insert(ptr) {
            continue;
        }
        let name = format!("rg_fn_lam{next}");
        *next += 1;
        let ncopy = code.arity as i32 + inst.c.max(0);
        out.push(Lam {
            proto: ptr,
            func: proto,
            code: code.clone(),
            name,
            ncopy,
        });
        collect_lams_from(&code, out, seen, next);
    }
}

fn code_of<'a>(compiled: &'a HashMap<String, Option<Rc<BcFn>>>, func: &FnDecl) -> Option<&'a BcFn> {
    compiled
        .get(&compile::fn_key(func))
        .and_then(|c| c.as_deref())
}

fn ordered_method_pairs(checker: &Checker) -> Vec<(String, FnRc)> {
    let methods = checker.type_methods.borrow();
    let mut out = Vec::new();
    for (ty, group) in methods.iter() {
        for (name, func) in group {
            out.push((format!("{ty}.{name}"), func.clone()));
        }
    }
    out
}

fn ordered_static(checker: &Checker) -> Vec<(String, String, FnRc)> {
    let methods = checker.static_methods.borrow();
    let mut out = Vec::new();
    for (ty, group) in methods.iter() {
        for (name, func) in group {
            out.push((ty.clone(), name.clone(), func.clone()));
        }
    }
    out
}

fn ordered_parents(checker: &Checker) -> Vec<(String, String)> {
    checker
        .class_parents
        .borrow()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn ordered_enums(checker: &Checker) -> Vec<rosegold_syntax::EnumDecl> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for en in checker.enums.borrow().values() {
        if seen.insert(en.name.clone()) {
            out.push((**en).clone());
        }
    }
    for module in checker.loaded.borrow().values() {
        let module = module.borrow();
        for en in module.enums.values().chain(module.export_enums.values()) {
            if seen.insert(en.name.clone()) {
                out.push((**en).clone());
            }
        }
    }
    out
}

fn type_method(checker: &Checker, key: &str) -> Option<FnRc> {
    let (ty, name) = split_key(key);
    checker.type_methods.borrow().get(&ty)?.get(&name).cloned()
}

fn module_fn(checker: &Checker, module: &str, name: &str) -> Option<FnRc> {
    if module.is_empty() || name.is_empty() {
        return None;
    }
    let loaded = checker.loaded.borrow();
    let module = loaded.get(module)?.clone();
    let module = module.borrow();
    module
        .exports
        .get(name)
        .cloned()
        .or_else(|| module.fns.get(name).cloned())
}

fn module_fn_key(checker: &Checker, key: &str) -> Option<FnRc> {
    let (module, name) = split_key(key);
    if module.is_empty() {
        return None;
    }
    module_fn(checker, &module, &name)
}

fn split_key(key: &str) -> (String, String) {
    match key.rfind('.') {
        Some(i) => (key[..i].to_string(), key[i + 1..].to_string()),
        None => (String::new(), key.to_string()),
    }
}

fn method_type(key: &str) -> String {
    split_key(key).0
}

fn method_name(key: &str) -> String {
    split_key(key).1
}

fn super_hit(checker: &Checker, module: &str, name: &str) -> (String, bool) {
    if module.is_empty() || name.is_empty() {
        return (String::new(), false);
    }
    let (defined, func) = checker.lookup_method(module, name);
    match func {
        Some(func) if !func.is_abstract && !defined.is_empty() => (defined, func.is_async),
        _ => (String::new(), false),
    }
}

fn is_async(checker: &Checker, name: &str) -> bool {
    checker.fns.borrow().get(name).is_some_and(|f| f.is_async)
}

fn callee_async(checker: &Checker, module: &str, name: &str) -> bool {
    if !module.is_empty() {
        if let Some(func) = module_fn(checker, module, name) {
            return func.is_async;
        }
        return checker
            .lookup_static(module, name)
            .1
            .is_some_and(|func| func.is_async);
    }
    is_async(checker, name)
}

fn call_symbol(checker: &Checker, module: &str, name: &str) -> String {
    if module_fn(checker, module, name).is_some() {
        return mangle_mod(module, name);
    }
    let (defined, static_fn) = checker.lookup_static(module, name);
    if static_fn.is_some() {
        let ty = if defined.is_empty() {
            module
        } else {
            defined.as_str()
        };
        return mangle_method(ty, name);
    }
    mangle_mod(module, name)
}

fn is_enum_variant(checker: &Checker, name: &str) -> bool {
    if checker
        .enums
        .borrow()
        .values()
        .any(|en| en.variants.iter().any(|v| v.name == name))
    {
        return true;
    }
    checker.loaded.borrow().values().any(|module| {
        let module = module.borrow();
        module
            .enums
            .values()
            .chain(module.export_enums.values())
            .any(|en| en.variants.iter().any(|v| v.name == name))
    })
}

fn is_signal_method(name: &str) -> bool {
    matches!(
        name,
        "connect" | "connect_once" | "disconnect" | "emit" | "emit_deferred"
    )
}

fn is_builtin_call(module: &str, name: &str) -> bool {
    module.is_empty()
        && matches!(
            name,
            "print" | "len" | "assert" | "__fmt" | "__assert" | "__debug" | "__clone" | "__eq"
        )
}

fn is_host_call(module: &str, name: &str) -> bool {
    if module.is_empty() {
        return matches!(name, "argv" | "argv_len");
    }
    match module {
        "Future" => matches!(name, "all" | "race"),
        "process" => matches!(
            name,
            "argv" | "argc" | "env" | "has_env" | "run" | "run_opts"
        ),
        "checks" => matches!(name, "eq" | "neq" | "eq_string" | "that" | "truthy"),
        "__time" => matches!(name, "now" | "sleep" | "delay"),
        "__math" => matches!(
            name,
            "pow"
                | "powf"
                | "atan2"
                | "random"
                | "rand_int"
                | "sin"
                | "cos"
                | "sqrt"
                | "to_int"
                | "to_float"
                | "floor"
                | "ceil"
                | "seed"
        ),
        "__str" => matches!(
            name,
            "slice"
                | "replace"
                | "repeat"
                | "contains"
                | "starts_with"
                | "ends_with"
                | "split"
                | "find"
                | "cmp"
                | "length"
                | "is_empty"
                | "upper"
                | "lower"
                | "trim"
                | "bytes"
                | "utf8"
        ),
        "__uuid" => matches!(name, "v4" | "parse" | "valid"),
        "__path" => matches!(name, "join" | "parent" | "stem"),
        "__os" => matches!(
            name,
            "platform"
                | "arch"
                | "family"
                | "line_sep"
                | "path_sep"
                | "exe_suffix"
                | "hostname"
                | "username"
                | "home_dir"
                | "temp_dir"
                | "cpu_count"
                | "pid"
                | "cwd"
                | "chdir"
                | "set_env"
                | "remove_env"
                | "env"
                | "exit"
                | "is_file"
                | "is_dir"
                | "mkdir"
                | "metadata"
        ),
        "__sys" => matches!(name, "version" | "backend" | "flush" | "flush_err"),
        "__io" => matches!(
            name,
            "exists"
                | "remove"
                | "read_text"
                | "read_lines"
                | "write_text"
                | "list_dir"
                | "mkdir"
                | "copy"
                | "rename"
                | "read_bytes"
                | "write_bytes"
                | "read_line"
                | "read_stdin"
                | "root"
                | "set_root"
        ),
        "__json" => matches!(name, "parse" | "valid" | "stringify"),
        "__audio" => matches!(
            name,
            "backend"
                | "load"
                | "load_bytes"
                | "play"
                | "stop"
                | "stop_all"
                | "set_volume"
                | "volume"
                | "wait"
                | "playing"
                | "tone"
                | "unload"
                | "duration_ms"
                | "sample_rate"
                | "channels"
        ),
        "__compress" => matches!(
            name,
            "gzip" | "gunzip" | "deflate" | "inflate" | "zlib" | "unzlib"
        ),
        "__toml" | "__yaml" => matches!(name, "parse" | "valid" | "stringify"),
        "__log" => matches!(name, "level" | "set_level" | "write"),
        "__http" => matches!(name, "request"),
        "__regex" => matches!(
            name,
            "valid"
                | "is_match"
                | "find"
                | "find_match"
                | "captures"
                | "findall"
                | "replace"
                | "split"
        ),
        "__view" => matches!(
            name,
            "call_body"
                | "write_int"
                | "write_string"
                | "write_bool"
                | "watch"
                | "set_redraw"
                | "nav_push"
                | "nav_pop"
                | "nav_len"
                | "nav_body"
                | "nav_sheet"
                | "nav_dismiss"
                | "nav_has_sheet"
                | "nav_sheet_body"
                | "tab_add"
                | "tab_len"
                | "tab_body"
                | "tab_bind"
                | "tab_pick"
                | "redraw_begin"
                | "redraw_end"
                | "invalidate"
        ),
        "__ui" => matches!(
            name,
            "backend"
                | "platform"
                | "supports"
                | "mapped"
                | "dom_begin"
                | "dom_widget"
                | "dom_end"
                | "use"
                | "open"
                | "close"
                | "alive"
                | "show"
                | "hide"
                | "title"
                | "set_title"
                | "width"
                | "height"
                | "set_size"
                | "clear"
                | "fill"
                | "line"
                | "stroke_rect"
                | "fill_round"
                | "stroke_round"
                | "image_rgb"
                | "image"
                | "image_width"
                | "image_height"
                | "clip_push"
                | "clip_pop"
                | "text"
                | "text_width"
                | "font_height"
                | "present"
                | "wait"
                | "run"
                | "cursor"
                | "mouse_x"
                | "mouse_y"
                | "mouse_down"
                | "take_click"
                | "take_right_click"
                | "feed_click"
                | "feed_right_click"
                | "feed_mouse"
                | "feed_down"
                | "take_key"
                | "key_code"
                | "key_text"
                | "feed_key"
                | "take_scroll"
                | "scroll_dx"
                | "scroll_dy"
                | "feed_scroll"
                | "set_frame"
                | "clipboard_get"
                | "clipboard_set"
                | "appearance"
                | "open_file"
                | "save_file"
                | "notify"
                | "on_appearance"
                | "poll_appearance"
                | "mobile_haptic"
                | "mobile_share"
                | "mobile_safe"
                | "mobile_permission"
                | "mobile_request_permission"
                | "mobile_on_lifecycle"
                | "mobile_on_back"
                | "win_tray"
                | "win_tray_menu"
                | "win_tray_clear"
                | "win_on_tray"
                | "win_taskbar_progress"
                | "win_taskbar_state"
                | "win_taskbar_badge"
                | "win_toast"
                | "win_on_toast"
                | "win_jump_list"
                | "linux_tray"
                | "linux_tray_menu"
                | "linux_tray_clear"
                | "linux_on_tray"
                | "linux_notify"
                | "mac_menu_bar"
                | "mac_menu_item"
                | "mac_menu_clear"
                | "mac_on_menu"
                | "mac_dock_badge"
                | "mac_dock_menu"
                | "mac_on_dock"
                | "mac_titlebar"
                | "mac_vibrancy"
                | "web_path"
                | "web_go"
                | "web_on_route"
                | "web_storage_get"
                | "web_storage_set"
                | "web_storage_remove"
                | "web_dom_create"
                | "web_dom_text"
                | "web_dom_attr"
                | "web_dom_remove"
                | "poll"
                | "next_frame"
                | "count"
        ),
        _ => false,
    }
}

fn godot_stub(func: &FnDecl) -> bool {
    func.file.replace('\\', "/").ends_with("/godot/lib.rg")
}

fn has_type_signals(checker: &Checker) -> bool {
    checker
        .type_signals
        .borrow()
        .values()
        .any(|m| !m.is_empty())
}

fn intern_type_signals(checker: &Checker, strings: &mut Vec<String>) {
    for (ty, sigs) in signal_pairs(checker) {
        intern(strings, &ty);
        for (name, _) in sigs {
            intern(strings, &name);
        }
    }
}

fn emit_type_signals(ir: &mut String, checker: &Checker, strings: &mut Vec<String>) {
    for (ty, sigs) in signal_pairs(checker) {
        for (name, arity) in sigs {
            let t = intern(strings, &ty);
            let n = intern(strings, &name);
            ir.push_str(&format!(
                "  call void @rg_register_type_signal(ptr @str{t}, ptr @str{n}, i32 {arity})\n"
            ));
        }
    }
}

fn signal_pairs(checker: &Checker) -> Vec<(String, Vec<(String, i32)>)> {
    checker
        .type_signals
        .borrow()
        .iter()
        .map(|(ty, sigs)| {
            (
                ty.clone(),
                sigs.iter().map(|(n, a)| (n.clone(), *a)).collect(),
            )
        })
        .collect()
}

fn intern_enums(checker: &Checker, strings: &mut Vec<String>) {
    for en in ordered_enums(checker) {
        intern(strings, &en.name);
        for v in &en.variants {
            intern(strings, &v.name);
            if variant_names(v) {
                let n = v.arity.max(v.field_names.len() as i32);
                for i in 0..n {
                    let field = v
                        .field_names
                        .get(i as usize)
                        .map(String::as_str)
                        .unwrap_or("");
                    intern(strings, field);
                }
            }
        }
    }
}

fn variant_names(v: &rosegold_syntax::EnumVariant) -> bool {
    v.field_names.iter().any(|f| !f.is_empty())
}

fn emit_enum_tables(ir: &mut String, en: &rosegold_syntax::EnumDecl, strings: &mut Vec<String>) {
    let mut any = false;
    for v in &en.variants {
        if !variant_names(v) || v.arity <= 0 {
            continue;
        }
        any = true;
        ir.push_str(&format!(
            "@{} = private unnamed_addr constant [{} x ptr] [",
            enum_fields(&en.name, &v.name),
            v.arity
        ));
        for i in 0..v.arity {
            if i > 0 {
                ir.push_str(", ");
            }
            let field = v
                .field_names
                .get(i as usize)
                .map(String::as_str)
                .unwrap_or("");
            ir.push_str(&format!("ptr @str{}", intern(strings, field)));
        }
        ir.push_str("]\n");
    }
    if any {
        ir.push('\n');
    }
}

fn emit_enum_regs(ir: &mut String, en: &rosegold_syntax::EnumDecl, strings: &mut Vec<String>) {
    let type_id = intern(strings, &en.name);
    for v in &en.variants {
        let var_id = intern(strings, &v.name);
        let fields = if variant_names(v) && v.arity > 0 {
            format!("@{}", enum_fields(&en.name, &v.name))
        } else {
            "null".to_string()
        };
        ir.push_str(&format!(
            "  call void @rg_register_enum(ptr @str{type_id}, ptr @str{var_id}, i32 {}, ptr {fields})\n",
            v.arity
        ));
    }
}

fn enum_fields(ty: &str, variant: &str) -> String {
    format!("enumfields_{}_{}", ident(ty), ident(variant))
}

fn layouts(checker: &Checker) -> IndexMap<String, Vec<String>> {
    checker
        .all_types
        .borrow()
        .iter()
        .map(|(k, v)| (k.clone(), v.borrow().fields.clone()))
        .collect()
}

fn intern_extern(func: &FnDecl, strings: &mut Vec<String>) {
    if !func.is_extern() {
        return;
    }
    intern(strings, &func.extern_lang);
    intern(strings, &func.extern_lib);
    intern(strings, &func.extern_symbol);
    intern(strings, &func.param_types.join("|"));
    intern(strings, &func.return_type);
}

fn intern_ffi(checker: &Checker, strings: &mut Vec<String>) {
    intern(strings, &checker.file);
    for func in compile::entry_fns(checker) {
        intern_extern(&func, strings);
    }
    for func in checker.fns.borrow().values() {
        intern_extern(func, strings);
    }
    for methods in checker.type_methods.borrow().values() {
        for func in methods.values() {
            intern_extern(func, strings);
        }
    }
    for methods in checker.static_methods.borrow().values() {
        for func in methods.values() {
            intern_extern(func, strings);
        }
    }
    let loaded = checker.loaded.borrow();
    for module in loaded.values() {
        let module = module.borrow();
        for func in module
            .fns
            .values()
            .chain(module.exports.values())
            .chain(module.from_fns.values())
        {
            intern_extern(func, strings);
        }
        for group in module.ufcs_fns.values() {
            for func in group {
                intern_extern(func, strings);
            }
        }
    }
    drop(loaded);
    let types = checker.all_types.borrow();
    for (name, decl) in types.iter() {
        let decl = decl.borrow();
        intern(strings, name);
        for field in &decl.fields {
            intern(strings, field);
        }
        for ty in &decl.field_types {
            intern(strings, ty);
        }
    }
}

fn emit_ffi_tables(ir: &mut String, checker: &Checker, strings: &mut Vec<String>) {
    let types = checker.all_types.borrow();
    let mut any = false;
    for (name, decl) in types.iter() {
        let decl = decl.borrow();
        if decl.fields.is_empty() {
            continue;
        }
        any = true;
        ir.push_str(&format!(
            "@ffi_fields_{} = private unnamed_addr constant [{} x ptr] [",
            ident(name),
            decl.fields.len()
        ));
        for (i, field) in decl.fields.iter().enumerate() {
            if i > 0 {
                ir.push_str(", ");
            }
            ir.push_str(&format!("ptr @str{}", intern(strings, field)));
        }
        ir.push_str("]\n");
        ir.push_str(&format!(
            "@ffi_ftypes_{} = private unnamed_addr constant [{} x ptr] [",
            ident(name),
            decl.fields.len()
        ));
        for (i, _) in decl.fields.iter().enumerate() {
            if i > 0 {
                ir.push_str(", ");
            }
            let ty = decl.field_types.get(i).map(String::as_str).unwrap_or("");
            ir.push_str(&format!("ptr @str{}", intern(strings, ty)));
        }
        ir.push_str("]\n");
    }
    if any {
        ir.push('\n');
    }
}

fn emit_ffi_init(ir: &mut String, checker: &Checker, strings: &mut Vec<String>) {
    let script = intern(strings, &checker.file);
    ir.push_str(&format!(
        "  call void @rg_ffi_set_script(ptr @str{script})\n"
    ));
    let types = checker.all_types.borrow();
    for (name, decl) in types.iter() {
        let decl = decl.borrow();
        if decl.fields.is_empty() {
            continue;
        }
        let nid = intern(strings, name);
        ir.push_str(&format!(
            "  call void @rg_ffi_type(ptr @str{nid}, ptr @ffi_fields_{}, ptr @ffi_ftypes_{}, i32 {})\n",
            ident(name),
            ident(name),
            decl.fields.len()
        ));
    }
}

fn emit_field_table(ir: &mut String, ty: &str, fields: &[String], strings: &mut Vec<String>) {
    if fields.is_empty() {
        return;
    }
    ir.push_str(&format!(
        "@fields_{} = private unnamed_addr constant [{} x ptr] [",
        ident(ty),
        fields.len()
    ));
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            ir.push_str(", ");
        }
        ir.push_str(&format!("ptr @str{}", intern(strings, field)));
    }
    ir.push_str("]\n");
}

fn emit_godot_forward(ir: &mut String, ty: &str, method: &str, strings: &mut Vec<String>) {
    let id = intern(strings, method);
    ir.push_str(&format!(
        "define void @{}(ptr %out, ptr %args, i32 %argc) {{\nentry:\n  call void @rg_godot_call(ptr %out, ptr @str{id}, ptr %args, i32 %argc)\n  ret void\n}}\n",
        mangle_method(ty, method)
    ));
}

fn test_fns(
    checker: &Checker,
    compiled: &HashMap<String, Option<Rc<BcFn>>>,
    sel: &Selection,
) -> Vec<String> {
    compile::entry_fns(checker)
        .into_iter()
        .filter(|f| {
            f.is_test
                && f.module.is_empty()
                && code_of(compiled, f).is_some()
                && sel.fns.iter().any(|n| n == &f.name)
        })
        .map(|f| f.name.clone())
        .collect()
}

fn emit_test_main(
    ir: &mut String,
    checker: &Checker,
    compiled: &HashMap<String, Option<Rc<BcFn>>>,
    sel: &Selection,
    strings: &mut Vec<String>,
    need_init: bool,
) {
    let tests = test_fns(checker, compiled, sel);
    if tests.is_empty() {
        return;
    }
    let any_async = tests.iter().any(|n| is_async(checker, n));
    ir.push_str("define i32 @main(i32 %argc, ptr %argv) {\nentry:\n");
    ir.push_str("  call void @rg_set_argv(i32 %argc, ptr %argv)\n");
    emit_ffi_init(ir, checker, strings);
    ir.push_str("  %ret = alloca %RGValue\n  %err = alloca %RGValue\n  %failed = alloca i32\n");
    ir.push_str("  call void @rg_zero(ptr %ret, i32 1)\n  call void @rg_zero(ptr %err, i32 1)\n  store i32 0, ptr %failed\n");
    if need_init {
        ir.push_str("  call void @rg_init_methods()\n");
    }
    if any_async {
        ir.push_str("  %fut = alloca %RGValue\n  call void @rg_zero(ptr %fut, i32 1)\n");
    }
    for (i, name) in tests.iter().enumerate() {
        let sid = intern(strings, name);
        ir.push_str("  call void @rg_set_void(ptr %ret)\n");
        if is_async(checker, name) {
            ir.push_str(&format!(
                "  call void @rg_spawn(ptr %fut, ptr @{}, ptr null, i32 0)\n  call void @rg_await(ptr %ret, ptr %fut)\n",
                mangle(name)
            ));
        } else {
            ir.push_str(&format!(
                "  call void @{}(ptr %ret, ptr null, i32 0)\n",
                mangle(name)
            ));
        }
        ir.push_str(&format!("  %h{i} = call i32 @rg_has_throw()\n"));
        ir.push_str(&format!("  %c{i} = icmp ne i32 %h{i}, 0\n"));
        ir.push_str(&format!("  br i1 %c{i}, label %fail{i}, label %ok{i}\n"));
        ir.push_str(&format!(
            "ok{i}:\n  call void @rg_test_ok(ptr @str{sid})\n  br label %next{i}\n"
        ));
        ir.push_str(&format!(
            "fail{i}:\n  call void @rg_catch(ptr %err)\n  call void @rg_test_fail(ptr @str{sid}, ptr %err)\n  %f{i} = load i32, ptr %failed\n  %fn{i} = add i32 %f{i}, 1\n  store i32 %fn{i}, ptr %failed\n  br label %next{i}\nnext{i}:\n"
        ));
    }
    ir.push_str("  %fend = load i32, ptr %failed\n");
    ir.push_str(&format!("  %passed = sub i32 {}, %fend\n", tests.len()));
    ir.push_str(&format!(
        "  call void @rg_test_summary(i32 %passed, i32 {})\n",
        tests.len()
    ));
    ir.push_str(
        "  %any = icmp ne i32 %fend, 0\n  %code = zext i1 %any to i32\n  ret i32 %code\n}\n",
    );
}

fn collect_strings(func: &BcFn, strings: &mut Vec<String>) {
    for inst in &func.insts {
        if matches!(
            inst.op,
            Op::Struct
                | Op::Member
                | Op::FieldSet
                | Op::Method
                | Op::LoadEnum
                | Op::MatchVar
                | Op::Payload
                | Op::LoadSignal
                | Op::LoadSingleton
                | Op::Call
                | Op::Static
                | Op::LoadFn
                | Op::Extern
        ) {
            if !inst.s.is_empty() {
                intern(strings, &inst.s);
            }
            if matches!(inst.op, Op::Call | Op::Static) {
                intern(strings, &inst.module);
            }
        }
        if inst.op == Op::Extern {
            if let Some(func) = inst.proto.as_deref() {
                intern_extern(func, strings);
            }
        }
        if inst.op == Op::LoadConst {
            if let Some(Const::Str(s)) = func.constants.get(inst.b as usize) {
                intern(strings, s);
            }
        }
        if inst.op == Op::Closure {
            if let Some(code) = inst.code.as_deref() {
                collect_strings(code, strings);
            }
        }
    }
}

fn deprecated_text(name: &str) -> String {
    format!("warning: '{name}' is deprecated")
}

fn intern_deprecated(checker: &Checker, sel: &Selection, strings: &mut Vec<String>) {
    for func in compile::entry_fns(checker) {
        if func.is_deprecated && sel.fns.iter().any(|n| n == &func.name) {
            intern(strings, &deprecated_text(&func.name));
        }
    }
    for key in &sel.methods {
        if let Some(func) = type_method(checker, key) {
            if func.is_deprecated {
                intern(strings, &deprecated_text(&func.name));
            }
        }
    }
    for key in &sel.mod_fns {
        if let Some(func) = module_fn_key(checker, key) {
            if func.is_deprecated {
                intern(strings, &deprecated_text(&func.name));
            }
        }
    }
    for (_, _, func) in ordered_static(checker) {
        if func.is_deprecated {
            intern(strings, &deprecated_text(&func.name));
        }
    }
}

fn intern(strings: &mut Vec<String>, s: &str) -> usize {
    if let Some(i) = strings.iter().position(|c| c == s) {
        return i;
    }
    strings.push(s.to_string());
    strings.len() - 1
}

fn emit_string_global(ir: &mut String, id: usize, s: &str) {
    let marker = format!("@str{id} =");
    if ir.contains(&marker) {
        return;
    }
    let mut raw = s.as_bytes().to_vec();
    raw.push(0);
    ir.push_str(&format!(
        "@str{id} = private unnamed_addr constant [{} x i8] c\"{}\"\n",
        raw.len(),
        llvm_bytes(&raw)
    ));
}

fn llvm_bytes(raw: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut ss = String::new();
    for &b in raw {
        if (32..127).contains(&b) && b != b'"' && b != b'\\' {
            ss.push(b as char);
        } else {
            ss.push('\\');
            ss.push(HEX[(b >> 4) as usize] as char);
            ss.push(HEX[(b & 15) as usize] as char);
        }
    }
    ss
}

fn llvm_double(n: f64) -> String {
    if n.is_nan() {
        return "0x7FF8000000000000".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_positive() {
            "0x7FF0000000000000".to_string()
        } else {
            "0xFFF0000000000000".to_string()
        };
    }
    let s = format_float(n);
    if !s.contains('.') && !s.contains('E') && !s.contains('e') {
        format!("{s}.0")
    } else {
        s
    }
}

fn format_float(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_positive() {
            "Infinity"
        } else {
            "-Infinity"
        }
        .to_string();
    }
    let mut s = format!("{}", n);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    s
}

fn ident(name: &str) -> String {
    if name.is_empty() {
        return "anon".to_string();
    }
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn mangle_atom(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            out.push('_');
            out.push_str(&format!("{:02x}", c as u32));
        }
    }
    if out.is_empty() {
        "anon".to_string()
    } else {
        format!("{}_{}", name.len(), out)
    }
}

fn mangle(name: &str) -> String {
    format!("rg_fn_{}", ident(name))
}

fn mangle_mod(module: &str, name: &str) -> String {
    format!("rg_mod_{}_{}", mangle_atom(module), mangle_atom(name))
}

fn mangle_method(ty: &str, method: &str) -> String {
    format!("rg_meth_{}_{}", mangle_atom(ty), mangle_atom(method))
}

fn bin_op_id(op: &str) -> i32 {
    match op {
        "+" => 1,
        "-" => 2,
        "*" => 3,
        "/" => 4,
        "%" => 5,
        "==" => 6,
        "!=" => 7,
        "<" => 8,
        ">" => 9,
        "<=" => 10,
        ">=" => 11,
        "<<" => 12,
        ">>" => 13,
        "&" => 14,
        "^" => 15,
        "|" => 16,
        _ => -1,
    }
}

fn unary_op_id(op: &str) -> i32 {
    match op {
        "-" => 1,
        "!" => 2,
        "~" => 3,
        _ => -1,
    }
}

fn method_op_id(name: &str) -> i32 {
    match name {
        "len" => 1,
        "push" => 2,
        "pop" => 3,
        "has" => 4,
        "keys" => 5,
        "remove" => 6,
        "insert" => 7,
        "values" => 8,
        _ => -1,
    }
}

struct Dbg {
    nodes: Vec<String>,
    files: HashMap<String, i32>,
    locs: HashMap<String, i32>,
    sub_ty: i32,
    cu: i32,
    dwarf: i32,
    dbg_ver: i32,
}

impl Dbg {
    fn new(path: &str) -> Self {
        let mut dbg = Dbg {
            nodes: Vec::new(),
            files: HashMap::new(),
            locs: HashMap::new(),
            sub_ty: 0,
            cu: 0,
            dwarf: 0,
            dbg_ver: 0,
        };
        let empty = dbg.add("!{}");
        let file = dbg.file_id(path);
        dbg.cu = dbg.add(&format!(
            "distinct !DICompileUnit(language: DW_LANG_C99, file: !{file}, producer: \"RoseGold\", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, enums: !{empty})"
        ));
        dbg.sub_ty = dbg.add(&format!("!DISubroutineType(types: !{empty})"));
        dbg.dwarf = dbg.add("!{i32 7, !\"Dwarf Version\", i32 4}");
        dbg.dbg_ver = dbg.add("!{i32 2, !\"Debug Info Version\", i32 3}");
        dbg
    }

    fn subprogram(&mut self, name: &str, path: &str, line: u32) -> i32 {
        let file = self.file_id(path);
        let name = if name.is_empty() { "fn" } else { name };
        let line = line.max(1);
        self.add(&format!(
            "distinct !DISubprogram(name: \"{}\", scope: !{file}, file: !{file}, line: {line}, type: !{}, spFlags: DISPFlagDefinition, unit: !{})",
            esc(name),
            self.sub_ty,
            self.cu
        ))
    }

    fn location(&mut self, sp: i32, line: u32, col: u32) -> i32 {
        let line = line.max(1);
        let col = col.max(1);
        let key = format!("{sp}:{line}:{col}");
        if let Some(hit) = self.locs.get(&key) {
            return *hit;
        }
        let id = self.add(&format!(
            "!DILocation(line: {line}, column: {col}, scope: !{sp})"
        ));
        self.locs.insert(key, id);
        id
    }

    fn emit(&self, ir: &mut String) {
        ir.push('\n');
        ir.push_str(&format!("!llvm.dbg.cu = !{{!{}}}\n", self.cu));
        ir.push_str(&format!(
            "!llvm.module.flags = !{{!{}, !{}}}\n",
            self.dwarf, self.dbg_ver
        ));
        for node in &self.nodes {
            ir.push_str(node);
            ir.push('\n');
        }
    }

    fn file_id(&mut self, path: &str) -> i32 {
        let (key, file, dir) = split_source_path(path);
        if let Some(hit) = self.files.get(&key) {
            return *hit;
        }
        let id = self.add(&format!(
            "!DIFile(filename: \"{}\", directory: \"{}\")",
            esc(&file),
            esc(&dir)
        ));
        self.files.insert(key, id);
        id
    }

    fn add(&mut self, body: &str) -> i32 {
        let id = self.nodes.len() as i32;
        self.nodes.push(format!("!{id} = {body}"));
        id
    }
}

fn attach_dbg(ir: &mut String, dbg: &mut Dbg, sp: i32, line: u32, col: u32) {
    let Some(nl) = ir.rfind('\n') else {
        return;
    };
    let last = &ir[..nl];
    let prev = last.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let text = last[prev..].trim();
    if text.is_empty() || text.ends_with(':') || text.starts_with(';') {
        return;
    }
    let tag = format!(", !dbg !{}", dbg.location(sp, line, col));
    ir.insert_str(nl, &tag);
}

fn attach_new_lines(ir: &mut String, from: usize, dbg: &mut Dbg, sp: i32, line: u32, col: u32) {
    let tag = format!(", !dbg !{}", dbg.location(sp, line, col));
    let mut i = from;
    while i < ir.len() {
        let Some(rel) = ir[i..].find('\n') else {
            break;
        };
        let nl = i + rel;
        let text = ir[i..nl].trim();
        if !text.is_empty()
            && !text.ends_with(':')
            && !text.starts_with(';')
            && !text.contains("!dbg")
        {
            ir.insert_str(nl, &tag);
            i = nl + tag.len() + 1;
        } else {
            i = nl + 1;
        }
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn split_source_path(path: &str) -> (String, String, String) {
    let raw = if path.is_empty() { "unknown.rg" } else { path };
    let path = PathBuf::from(raw);
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let path = normalize_path(&path);
    let key = path.display().to_string().replace('\\', "/");
    let file = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| key.clone());
    let dir = path
        .parent()
        .map(|p| p.display().to_string().replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ".".to_string());
    (key, file, dir)
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

struct GodotParam {
    name: String,
    ty: String,
}

struct GodotMember {
    name: String,
    ty: String,
    returns: String,
    literal: String,
    struct_name: String,
    exported: bool,
    data: bool,
    hint: String,
    hint_type: i32,
    params: Vec<GodotParam>,
}

struct GodotModel {
    class_name: String,
    global_name: String,
    base: String,
    source: String,
    methods: Vec<GodotMember>,
    vars: Vec<GodotMember>,
    signals: Vec<GodotMember>,
    structs: Vec<GodotMember>,
}

fn global_class_name(checker: &Checker, script: &ClassDecl) -> String {
    if script.registered {
        return script.name.clone();
    }
    for entry in &checker.program.class_names {
        let parent = checker
            .class_parents
            .borrow()
            .get(&entry.name)
            .cloned()
            .unwrap_or_default();
        if type_head(&parent) == script.name {
            return entry.name.clone();
        }
    }
    String::new()
}

fn godot_model(checker: &Checker) -> Option<GodotModel> {
    let mut classes = Vec::new();
    collect_classes(&checker.program, &mut classes);
    let hits: Vec<ClassDecl> = classes
        .into_iter()
        .filter(|c| engine_base(checker, &c.name).is_some())
        .collect();
    let leaves: Vec<&ClassDecl> = hits
        .iter()
        .filter(|c| {
            !hits
                .iter()
                .any(|other| other.name != c.name && extends_type(checker, &other.name, &c.name))
        })
        .collect();
    if leaves.len() != 1 {
        return None;
    }
    let script = leaves[0];
    let base = engine_base(checker, &script.name)?;
    let mut model = GodotModel {
        class_name: script.name.clone(),
        global_name: global_class_name(checker, script),
        base,
        source: checker.file.clone(),
        methods: Vec::new(),
        vars: Vec::new(),
        signals: Vec::new(),
        structs: Vec::new(),
    };
    for func in &script.methods {
        if func.is_abstract || func.is_static {
            continue;
        }
        let mut member = blank_member();
        member.name = func.name.clone();
        member.returns = func.return_type.clone();
        for (i, name) in func.params.iter().enumerate() {
            if name == "self" {
                continue;
            }
            let ty = func.param_types.get(i).cloned().unwrap_or_default();
            member.params.push(GodotParam {
                name: name.clone(),
                ty,
            });
        }
        model.methods.push(member);
    }
    let mut have = HashSet::new();
    for field in &script.fields {
        model.vars.push(copy_var(field));
        have.insert(field.name.clone());
    }
    let mut ancestor = script.name.clone();
    for _ in 0..32 {
        let parent = checker
            .class_parents
            .borrow()
            .get(&ancestor)
            .cloned()
            .unwrap_or_default();
        if parent.is_empty() {
            break;
        }
        let parent = type_head(&parent);
        if checker.is_engine_class(&parent) {
            break;
        }
        let Some(decl) = find_godot_class(checker, &parent) else {
            break;
        };
        for field in &decl.fields {
            if !have.insert(field.name.clone()) {
                continue;
            }
            model.vars.push(copy_var(field));
        }
        ancestor = parent;
    }
    for st in &checker.program.structs {
        if st.fields.is_empty() {
            let mut row = blank_member();
            row.struct_name = st.name.clone();
            row.data = st.is_data;
            model.structs.push(row);
            continue;
        }
        for (i, name) in st.fields.iter().enumerate() {
            let mut row = blank_member();
            row.struct_name = st.name.clone();
            row.data = st.is_data;
            row.name = name.clone();
            row.ty = st.field_types.get(i).cloned().unwrap_or_default();
            model.structs.push(row);
        }
    }
    for sig in &script.signals {
        let mut member = blank_member();
        member.name = sig.name.clone();
        for (i, name) in sig.params.iter().enumerate() {
            member.params.push(GodotParam {
                name: name.clone(),
                ty: sig.param_types.get(i).cloned().unwrap_or_default(),
            });
        }
        model.signals.push(member);
    }
    Some(model)
}

fn blank_member() -> GodotMember {
    GodotMember {
        name: String::new(),
        ty: String::new(),
        returns: String::new(),
        literal: String::new(),
        struct_name: String::new(),
        exported: false,
        data: false,
        hint: String::new(),
        hint_type: 0,
        params: Vec::new(),
    }
}

fn copy_var(field: &rosegold_syntax::ClassField) -> GodotMember {
    let mut member = blank_member();
    member.name = field.name.clone();
    member.ty = field.ty.clone();
    if let Some(value) = &field.default_value {
        member.literal = json_literal(value);
    }
    member.exported = field.exported;
    if field.has_enum {
        member.hint = field.enum_names.join(",");
        member.hint_type = 2;
    } else if field.has_flags {
        member.hint = field.flag_names.join(",");
        member.hint_type = 6;
    } else if field.has_file {
        member.hint = field.file_filters.join(",");
        member.hint_type = 13;
    } else if field.has_dir {
        member.hint_type = 14;
    } else if field.has_multiline {
        member.hint_type = 18;
    } else if field.has_range {
        let mut hint = if field.range_step.is_empty() {
            format!("{},{}", field.range_min, field.range_max)
        } else {
            format!(
                "{},{},{}",
                field.range_min, field.range_max, field.range_step
            )
        };
        for suffix in &field.range_suffixes {
            hint.push(',');
            hint.push_str(suffix);
        }
        member.hint = hint;
        member.hint_type = 1;
    }
    member
}

fn collect_classes(program: &Program, out: &mut Vec<ClassDecl>) {
    fn walk(mods: &[ModDecl], out: &mut Vec<ClassDecl>) {
        for module in mods {
            out.extend(module.classes.iter().cloned());
            walk(&module.mods, out);
        }
    }
    out.extend(program.classes.iter().cloned());
    walk(&program.mods, out);
}

fn find_godot_class(checker: &Checker, name: &str) -> Option<ClassDecl> {
    if let Some(class) = find_class(&checker.program, name) {
        return Some(class.clone());
    }
    let extras = checker.extras.borrow();
    for extra in extras.iter() {
        if let Some(class) = find_class(extra, name) {
            return Some(class.clone());
        }
    }
    None
}

fn find_class<'a>(program: &'a Program, name: &str) -> Option<&'a ClassDecl> {
    fn walk<'a>(mods: &'a [ModDecl], name: &str) -> Option<&'a ClassDecl> {
        for module in mods {
            if let Some(class) = module.classes.iter().find(|c| c.name == name) {
                return Some(class);
            }
            if let Some(class) = walk(&module.mods, name) {
                return Some(class);
            }
        }
        None
    }
    program
        .classes
        .iter()
        .find(|c| c.name == name)
        .or_else(|| walk(&program.mods, name))
}

fn engine_base(checker: &Checker, name: &str) -> Option<String> {
    let mut cur = name.to_string();
    let mut seen = HashSet::new();
    while !cur.is_empty() && seen.insert(cur.clone()) {
        let parent = checker
            .class_parents
            .borrow()
            .get(&cur)
            .cloned()
            .unwrap_or_default();
        if parent.is_empty() {
            return None;
        }
        let parent = type_head(&parent);
        if reaches_object(checker, &parent) {
            return Some(parent);
        }
        cur = parent;
    }
    None
}

fn reaches_object(checker: &Checker, name: &str) -> bool {
    let mut cur = name.to_string();
    let mut seen = HashSet::new();
    while !cur.is_empty() && seen.insert(cur.clone()) {
        if cur == "Object" {
            return true;
        }
        let parent = checker
            .class_parents
            .borrow()
            .get(&cur)
            .cloned()
            .unwrap_or_default();
        if parent.is_empty() {
            return false;
        }
        cur = type_head(&parent);
    }
    false
}

fn extends_type(checker: &Checker, name: &str, ancestor: &str) -> bool {
    let mut cur = name.to_string();
    let mut seen = HashSet::new();
    while !cur.is_empty() && seen.insert(cur.clone()) {
        let parent = checker
            .class_parents
            .borrow()
            .get(&cur)
            .cloned()
            .unwrap_or_default();
        if parent.is_empty() {
            return false;
        }
        let parent = type_head(&parent);
        if parent == ancestor {
            return true;
        }
        cur = parent;
    }
    false
}

fn godot_manifest(model: &GodotModel, library: &str) -> String {
    format!(
        "{{\n  \"source\": {},\n  \"class\": {},\n  \"global_name\": {},\n  \"base\": {},\n  \"library\": {},\n  \"methods\": {},\n  \"vars\": {},\n  \"signals\": {},\n  \"structs\": {}\n}}\n",
        json_string(&model.source),
        json_string(&model.class_name),
        json_string(&model.global_name),
        json_string(&model.base),
        json_string(library),
        godot_members(&model.methods, true),
        godot_members(&model.vars, false),
        godot_members(&model.signals, true),
        godot_struct_rows(&model.structs)
    )
}

fn godot_struct_rows(items: &[GodotMember]) -> String {
    let mut out = String::from("[\n");
    for (i, member) in items.iter().enumerate() {
        out.push_str("    {\"struct\": ");
        out.push_str(&json_string(&member.struct_name));
        out.push_str(", \"name\": ");
        out.push_str(&json_string(&member.name));
        out.push_str(", \"type\": ");
        out.push_str(&json_string(&member.ty));
        if member.data {
            out.push_str(", \"data\": true");
        }
        out.push('}');
        if i + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]");
    out
}

fn godot_members(items: &[GodotMember], with_params: bool) -> String {
    let mut out = String::from("[\n");
    for (i, member) in items.iter().enumerate() {
        out.push_str("    {\"name\": ");
        out.push_str(&json_string(&member.name));
        if !member.ty.is_empty() {
            out.push_str(", \"type\": ");
            out.push_str(&json_string(&member.ty));
        }
        if !member.returns.is_empty() {
            out.push_str(", \"returns\": ");
            out.push_str(&json_string(&member.returns));
        }
        if !member.literal.is_empty() {
            out.push_str(", \"default\": ");
            out.push_str(&member.literal);
        }
        if member.exported {
            out.push_str(", \"export\": true");
        }
        if !member.hint.is_empty() {
            out.push_str(", \"hint\": ");
            out.push_str(&json_string(&member.hint));
        }
        if member.hint_type != 0 {
            out.push_str(", \"hint_type\": ");
            out.push_str(&member.hint_type.to_string());
        }
        if with_params {
            out.push_str(", \"params\": [");
            for (p, param) in member.params.iter().enumerate() {
                if p > 0 {
                    out.push_str(", ");
                }
                out.push_str("{\"name\": ");
                out.push_str(&json_string(&param.name));
                if !param.ty.is_empty() {
                    out.push_str(", \"type\": ");
                    out.push_str(&json_string(&param.ty));
                }
                out.push('}');
            }
            out.push(']');
        }
        out.push('}');
        if i + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]");
    out
}

fn json_literal(expr: &Expr) -> String {
    match expr.kind {
        ExprKind::Int => expr.number.to_string(),
        ExprKind::Float => format_float(expr.real),
        ExprKind::Bool => expr.boolean_value.to_string(),
        ExprKind::String => json_string(&expr.text),
        _ => String::new(),
    }
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn intern_godot_defaults(
    checker: &Checker,
    class_name: &str,
    strings: &mut Vec<String>,
    types: &mut Vec<String>,
) {
    if class_name.is_empty() || types.iter().any(|t| t == class_name) {
        return;
    }
    types.push(class_name.to_string());
    intern(strings, class_name);
    let fields = checker
        .all_types
        .borrow()
        .get(class_name)
        .map(|st| st.borrow().fields.clone())
        .unwrap_or_default();
    for field in &fields {
        intern(strings, field);
    }
    let defaults = checker
        .field_defaults
        .borrow()
        .get(class_name)
        .cloned()
        .unwrap_or_default();
    for expr in defaults.values() {
        intern_godot_expr(checker, expr, strings, types);
    }
}

fn intern_godot_expr(
    checker: &Checker,
    expr: &Expr,
    strings: &mut Vec<String>,
    types: &mut Vec<String>,
) {
    if expr.kind == ExprKind::String {
        intern(strings, &expr.text);
    }
    if expr.kind == ExprKind::StructLit {
        intern_godot_defaults(checker, &expr.text, strings, types);
    }
    for kid in &expr.kids {
        intern_godot_expr(checker, kid, strings, types);
    }
}

fn emit_local_fields(ir: &mut String, checker: &Checker, ty: &str, strings: &mut Vec<String>) {
    let type_id = intern(strings, ty);
    let mut cur = ty.to_string();
    let mut seen = HashSet::new();
    while !cur.is_empty() && seen.insert(cur.clone()) {
        if checker.is_engine_class(&cur) {
            break;
        }
        let Some(decl) = find_godot_class(checker, &cur) else {
            break;
        };
        for field in &decl.fields {
            let name_id = intern(strings, &field.name);
            ir.push_str(&format!(
                "  call void @rg_register_local(ptr @str{type_id}, ptr @str{name_id})\n"
            ));
        }
        let parent = checker
            .class_parents
            .borrow()
            .get(&cur)
            .cloned()
            .unwrap_or_default();
        cur = if parent.is_empty() {
            String::new()
        } else {
            type_head(&parent)
        };
    }
}

fn emit_godot_new(
    ir: &mut String,
    checker: &Checker,
    model: &GodotModel,
    layouts: &IndexMap<String, Vec<String>>,
    strings: &mut Vec<String>,
) {
    let mut seq = 0i32;
    ir.push_str("define void @rg_godot_new(i64 %object_id, ptr %dest) {\nentry:\n");
    emit_godot_struct(
        ir,
        checker,
        &model.class_name,
        None,
        "%dest",
        layouts,
        strings,
        &mut seq,
    );
    ir.push_str("  call void @rg_godot_bind(ptr %dest, i64 %object_id)\n");
    ir.push_str("  ret void\n}\n\n");
}

fn emit_godot_struct(
    ir: &mut String,
    checker: &Checker,
    ty: &str,
    lit: Option<&Expr>,
    dest: &str,
    layouts: &IndexMap<String, Vec<String>>,
    strings: &mut Vec<String>,
    seq: &mut i32,
) {
    let fields = layouts.get(ty).cloned().unwrap_or_default();
    let type_id = intern(strings, ty);
    let is_data = if checker.is_data_type(ty) { 1 } else { 0 };
    let field_ptr = if fields.is_empty() {
        "null".to_string()
    } else {
        format!("@fields_{}", ident(ty))
    };
    if fields.is_empty() {
        ir.push_str(&format!(
            "  call void @rg_struct(ptr {dest}, ptr @str{type_id}, ptr null, i32 0, ptr {field_ptr}, i32 {is_data})\n"
        ));
        return;
    }
    let slots_n = *seq;
    *seq += 1;
    let slots = format!("%gs{slots_n}");
    ir.push_str(&format!(
        "  {slots} = alloca [{} x %RGValue]\n",
        fields.len()
    ));
    ir.push_str(&format!(
        "  call void @rg_zero(ptr {slots}, i32 {})\n",
        fields.len()
    ));
    let defaults = checker
        .field_defaults
        .borrow()
        .get(ty)
        .cloned()
        .unwrap_or_default();
    for (i, field) in fields.iter().enumerate() {
        let slot_n = *seq;
        *seq += 1;
        let slot = format!("%gp{slot_n}");
        ir.push_str(&format!(
            "  {slot} = getelementptr inbounds [{} x %RGValue], ptr {slots}, i32 0, i32 {i}\n",
            fields.len()
        ));
        let value = struct_lit_field(lit, field).or_else(|| defaults.get(field));
        let field_ty = field_type_of(checker, ty, field);
        emit_godot_value(ir, checker, value, &field_ty, &slot, layouts, strings, seq);
    }
    ir.push_str(&format!(
        "  call void @rg_struct(ptr {dest}, ptr @str{type_id}, ptr {slots}, i32 {}, ptr {field_ptr}, i32 {is_data})\n",
        fields.len()
    ));
    for i in 0..fields.len() {
        ir.push_str(&format!(
            "  %gd{slots_n}_{i} = getelementptr inbounds [{} x %RGValue], ptr {slots}, i32 0, i32 {i}\n",
            fields.len()
        ));
        ir.push_str(&format!("  call void @rg_drop(ptr %gd{slots_n}_{i})\n"));
    }
}

fn struct_lit_field<'a>(lit: Option<&'a Expr>, field: &str) -> Option<&'a Expr> {
    let lit = lit?;
    if lit.kind != ExprKind::StructLit {
        return None;
    }
    lit.names
        .iter()
        .zip(lit.kids.iter())
        .find(|(name, _)| name.as_str() == field)
        .map(|(_, kid)| kid)
}

fn field_type_of(checker: &Checker, ty: &str, field: &str) -> String {
    let types = checker.all_types.borrow();
    let Some(st) = types.get(ty) else {
        return String::new();
    };
    let st = st.borrow();
    st.fields
        .iter()
        .position(|name| name == field)
        .and_then(|i| st.field_types.get(i).cloned())
        .unwrap_or_default()
}

fn emit_godot_value(
    ir: &mut String,
    checker: &Checker,
    expr: Option<&Expr>,
    ty: &str,
    dest: &str,
    layouts: &IndexMap<String, Vec<String>>,
    strings: &mut Vec<String>,
    seq: &mut i32,
) {
    let Some(expr) = expr else {
        emit_godot_zero(ir, ty, dest, strings);
        return;
    };
    match expr.kind {
        ExprKind::Int => {
            ir.push_str(&format!(
                "  call void @rg_set_int(ptr {dest}, i64 {})\n",
                expr.number
            ));
        }
        ExprKind::Float => {
            ir.push_str(&format!(
                "  call void @rg_set_float(ptr {dest}, double {})\n",
                llvm_double(expr.real)
            ));
        }
        ExprKind::Bool => {
            ir.push_str(&format!(
                "  call void @rg_set_bool(ptr {dest}, i32 {})\n",
                if expr.boolean_value { 1 } else { 0 }
            ));
        }
        ExprKind::String => {
            let id = intern(strings, &expr.text);
            ir.push_str(&format!(
                "  call void @rg_set_string(ptr {dest}, ptr @str{id})\n"
            ));
        }
        ExprKind::StructLit => {
            emit_godot_struct(
                ir,
                checker,
                &expr.text,
                Some(expr),
                dest,
                layouts,
                strings,
                seq,
            );
        }
        _ => emit_godot_zero(ir, ty, dest, strings),
    }
}

fn emit_godot_zero(ir: &mut String, ty: &str, dest: &str, strings: &mut Vec<String>) {
    match type_head(ty).as_str() {
        "Int" => ir.push_str(&format!("  call void @rg_set_int(ptr {dest}, i64 0)\n")),
        "Float" => ir.push_str(&format!(
            "  call void @rg_set_float(ptr {dest}, double 0.0)\n"
        )),
        "Bool" => ir.push_str(&format!("  call void @rg_set_bool(ptr {dest}, i32 0)\n")),
        "String" => {
            let id = intern(strings, "");
            ir.push_str(&format!(
                "  call void @rg_set_string(ptr {dest}, ptr @str{id})\n"
            ));
        }
        _ => ir.push_str(&format!("  call void @rg_set_void(ptr {dest})\n")),
    }
}

fn godot_lowered(ir: &str) -> bool {
    !ir.contains("{ not lowered to llvm }") && ir.contains("define void @rg_godot_new(")
}

pub fn fully_lowered(ir: &str) -> bool {
    !ir.contains("{ not lowered to llvm }") && ir.contains("define i32 @main(")
}

pub struct Native {
    pub ok: bool,
    pub exit_code: i32,
    pub stdout: String,
    pub message: String,
}

pub fn link_and_run(
    checker: &Checker,
    test: bool,
    output: Option<&Path>,
    run: bool,
    argv: &[String],
    cwd: &Path,
    headless: bool,
) -> Native {
    link_and_run_stdio(checker, test, output, run, argv, cwd, headless, false, None)
}

pub fn link_and_run_target(
    checker: &Checker,
    test: bool,
    output: Option<&Path>,
    run: bool,
    argv: &[String],
    cwd: &Path,
    headless: bool,
    target: Option<&str>,
) -> Native {
    link_and_run_stdio(
        checker, test, output, run, argv, cwd, headless, false, target,
    )
}

pub fn link_and_run_live(
    checker: &Checker,
    test: bool,
    output: Option<&Path>,
    run: bool,
    argv: &[String],
    cwd: &Path,
    headless: bool,
) -> Native {
    link_and_run_stdio(checker, test, output, run, argv, cwd, headless, true, None)
}

fn link_and_run_stdio(
    checker: &Checker,
    test: bool,
    output: Option<&Path>,
    run: bool,
    argv: &[String],
    cwd: &Path,
    headless: bool,
    live: bool,
    target: Option<&str>,
) -> Native {
    let ir = emit(checker, test);
    if !test && !ir.contains("define i32 @main(") && !ir.contains("{ not lowered to llvm }") {
        return Native {
            ok: true,
            exit_code: 0,
            stdout: String::new(),
            message: String::new(),
        };
    }
    if !fully_lowered(&ir) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "cannot link: some functions were not lowered to llvm".to_string(),
        };
    }
    let triple = target.map(str::trim).filter(|t| !t.is_empty());
    if run {
        if let Some(triple) = triple {
            if !target_runs_on_host(triple) {
                return Native {
                    ok: false,
                    exit_code: 1,
                    stdout: String::new(),
                    message: format!(
                        "llvm --run cannot execute a {triple} binary on this host; use --link -o"
                    ),
                };
            }
        }
    }
    let toolchain = match find_toolchain(triple) {
        Ok(found) => found,
        Err(message) => {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message,
            };
        }
    };
    let clang = toolchain.clang.clone();
    let native = resolve_native_dir(cwd);
    if !is_native_dir(&native) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "native/runtime.c not found".to_string(),
        };
    }
    let cache = match run_cache() {
        Ok(dir) => dir,
        Err(err) => {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err,
            };
        }
    };
    let stamp = link_stamp(
        &ir,
        test,
        &native,
        &clang,
        checker_uses_ffi(checker),
        triple.unwrap_or(""),
    );
    let cached = with_exe(cache.join(format!("l{stamp}")));
    let out = output
        .map(|p| with_exe(cwd.join(p)))
        .unwrap_or_else(|| cached.clone());
    if let Some(parent) = out.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let cached_ok = cached.is_file() && fs::metadata(&cached).map(|m| m.len() > 0).unwrap_or(false);
    if !cached_ok {
        let tmp = match std::env::temp_dir().read_dir() {
            Ok(_) => std::env::temp_dir().join(format!("rg-llvm-{}", std::process::id())),
            Err(err) => {
                return Native {
                    ok: false,
                    exit_code: 1,
                    stdout: String::new(),
                    message: err.to_string(),
                };
            }
        };
        let _ = fs::create_dir_all(&tmp);
        let ll = tmp.join("program.ll");
        if let Err(err) = fs::write(&ll, &ir) {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err.to_string(),
            };
        }
        let runtime = native.join("runtime.c");
        let mut cmd = Command::new(&clang);
        cmd.arg("-std=c11")
            .arg("-O0")
            .arg("-g")
            .arg("-Wno-override-module")
            .arg("-I")
            .arg(native.display().to_string());
        for flag in &toolchain.flags {
            cmd.arg(flag);
        }
        cmd.arg("-o")
            .arg(cached.display().to_string())
            .arg(ll.display().to_string())
            .arg(runtime.display().to_string());
        add_ffi_link_inputs(&mut cmd, &native, checker_uses_ffi(checker));
        add_target_ui_link(&mut cmd, &native, toolchain.os);
        add_http_link_for(&mut cmd, toolchain.os);
        add_audio_link_for(&mut cmd, toolchain.os);
        match toolchain.os {
            TargetOs::Windows => {
                cmd.args([
                    "-luser32",
                    "-lgdi32",
                    "-lole32",
                    "-luuid",
                    "-lshell32",
                    "-lwindowscodecs",
                ]);
            }
            TargetOs::Android => {
                cmd.arg("-lm");
            }
            TargetOs::Ios | TargetOs::Macos => {
                cmd.arg("-lm");
            }
            TargetOs::Linux => {
                cmd.arg("-lm");
                cmd.arg("-ldl");
            }
        }
        let link = cmd.output();
        let _ = fs::remove_dir_all(&tmp);
        let link = match link {
            Ok(link) => link,
            Err(err) => {
                return Native {
                    ok: false,
                    exit_code: 1,
                    stdout: String::new(),
                    message: err.to_string(),
                };
            }
        };
        if !link.status.success() {
            let log = String::from_utf8_lossy(&link.stdout);
            let err = String::from_utf8_lossy(&link.stderr);
            let message = if log.is_empty() && err.is_empty() {
                "clang failed".to_string()
            } else {
                format!("{log}{err}")
            };
            let _ = fs::remove_file(&cached);
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message,
            };
        }
    }
    if !cached.is_file() {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "clang produced no output".to_string(),
        };
    }
    if cached != out {
        if let Err(err) = fs::copy(&cached, &out) {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err.to_string(),
            };
        }
    }
    if !run {
        return Native {
            ok: true,
            exit_code: 0,
            stdout: format!("{}\n", out.display()),
            message: String::new(),
        };
    }
    let mut exec_cmd = Command::new(&out);
    exec_cmd.args(argv).current_dir(cwd);
    exec_cmd.stdin(Stdio::inherit());
    if live {
        exec_cmd.stdout(Stdio::inherit());
        exec_cmd.stderr(Stdio::inherit());
    } else {
        exec_cmd.stdout(Stdio::piped());
        exec_cmd.stderr(Stdio::piped());
    }
    if headless {
        exec_cmd.env("RG_UI_HEADLESS", "1");
        exec_cmd.env("RG_AUDIO_HEADLESS", "1");
    }
    let exec = if live {
        exec_cmd.spawn().and_then(|mut child| {
            let status = child.wait()?;
            Ok(std::process::Output {
                status,
                stdout: Vec::new(),
                stderr: Vec::new(),
            })
        })
    } else {
        exec_cmd.spawn().and_then(|child| child.wait_with_output())
    };
    match exec {
        Ok(exec) => Native {
            ok: exec.status.success(),
            exit_code: exec.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&exec.stdout).into_owned(),
            message: String::from_utf8_lossy(&exec.stderr).into_owned(),
        },
        Err(err) => Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: err.to_string(),
        },
    }
}

pub fn link_godot(checker: &Checker, output: Option<&Path>, cwd: &Path) -> Native {
    let Some(model) = godot_model(checker) else {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "no class extends Node, Node2D, Node3D, or Control".to_string(),
        };
    };
    let ir = emit_godot(checker);
    if !godot_lowered(&ir) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "cannot link: some functions were not lowered to llvm".to_string(),
        };
    }
    for method in &model.methods {
        let sym = mangle_method(&model.class_name, &method.name);
        if !ir.contains(&format!("define void @{sym}(")) {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: format!(
                    "cannot link: {}.{} was not lowered to llvm",
                    model.class_name, method.name
                ),
            };
        }
    }
    let Some(clang) = find_clang() else {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "llvm --godot needs clang on PATH (LLVM 15+)".to_string(),
        };
    };
    let native = resolve_native_dir(cwd);
    if !is_native_dir(&native) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "native/runtime.c not found".to_string(),
        };
    }
    let host = native.join("host_godot.c");
    if !host.is_file() {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "native/host_godot.c not found".to_string(),
        };
    }
    let cache = match run_cache() {
        Ok(dir) => dir,
        Err(err) => {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err,
            };
        }
    };
    let stamp = godot_stamp(&ir, &native, &clang, checker_uses_ffi(checker));
    let cached = with_shared(cache.join(format!("g{stamp}")));
    let out = output
        .map(|p| with_shared(absolute(p)))
        .unwrap_or_else(|| cached.clone());
    if let Some(parent) = out.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let cached_ok = cached.is_file() && fs::metadata(&cached).map(|m| m.len() > 0).unwrap_or(false);
    if !cached_ok {
        let tmp = std::env::temp_dir().join(format!("rg-llvm-godot-{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let ll = tmp.join("program.ll");
        if let Err(err) = fs::write(&ll, &ir) {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err.to_string(),
            };
        }
        let mut cmd = Command::new(&clang);
        cmd.arg("-std=c11")
            .arg("-O0")
            .arg("-g")
            .arg("-shared")
            .arg("-Wno-override-module")
            .arg("-I")
            .arg(native.display().to_string())
            .arg("-o")
            .arg(cached.display().to_string())
            .arg(ll.display().to_string())
            .arg(native.join("runtime.c").display().to_string())
            .arg(host.display().to_string());
        add_ffi_link_inputs(&mut cmd, &native, checker_uses_ffi(checker));
        add_macos_ui_link(&mut cmd, &native);
        add_http_link(&mut cmd);
        if !cfg!(windows) {
            cmd.arg("-fPIC");
        }
        add_audio_link(&mut cmd);
        if cfg!(windows) {
            cmd.args([
                "-luser32",
                "-lgdi32",
                "-lole32",
                "-luuid",
                "-lshell32",
                "-lwindowscodecs",
            ]);
        } else {
            cmd.arg("-lm");
            add_unix_dl(&mut cmd);
        }
        cmd.current_dir(&cache);
        let link = cmd.output();
        let _ = fs::remove_dir_all(&tmp);
        let link = match link {
            Ok(link) => link,
            Err(err) => {
                let _ = fs::remove_file(&cached);
                return Native {
                    ok: false,
                    exit_code: 1,
                    stdout: String::new(),
                    message: err.to_string(),
                };
            }
        };
        if !link.status.success() {
            let log = String::from_utf8_lossy(&link.stdout);
            let err = String::from_utf8_lossy(&link.stderr);
            let message = if log.is_empty() && err.is_empty() {
                "clang failed".to_string()
            } else {
                format!("{log}{err}")
            };
            let _ = fs::remove_file(&cached);
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message,
            };
        }
        if !cached.is_file() {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: "clang produced no output".to_string(),
            };
        }
    }
    if cached != out {
        if let Err(err) = fs::copy(&cached, &out) {
            return Native {
                ok: false,
                exit_code: 1,
                stdout: String::new(),
                message: err.to_string(),
            };
        }
    }
    let manifest = manifest_beside(&out);
    let library = out.display().to_string();
    if let Err(err) = fs::write(&manifest, godot_manifest(&model, &library)) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: err.to_string(),
        };
    }
    Native {
        ok: true,
        exit_code: 0,
        stdout: format!("{library}\n{}\n", manifest.display()),
        message: String::new(),
    }
}

fn manifest_beside(library: &Path) -> PathBuf {
    let name = library
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("script");
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    };
    library.with_file_name(format!("{stem}.json"))
}

fn shared_lib_suffix() -> &'static str {
    if cfg!(windows) {
        ".dll"
    } else if cfg!(target_os = "macos") {
        ".dylib"
    } else {
        ".so"
    }
}

fn with_shared(path: PathBuf) -> PathBuf {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let suffix = shared_lib_suffix();
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(suffix) {
        return path;
    }
    let stem = [".dll", ".so", ".dylib"]
        .iter()
        .find_map(|ext| {
            lower
                .strip_suffix(ext)
                .map(|_| &name[..name.len() - ext.len()])
        })
        .unwrap_or(name);
    path.with_file_name(format!("{stem}{suffix}"))
}

fn add_unix_dl(cmd: &mut Command) {
    // Darwin's libSystem already exports dlopen; Linux needs libdl.
    if !cfg!(target_os = "macos") {
        cmd.arg("-ldl");
    }
}

fn add_audio_link(cmd: &mut Command) {
    if cfg!(windows) {
        cmd.args(["-lole32", "-luuid"]);
    } else if cfg!(target_os = "macos") {
        cmd.args(["-framework", "AudioToolbox"]);
    } else {
        cmd.arg("-lpthread");
    }
}

fn add_macos_ui_link(cmd: &mut Command, native: &Path) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let source = native.join("host_cocoa.m");
    let http = native.join("host_http_mac.m");
    cmd.arg("-fobjc-arc")
        .arg("-x")
        .arg("objective-c")
        .arg(source.display().to_string())
        .arg(http.display().to_string())
        .arg("-x")
        .arg("none")
        .args([
            "-framework",
            "AppKit",
            "-framework",
            "Foundation",
            "-framework",
            "CoreGraphics",
        ]);
}

fn add_http_link(cmd: &mut Command) {
    if cfg!(windows) {
        cmd.arg("-lwinhttp");
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TargetOs {
    Windows,
    Macos,
    Linux,
    Ios,
    Android,
}

struct Toolchain {
    clang: PathBuf,
    flags: Vec<String>,
    os: TargetOs,
}

fn host_os() -> TargetOs {
    if cfg!(windows) {
        TargetOs::Windows
    } else if cfg!(target_os = "macos") {
        TargetOs::Macos
    } else if cfg!(target_os = "ios") {
        TargetOs::Ios
    } else if cfg!(target_os = "android") {
        TargetOs::Android
    } else {
        TargetOs::Linux
    }
}

fn target_os_of(triple: &str) -> Option<TargetOs> {
    let t = triple.to_ascii_lowercase();
    if t.contains("windows") || t.contains("win32") {
        Some(TargetOs::Windows)
    } else if t.contains("apple-ios") || t.contains("apple-tvos") {
        Some(TargetOs::Ios)
    } else if t.contains("apple-darwin") || t.contains("apple-macos") {
        Some(TargetOs::Macos)
    } else if t.contains("android") {
        Some(TargetOs::Android)
    } else if t.contains("linux") {
        Some(TargetOs::Linux)
    } else {
        None
    }
}

fn target_runs_on_host(triple: &str) -> bool {
    match target_os_of(triple) {
        Some(os) => os == host_os() && host_arch_matches(triple),
        None => false,
    }
}

fn host_arch_matches(triple: &str) -> bool {
    let t = triple.to_ascii_lowercase();
    if cfg!(target_arch = "x86_64") {
        t.contains("x86_64")
    } else if cfg!(target_arch = "aarch64") {
        t.contains("aarch64") || t.contains("arm64")
    } else {
        false
    }
}

fn find_toolchain(triple: Option<&str>) -> Result<Toolchain, String> {
    let Some(triple) = triple else {
        let clang =
            find_clang().ok_or_else(|| "llvm --link needs clang on PATH (LLVM 15+)".to_string())?;
        return Ok(Toolchain {
            clang,
            flags: Vec::new(),
            os: host_os(),
        });
    };
    let os = target_os_of(triple).ok_or_else(|| {
        format!("unsupported llvm --target '{triple}'; use an iOS, Android, or host triple")
    })?;
    match os {
        TargetOs::Ios => ios_toolchain(triple),
        TargetOs::Android => android_toolchain(triple),
        _ if target_runs_on_host(triple) || os == host_os() => {
            let clang = find_clang()
                .ok_or_else(|| "llvm --link needs clang on PATH (LLVM 15+)".to_string())?;
            Ok(Toolchain {
                clang,
                flags: vec!["-target".into(), clang_triple(triple)],
                os,
            })
        }
        _ => Err(format!(
            "llvm --target {triple} needs a matching SDK/NDK clang; host cannot link this triple"
        )),
    }
}

fn clang_triple(triple: &str) -> String {
    let t = triple.to_ascii_lowercase();
    if t.contains("ios-sim") || t.ends_with("apple-ios-sim") {
        if t.starts_with("x86_64") {
            return "x86_64-apple-ios-simulator".into();
        }
        return "arm64-apple-ios-simulator".into();
    }
    if t.contains("apple-ios") {
        if t.starts_with("x86_64") {
            return "x86_64-apple-ios".into();
        }
        return "arm64-apple-ios".into();
    }
    triple.to_string()
}

fn ios_toolchain(triple: &str) -> Result<Toolchain, String> {
    if !cfg!(target_os = "macos") {
        return Err("llvm --target iOS needs Xcode on macOS (xcrun --sdk iphoneos)".to_string());
    }
    let sim = triple.to_ascii_lowercase().contains("sim")
        || triple.to_ascii_lowercase().starts_with("x86_64-apple-ios");
    let sdk = if sim { "iphonesimulator" } else { "iphoneos" };
    let sdk_path = xcrun_sdk_path(sdk)?;
    let clang = xcrun_clang(sdk)
        .or_else(find_clang)
        .ok_or_else(|| format!("llvm --target {triple} needs Xcode clang for SDK {sdk}"))?;
    let clang_triple = clang_triple(triple);
    let min = if sim {
        format!("-mios-simulator-version-min=13.0")
    } else {
        format!("-miphoneos-version-min=13.0")
    };
    Ok(Toolchain {
        clang,
        flags: vec![
            "-target".into(),
            clang_triple,
            "-isysroot".into(),
            sdk_path,
            min,
        ],
        os: TargetOs::Ios,
    })
}

fn xcrun_sdk_path(sdk: &str) -> Result<String, String> {
    let out = Command::new("xcrun")
        .args(["--sdk", sdk, "--show-sdk-path"])
        .output()
        .map_err(|err| format!("xcrun failed: {err}"))?;
    if !out.status.success() {
        return Err(format!(
            "xcrun --sdk {sdk} --show-sdk-path failed; install Xcode and the iOS SDK"
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn xcrun_clang(sdk: &str) -> Option<PathBuf> {
    let out = Command::new("xcrun")
        .args(["--sdk", sdk, "-f", "clang"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

fn android_toolchain(triple: &str) -> Result<Toolchain, String> {
    let ndk = find_android_ndk().ok_or_else(|| {
        "llvm --target Android needs the NDK; set ANDROID_NDK_HOME or ANDROID_NDK_ROOT".to_string()
    })?;
    let api = std::env::var("ROSEGOLD_ANDROID_API").unwrap_or_else(|_| "24".into());
    let clang_name = android_clang_name(triple, &api)?;
    let prebuilt = ndk_prebuilt(&ndk).ok_or_else(|| {
        format!(
            "Android NDK at {} has no llvm prebuilt toolchain",
            ndk.display()
        )
    })?;
    let clang = prebuilt.join("bin").join(&clang_name);
    let clang = if clang.is_file() {
        clang
    } else {
        let fallback = prebuilt
            .join("bin")
            .join(if cfg!(windows) { "clang.exe" } else { "clang" });
        if fallback.is_file() {
            fallback
        } else {
            return Err(format!(
                "NDK clang '{clang_name}' not found under {}",
                prebuilt.display()
            ));
        }
    };
    Ok(Toolchain {
        clang,
        flags: vec!["-target".into(), android_target_flag(triple, &api)],
        os: TargetOs::Android,
    })
}

fn android_clang_name(triple: &str, api: &str) -> Result<String, String> {
    let t = triple.to_ascii_lowercase();
    let stem = if t.starts_with("aarch64") {
        "aarch64-linux-android"
    } else if t.starts_with("x86_64") {
        "x86_64-linux-android"
    } else if t.starts_with("armv7") || t.starts_with("arm-") || t.contains("androideabi") {
        "armv7a-linux-androideabi"
    } else if t.starts_with("i686") {
        "i686-linux-android"
    } else {
        return Err(format!("unsupported Android triple '{triple}'"));
    };
    let exe = if cfg!(windows) { ".cmd" } else { "" };
    Ok(format!("{stem}{api}-clang{exe}"))
}

fn android_target_flag(triple: &str, api: &str) -> String {
    let t = triple.to_ascii_lowercase();
    if t.starts_with("aarch64") {
        format!("aarch64-linux-android{api}")
    } else if t.starts_with("x86_64") {
        format!("x86_64-linux-android{api}")
    } else if t.starts_with("i686") {
        format!("i686-linux-android{api}")
    } else {
        format!("armv7a-linux-androideabi{api}")
    }
}

fn find_android_ndk() -> Option<PathBuf> {
    for key in ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT", "NDK_HOME"] {
        if let Ok(val) = std::env::var(key) {
            let path = PathBuf::from(val);
            if path.is_dir() {
                return Some(path);
            }
        }
    }
    if let Ok(sdk) = std::env::var("ANDROID_HOME").or_else(|_| std::env::var("ANDROID_SDK_ROOT")) {
        let ndk_root = PathBuf::from(sdk).join("ndk");
        if let Ok(rd) = fs::read_dir(&ndk_root) {
            let mut vers: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            vers.sort();
            if let Some(last) = vers.pop() {
                return Some(last);
            }
        }
        let bundle =
            PathBuf::from(std::env::var("ANDROID_HOME").unwrap_or_default()).join("ndk-bundle");
        if bundle.is_dir() {
            return Some(bundle);
        }
    }
    None
}

fn ndk_prebuilt(ndk: &Path) -> Option<PathBuf> {
    let root = ndk.join("toolchains").join("llvm").join("prebuilt");
    let Ok(rd) = fs::read_dir(&root) else {
        return None;
    };
    rd.flatten().map(|e| e.path()).find(|p| p.is_dir())
}

fn add_target_ui_link(cmd: &mut Command, native: &Path, os: TargetOs) {
    match os {
        TargetOs::Macos => add_macos_ui_link(cmd, native),
        TargetOs::Ios => {
            let http = native.join("host_http_mac.m");
            cmd.arg("-fobjc-arc")
                .arg("-x")
                .arg("objective-c")
                .arg(http.display().to_string())
                .arg("-x")
                .arg("none")
                .args(["-framework", "Foundation"]);
        }
        _ => {}
    }
}

fn add_http_link_for(cmd: &mut Command, os: TargetOs) {
    if os == TargetOs::Windows {
        cmd.arg("-lwinhttp");
    }
}

fn add_audio_link_for(cmd: &mut Command, os: TargetOs) {
    match os {
        TargetOs::Windows => {
            cmd.args(["-lole32", "-luuid"]);
        }
        TargetOs::Macos => {
            cmd.args(["-framework", "AudioToolbox"]);
        }
        TargetOs::Linux => {
            cmd.arg("-lpthread");
        }
        TargetOs::Ios | TargetOs::Android => {}
    }
}

fn checker_uses_ffi(checker: &Checker) -> bool {
    let is_extern = |func: &FnRc| func.is_extern();
    if checker.fns.borrow().values().any(is_extern) {
        return true;
    }
    if checker
        .type_methods
        .borrow()
        .values()
        .any(|methods| methods.values().any(is_extern))
    {
        return true;
    }
    if checker
        .static_methods
        .borrow()
        .values()
        .any(|methods| methods.values().any(is_extern))
    {
        return true;
    }
    checker.loaded.borrow().values().any(|module| {
        let module = module.borrow();
        module.fns.values().any(is_extern)
            || module.exports.values().any(is_extern)
            || module.from_fns.values().any(is_extern)
            || module
                .ufcs_fns
                .values()
                .any(|group| group.iter().any(is_extern))
    })
}

fn godot_stamp(ir: &str, native: &Path, clang: &Path, ffi: bool) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    let mut mix = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    mix(b"g");
    mix(if ffi { b"ffi" } else { b"nofi" });
    mix(ir.as_bytes());
    for name in [
        "runtime.c",
        "host_ui.c",
        "host_desktop.c",
        "host_desktop.h",
        "host_audio.c",
        "host_audio.h",
        "host_cocoa.m",
        "host_cocoa.h",
        "host_img.c",
        "stb_image.h",
        "host_godot.c",
        "host_rest.c",
        "host_derive.c",
        "host_http.c",
        "host_http.h",
        "host_http_mac.m",
        "host_extra.c",
        "host_os.c",
        "vendor/miniz/miniz.c",
        "vendor/miniz/miniz.h",
        "vendor/tomlc99/toml.c",
        "vendor/tomlc99/toml.h",
        "rg_value.h",
        "runtime.h",
        "ffi.c",
        "ffi_call.c",
        "ffi_cb.c",
        "ffi_call.h",
        "ffi_sret.c",
    ] {
        let path = native.join(name);
        mix(path.display().to_string().as_bytes());
        if let Ok(meta) = fs::metadata(&path) {
            mix(&meta.len().to_le_bytes());
            if let Ok(modified) = meta.modified() {
                if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                    mix(&dur.as_millis().to_le_bytes());
                }
            }
        }
    }
    mix(clang.display().to_string().as_bytes());
    format!("{hash:016x}")
}

fn add_ffi_link_inputs(cmd: &mut Command, native: &Path, ffi: bool) {
    if !ffi {
        cmd.arg("-DRG_NO_FFI");
        return;
    }
    cmd.arg("-I").arg(native.join("lua").display().to_string());
    for name in ["ffi_call.c", "ffi_cb.c", "ffi_sret.c"] {
        let path = native.join(name);
        if path.is_file() {
            cmd.arg(path.display().to_string());
        }
    }
    let lua = native.join("lua");
    let Ok(read) = fs::read_dir(&lua) else {
        return;
    };
    let mut files: Vec<_> = read
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("c"))
        .collect();
    files.sort();
    for path in files {
        cmd.arg(path.display().to_string());
    }
}

/// Write a small Godot 4 project for `library` and start Godot on it.
/// The project matches `godot/_dbg`: `project.godot`, a main scene whose node
/// is the script class, and the RoseGold language extension when that host
/// library is on disk.
pub fn open_godot(checker: &Checker, script: &Path, library: &Path, extra: &[String]) -> Native {
    let Some(model) = godot_model(checker) else {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: "no class extends Node, Node2D, Node3D, or Control".to_string(),
        };
    };
    let project = project_dir_for(library);
    if let Err(err) = write_godot_project(&project, script, &model, checker) {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: String::new(),
            message: err,
        };
    }
    let Some(exe) = find_godot() else {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: format!("{}\n", project.display()),
            message: "Godot is not installed or not on PATH".to_string(),
        };
    };
    let mut cmd = Command::new(&exe);
    cmd.arg("--path")
        .arg(&project)
        .args(extra)
        .current_dir(&project);
    let mut text = format!("{} --path {}\n", exe.display(), project.display());
    match cmd.output() {
        Ok(out) => {
            text.push_str(&String::from_utf8_lossy(&out.stdout));
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.is_empty() {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            let code = out.status.code().unwrap_or(1);
            Native {
                ok: out.status.success(),
                exit_code: code,
                stdout: text,
                message: String::new(),
            }
        }
        Err(err) => Native {
            ok: false,
            exit_code: 1,
            stdout: text,
            message: err.to_string(),
        },
    }
}

fn project_dir_for(library: &Path) -> PathBuf {
    let name = library
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("script");
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    };
    let parent = library.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}-project"))
}

fn write_godot_project(
    project: &Path,
    script: &Path,
    model: &GodotModel,
    checker: &Checker,
) -> Result<(), String> {
    fs::create_dir_all(project).map_err(|err| err.to_string())?;
    let script_name = script
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("script.rg");
    fs::copy(script, project.join(script_name)).map_err(|err| err.to_string())?;
    let node = {
        let engine = checker.native_base(&model.class_name);
        if engine.is_empty() {
            model.base.clone()
        } else {
            engine
        }
    };
    let project_godot = format!(
        "config_version=5\n\n[application]\n\nconfig/name=\"{}\"\nrun/main_scene=\"res://main.tscn\"\nconfig/features=PackedStringArray(\"4.4\")\n",
        model.class_name
    );
    fs::write(project.join("project.godot"), project_godot).map_err(|err| err.to_string())?;
    let scene = format!(
        "[gd_scene load_steps=2 format=3]\n\n[ext_resource type=\"Script\" path=\"res://{script_name}\" id=\"1_script\"]\n\n[node name=\"{}\" type=\"{node}\"]\nscript = ExtResource(\"1_script\")\n",
        model.class_name
    );
    fs::write(project.join("main.tscn"), scene).map_err(|err| err.to_string())?;
    if let Some(host) = rose_host_library(script)? {
        let bin = project.join("bin");
        fs::create_dir_all(&bin).map_err(|err| err.to_string())?;
        let host_name = host
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(host_library_name());
        fs::copy(&host, bin.join(host_name)).map_err(|err| err.to_string())?;
        fs::write(project.join("rosegold.gdextension"), GODOT_EXTENSION)
            .map_err(|err| err.to_string())?;
        let dot = project.join(".godot");
        fs::create_dir_all(&dot).map_err(|err| err.to_string())?;
        fs::write(
            dot.join("extension_list.cfg"),
            "res://rosegold.gdextension\n",
        )
        .map_err(|err| err.to_string())?;
    }
    Ok(())
}

const GODOT_EXTENSION: &str = "\
[configuration]

entry_symbol = \"rosegold_library_init\"
compatibility_minimum = \"4.4\"

[libraries]

windows.debug.x86_64 = \"res://bin/rosegold_godot.dll\"
windows.release.x86_64 = \"res://bin/rosegold_godot.dll\"
linux.debug.x86_64 = \"res://bin/rosegold_godot.so\"
linux.release.x86_64 = \"res://bin/rosegold_godot.so\"
macos.debug = \"res://bin/rosegold_godot.dylib\"
macos.release = \"res://bin/rosegold_godot.dylib\"
";

fn host_library_name() -> &'static str {
    if cfg!(windows) {
        "rosegold_godot.dll"
    } else if cfg!(target_os = "macos") {
        "rosegold_godot.dylib"
    } else {
        "rosegold_godot.so"
    }
}

/// Directory that contains this compiler's `native/` and `godot/` sources.
fn compiler_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rose_host_library(_script: &Path) -> Result<Option<PathBuf>, String> {
    let name = host_library_name();
    // Only this compiler's host. A script that lives under another checkout
    // must not pick up a foreign host library: that library calls a different
    // compiler and the scene then starts with no script.
    let root = compiler_root();
    for rel in ["godot/demo/bin", "godot/_dbg/bin"] {
        let cand = root.join(rel).join(name);
        if cand.is_file() {
            return Ok(Some(cand));
        }
    }
    let src = compiler_root()
        .join("godot")
        .join("src")
        .join("rosegold_language.c");
    if !src.is_file() {
        return Ok(None);
    }
    build_rose_host().map(Some)
}

fn rose_compiler_exe() -> Option<PathBuf> {
    if let Ok(env) = std::env::var("ROSEGOLD_RG") {
        let path = PathBuf::from(env);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "rg.exe" || name == "rg" {
            return Some(exe);
        }
        let mut dirs = Vec::new();
        if let Some(parent) = exe.parent() {
            if let Some(grand) = parent.parent() {
                dirs.push(grand.to_path_buf());
            }
            dirs.push(parent.to_path_buf());
        }
        for dir in dirs {
            for file in ["rg.exe", "rg"] {
                let cand = dir.join(file);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    let root = compiler_root();
    for rel in [
        "target/debug/rg.exe",
        "target/release/rg.exe",
        "target/debug/rg",
        "target/release/rg",
    ] {
        let cand = root.join(rel);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn c_path_literal(path: &Path) -> String {
    let mut out = String::new();
    for ch in path.display().to_string().chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(ch),
        }
    }
    out
}

fn build_rose_host() -> Result<PathBuf, String> {
    let root = compiler_root();
    let src = root.join("godot").join("src").join("rosegold_language.c");
    let include = root.join("godot").join("include");
    if !src.is_file() {
        return Err("godot/src/rosegold_language.c not found".to_string());
    }
    let Some(clang) = find_clang() else {
        return Err("building the Godot host needs clang on PATH (LLVM 15+)".to_string());
    };
    let compiler = rose_compiler_exe();
    let cache = run_cache()?;
    let stamp = host_stamp(&src, &clang, compiler.as_deref());
    let dir = cache.join(format!("godot-host-{stamp}"));
    let out = dir.join(host_library_name());
    if out.is_file() && fs::metadata(&out).map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(out);
    }
    fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let header = if let Some(compiler) = &compiler {
        format!(
            "#define ROSEGOLD_RG_PATH \"{}\"\n",
            c_path_literal(compiler)
        )
    } else {
        "/* RoseGold compiler was not found beside this build */\n".to_string()
    };
    fs::write(dir.join("rosegold_rg_path.h"), header).map_err(|err| err.to_string())?;
    let mut cmd = Command::new(&clang);
    cmd.arg("-std=c11")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Werror")
        .arg("-O0")
        .arg("-g")
        .arg("-shared")
        .arg("-I")
        .arg(&dir)
        .arg("-I")
        .arg(&include)
        .arg("-o")
        .arg(&out)
        .arg(&src);
    if !cfg!(windows) {
        cmd.arg("-fPIC");
        add_unix_dl(&mut cmd);
    }
    let link = cmd.output().map_err(|err| err.to_string())?;
    if !link.status.success() {
        let _ = fs::remove_file(&out);
        let log = String::from_utf8_lossy(&link.stdout);
        let err = String::from_utf8_lossy(&link.stderr);
        let message = if log.is_empty() && err.is_empty() {
            "clang failed to build the Godot host".to_string()
        } else {
            format!("{log}{err}")
        };
        return Err(message);
    }
    if !out.is_file() {
        return Err("clang produced no Godot host library".to_string());
    }
    Ok(out)
}

/// Build the C11 GDExtension host (`godot/src/rosegold_language.c`) as a shared library.
pub fn build_godot_host() -> Result<PathBuf, String> {
    build_rose_host()
}

/// Copy the built host library into `bin_dir` using the platform GDExtension name.
pub fn install_godot_host(bin_dir: &Path) -> Result<PathBuf, String> {
    let host = build_rose_host()?;
    fs::create_dir_all(bin_dir).map_err(|err| err.to_string())?;
    let dest = bin_dir.join(host_library_name());
    fs::copy(&host, &dest).map_err(|err| err.to_string())?;
    Ok(dest)
}

/// Directory that contains `project.godot` for `script`, walking up to 8 parents.
pub fn godot_project_dir(script: &Path) -> Option<PathBuf> {
    let mut dir = if script.is_dir() {
        script.to_path_buf()
    } else {
        script.parent()?.to_path_buf()
    };
    for _ in 0..8 {
        if dir.join("project.godot").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    None
}

/// Start Godot on an existing project directory.
pub fn launch_godot_project(project: &Path, extra: &[String]) -> Native {
    let Some(exe) = find_godot() else {
        return Native {
            ok: false,
            exit_code: 1,
            stdout: format!("{}\n", project.display()),
            message: "Godot is not installed or not on PATH".to_string(),
        };
    };
    let mut cmd = Command::new(&exe);
    cmd.arg("--path")
        .arg(project)
        .args(extra)
        .current_dir(project);
    let mut text = format!("{} --path {}\n", exe.display(), project.display());
    match cmd.output() {
        Ok(out) => {
            text.push_str(&String::from_utf8_lossy(&out.stdout));
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.is_empty() {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            let code = out.status.code().unwrap_or(1);
            Native {
                ok: out.status.success(),
                exit_code: code,
                stdout: text,
                message: String::new(),
            }
        }
        Err(err) => Native {
            ok: false,
            exit_code: 1,
            stdout: text,
            message: err.to_string(),
        },
    }
}

fn host_stamp(src: &Path, clang: &Path, compiler: Option<&Path>) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mix = |hash: &mut u64, bytes: &[u8]| {
        for byte in bytes {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    mix(&mut hash, b"c11-werror");
    mix(&mut hash, src.to_string_lossy().as_bytes());
    if let Ok(meta) = fs::metadata(src) {
        mix(&mut hash, &meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified() {
            if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                mix(&mut hash, &dur.as_millis().to_le_bytes());
            }
        }
    }
    if let Some(dir) = src.parent() {
        let header = dir.join("rosegold_debug.h");
        mix(&mut hash, header.to_string_lossy().as_bytes());
        if let Ok(meta) = fs::metadata(&header) {
            mix(&mut hash, &meta.len().to_le_bytes());
            if let Ok(modified) = meta.modified() {
                if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                    mix(&mut hash, &dur.as_millis().to_le_bytes());
                }
            }
        }
    }
    mix(&mut hash, clang.to_string_lossy().as_bytes());
    if let Some(compiler) = compiler {
        mix(&mut hash, compiler.to_string_lossy().as_bytes());
    }
    format!("{hash:016x}")
}

fn find_godot() -> Option<PathBuf> {
    if let Ok(env) = std::env::var("GODOT") {
        let path = PathBuf::from(env);
        if path.is_file() {
            return Some(path);
        }
    }
    let path = std::env::var("PATH").ok()?;
    for dir in std::env::split_paths(&path) {
        for name in ["godot.exe", "godot", "Godot.exe"] {
            let cand = dir.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
        let mut named = Vec::new();
        if let Ok(read) = dir.read_dir() {
            for entry in read.flatten() {
                let path = entry.path();
                let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                let lower = file_name.to_ascii_lowercase();
                if lower.starts_with("godot") && lower.ends_with(".exe") && path.is_file() {
                    named.push(path);
                }
            }
        }
        named.sort();
        if let Some(path) = named.pop() {
            return Some(path);
        }
    }
    None
}

pub struct NativeFile {
    pub lowered: bool,
    pub outcome: super::Outcome,
}

/// Run a linked native file. `lowered` is false when the file should fall back to the interpreter.
pub fn exec_native_file(
    path: &Path,
    argv: &[String],
    work_dir: &Path,
    test: bool,
) -> Result<NativeFile, String> {
    if !path.is_file() {
        return Ok(NativeFile {
            lowered: true,
            outcome: super::Outcome {
                ok: false,
                out: String::new(),
                message: "RoseGold file not found".to_string(),
                exit_code: 1,
            },
        });
    }
    let file = absolute(path);
    let cwd = if work_dir.as_os_str().is_empty() {
        file.parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        absolute(work_dir)
    };
    let source = fs::read_to_string(&file).map_err(|err| err.to_string())?;
    let file_name = file.display().to_string();
    if let Err(err) = rosegold_syntax::markdown::require_program(&file_name, &source) {
        return Err(err);
    }
    let (program, diags) = rosegold_syntax::parse_source(&source, &file_name);
    if let Some(diag) = first_problem(&diags) {
        return Ok(native_diag(&diag.to_human()));
    }
    if test && !program.fns.iter().any(|func| func.is_test) {
        return Ok(NativeFile {
            lowered: true,
            outcome: super::Outcome {
                ok: true,
                out: String::new(),
                message: "no @test functions".to_string(),
                exit_code: 0,
            },
        });
    }
    let (checker, diags) = rosegold_check::check_owned(program, &source, &file_name, false);
    if let Some(diag) = first_problem(&diags) {
        return Ok(native_diag(&diag.to_human()));
    }
    let native = link_and_run(&checker, test, None, true, argv, &cwd, true);
    let message = if native.ok {
        String::new()
    } else if native.stdout.is_empty() {
        native.message
    } else {
        native.stdout.clone()
    };
    Ok(NativeFile {
        lowered: !message.contains("not lowered"),
        outcome: super::Outcome {
            ok: native.ok,
            out: native.stdout,
            message,
            exit_code: native.exit_code,
        },
    })
}

fn first_problem(diags: &[rosegold_syntax::Diagnostic]) -> Option<&rosegold_syntax::Diagnostic> {
    diags.iter().find(|diag| {
        let severity = diag.severity.to_ascii_lowercase();
        !matches!(
            severity.as_str(),
            "warning" | "warn" | "info" | "information" | "hint"
        )
    })
}

fn native_diag(message: &str) -> NativeFile {
    NativeFile {
        lowered: !message.contains("not lowered"),
        outcome: super::Outcome {
            ok: false,
            out: String::new(),
            message: message.to_string(),
            exit_code: 1,
        },
    }
}

fn absolute(path: &Path) -> PathBuf {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    normalize_path(&path)
}

fn link_stamp(
    ir: &str,
    test: bool,
    native: &Path,
    clang: &Path,
    ffi: bool,
    target: &str,
) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    let mut mix = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    mix(if test { b"t" } else { b"r" });
    mix(if ffi { b"ffi" } else { b"nofi" });
    mix(ir.as_bytes());
    for name in [
        "runtime.c",
        "host_ui.c",
        "host_desktop.c",
        "host_desktop.h",
        "host_audio.c",
        "host_audio.h",
        "host_cocoa.m",
        "host_cocoa.h",
        "host_img.c",
        "stb_image.h",
        "host_rest.c",
        "host_derive.c",
        "host_http.c",
        "host_http.h",
        "host_http_mac.m",
        "host_extra.c",
        "host_os.c",
        "vendor/miniz/miniz.c",
        "vendor/miniz/miniz.h",
        "vendor/tomlc99/toml.c",
        "vendor/tomlc99/toml.h",
        "rg_value.h",
        "runtime.h",
        "ffi.c",
        "ffi_call.c",
        "ffi_cb.c",
        "ffi_call.h",
        "ffi_sret.c",
    ] {
        let path = native.join(name);
        mix(path.display().to_string().as_bytes());
        if let Ok(meta) = fs::metadata(&path) {
            mix(&meta.len().to_le_bytes());
            if let Ok(modified) = meta.modified() {
                if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                    mix(&dur.as_millis().to_le_bytes());
                }
            }
        }
    }
    mix(clang.display().to_string().as_bytes());
    mix(target.as_bytes());
    format!("{hash:016x}")
}

fn with_exe(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !name.to_ascii_lowercase().ends_with(".exe") {
            return path.with_file_name(format!("{name}.exe"));
        }
    }
    path
}

fn find_clang() -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Ok(env) = std::env::var("CLANG") {
        let p = PathBuf::from(env);
        if p.is_file() {
            cands.push(p);
        }
    }
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in ["clang.exe", "clang"] {
                let cand = dir.join(name);
                if cand.is_file() {
                    cands.push(cand);
                }
            }
        }
    }
    if cfg!(windows) {
        let extra = PathBuf::from(r"C:\Program Files\LLVM\bin\clang.exe");
        if extra.is_file() {
            cands.push(extra);
        }
    }
    cands.into_iter().find(|c| clang_usable(c))
}

fn clang_usable(path: &Path) -> bool {
    if !cfg!(windows) {
        return true;
    }
    let Ok(buf) = fs::read(path) else {
        return false;
    };
    if buf.len() < 0x40 || buf[0] != b'M' || buf[1] != b'Z' {
        return true;
    }
    let pe = u32::from_le_bytes([buf[0x3C], buf[0x3D], buf[0x3E], buf[0x3F]]) as usize;
    if pe + 6 >= buf.len() {
        return true;
    }
    let machine = u16::from_le_bytes([buf[pe + 4], buf[pe + 5]]);
    let os = if cfg!(target_arch = "x86_64") {
        0x8664
    } else if cfg!(target_arch = "aarch64") {
        0xAA64
    } else if cfg!(target_arch = "x86") {
        0x14C
    } else {
        0
    };
    os == 0 || machine == os
}

fn walk_for_native(start: &Path) -> Option<PathBuf> {
    let mut p = start.to_path_buf();
    loop {
        let local = p.join("native");
        if is_native_dir(&local) {
            return Some(local);
        }
        if !p.pop() {
            break;
        }
    }
    None
}

fn resolve_native_dir(cwd: &Path) -> PathBuf {
    if let Some(dir) = walk_for_native(cwd) {
        return dir;
    }
    if let Some(raw) = std::env::var_os("ROSEGOLD_HOME") {
        if !raw.is_empty() {
            let cand = PathBuf::from(raw).join("native");
            if is_native_dir(&cand) {
                return cand;
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if let Some(dir) = walk_for_native(parent) {
                return dir;
            }
        }
    }
    compiler_root().join("native")
}

fn is_native_dir(dir: &Path) -> bool {
    dir.join("runtime.c").is_file()
        && dir.join("host_ui.c").is_file()
        && dir.join("host_desktop.c").is_file()
        && dir.join("host_desktop.h").is_file()
        && dir.join("host_cocoa.m").is_file()
        && dir.join("host_cocoa.h").is_file()
        && dir.join("host_img.c").is_file()
        && dir.join("host_http.c").is_file()
        && dir.join("host_http.h").is_file()
        && dir.join("rg_value.h").is_file()
}

fn cache_root() -> PathBuf {
    if cfg!(windows) {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            if !local.is_empty() {
                return PathBuf::from(local);
            }
        }
        if let Ok(temp) = std::env::var("TEMP") {
            if !temp.is_empty() {
                return PathBuf::from(temp);
            }
        }
        return PathBuf::from(".").join(".rosegold");
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home).join(".cache");
        }
    }
    if let Ok(tmp) = std::env::var("TMPDIR") {
        if !tmp.is_empty() {
            return PathBuf::from(tmp);
        }
    }
    PathBuf::from("/tmp")
}

fn run_cache() -> Result<PathBuf, String> {
    let dir = cache_root().join("RoseGold").join("run");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(absolute(&dir))
}

#[cfg(test)]
mod godot_emit_test {
    use super::{emit_godot, mangle_method};

    #[test]
    fn tiny_script_emits_godot_constructor() {
        let path = "examples/tiny_godot.rg";
        let source = "\
class Player extends Node2D {
    var speed: Float = 200.0;
    signal died();

    fn _ready() {}
}
";
        let (program, diags) = rosegold_syntax::parse_source(source, path);
        assert!(diags.is_empty(), "{diags:?}");
        let (checker, diags) = rosegold_check::check_owned(program, source, path, true);
        assert!(diags.iter().all(|d| d.severity != "error"), "{diags:?}");
        let ir = emit_godot(&checker);
        let at = ir.find("define void @rg_godot_new").unwrap();
        let end = ir[at..].find("\n}\n").unwrap();
        let body = &ir[at..at + end + 3];
        assert!(body.contains("alloca [42 x %RGValue]"));
        assert!(body.contains("ptr @fields_Vec2"));
        assert!(body.contains("ptr @fields_Transform2D"));
        assert!(body.contains("double 200.0"));
        assert!(body.contains("i32 42, ptr @fields_Player, i32 0"));
        assert!(body.contains("call void @rg_godot_bind(ptr %dest, i64 %object_id)"));
    }

    #[test]
    fn script_new_sets_script_and_is_matches_paths() {
        let dir = std::env::temp_dir().join(format!("rg-godot-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("project.godot"), "config_version=5\n").unwrap();
        std::fs::write(dir.join("child.rg"), "class Child extends Probe {\n}\n").unwrap();
        let probe = dir.join("probe.rg");
        let source = "\
class Probe extends Node {
    fn _ready() {
        var other = new Probe;
        var child = new Child;
        add_child(other as Node);
        add_child(child as Node);
        var label = new Label;
        label.text = \"hi\";
        if other is Probe {
            print(label.text);
        }
    }
}
";
        std::fs::write(&probe, source).unwrap();
        let path = probe.display().to_string();
        let (program, diags) = rosegold_syntax::parse_source(source, &path);
        assert!(diags.is_empty(), "{diags:?}");
        let (checker, diags) = rosegold_check::check_owned(program, source, &path, true);
        assert!(diags.iter().all(|d| d.severity != "error"), "{diags:?}");
        let ir = emit_godot(&checker);
        assert!(ir.contains("instantiate"), "{ir}");
        assert!(ir.contains("set_script"), "{ir}");
        assert!(ir.contains("ResourceLoader"), "{ir}");
        assert!(ir.contains("res://probe.rg"), "{ir}");
        assert!(ir.contains("res://child.rg"), "{ir}");
        assert!(ir.contains("get_script"), "{ir}");
        assert!(ir.contains("get_path"), "{ir}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn signal_await_binds_argument_and_connects_once() {
        let dir = std::env::temp_dir().join(format!("rg-godot-await-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("project.godot"), "config_version=5\n").unwrap();
        let probe = dir.join("probe.rg");
        let source = "\
class Probe extends Area2D {
    fn _ready() {
        var area = new Area2D;
        await area.body_entered;
        print(body.get_class());
    }
}
";
        std::fs::write(&probe, source).unwrap();
        let path = probe.display().to_string();
        let (program, diags) = rosegold_syntax::parse_source(source, &path);
        assert!(diags.is_empty(), "{diags:?}");
        let (checker, diags) = rosegold_check::check_owned(program, source, &path, true);
        assert!(diags.iter().all(|d| d.severity != "error"), "{diags:?}");
        let ir = emit_godot(&checker);
        assert!(
            ir.contains("connect_once"),
            "signal await was not lowered to connect_once"
        );
        assert!(ir.contains(&format!(
            "define void @{}(",
            mangle_method("Probe", "_ready")
        )));
        let compiled = super::super::compile::attach(&checker);
        let mut found = None;
        for code in compiled.values().flatten() {
            for inst in &code.insts {
                if inst.op != crate::bytecode::Op::Closure {
                    continue;
                }
                let Some(proto) = inst.proto.as_ref() else {
                    continue;
                };
                if proto.params.iter().any(|name| name == "body") {
                    found = Some((
                        proto.params.clone(),
                        proto.param_types.clone(),
                        inst.code.as_ref().map(|c| c.arity),
                    ));
                }
            }
        }
        let (params, types, arity) = found.expect("await closure");
        assert_eq!(params, vec!["body".to_string()]);
        assert_eq!(types, vec!["Node2D".to_string()]);
        assert_eq!(arity, Some(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn singleton_call_fills_default_argument() {
        let dir = std::env::temp_dir().join(format!("rg-godot-singleton-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("project.godot"), "config_version=5\n").unwrap();
        let probe = dir.join("probe.rg");
        let source = "\
class Player extends Node2D {
    fn _ready() {
        var down = Input.is_action_pressed(\"ui_right\");
        print(down);
    }
}
";
        std::fs::write(&probe, source).unwrap();
        let path = probe.display().to_string();
        let (program, diags) = rosegold_syntax::parse_source(source, &path);
        assert!(diags.is_empty(), "{diags:?}");
        let (checker, diags) = rosegold_check::check_owned(program, source, &path, true);
        assert!(diags.iter().all(|d| d.severity != "error"), "{diags:?}");
        let ir = emit_godot(&checker);
        let at = ir
            .find(&format!(
                "define void @{}(",
                mangle_method("Player", "_ready")
            ))
            .unwrap();
        let end = ir[at..].find("\n}\n").unwrap();
        let body = &ir[at..at + end];
        let call = body
            .find("call void @rg_call_method(")
            .expect("method call");
        assert!(
            body[..call].contains("call void @rg_set_bool("),
            "missing default bool before {body}"
        );
        let line_end = body[call..].find('\n').unwrap();
        let line = &body[call..call + line_end];
        assert!(line.contains(", i32 3,"), "{line}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
