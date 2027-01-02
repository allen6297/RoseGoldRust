use std::fs;
use std::path::{Path, PathBuf};

use crate::*;

#[derive(Clone, Debug)]
pub struct Options {
    pub blank_between_items: bool,
    pub keep_comments: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            blank_between_items: true,
            keep_comments: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FormatResult {
    pub ok: bool,
    pub out: String,
    pub message: String,
    pub exit_code: i32,
}

pub fn format_source(source: &str, path: &str, opts: &Options) -> FormatResult {
    let (program, diags) = crate::parse_source_raw(source, path);
    if let Some(d) = diags.first() {
        return FormatResult {
            ok: false,
            out: String::new(),
            message: d.message.clone(),
            exit_code: 1,
        };
    }
    let mut printer = Printer {
        opts: opts.clone(),
        out: String::new(),
        indent: 0,
    };
    printer.program(&program);
    let mut s = printer.out;
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }
    FormatResult {
        ok: true,
        out: s,
        message: String::new(),
        exit_code: 0,
    }
}

pub fn list_rg_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if dir.is_dir() {
        walk_rg(dir, dir, &mut files);
    }
    files.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    files
}

/// `.rg` files and Markdown files that contain a RoseGold fence.
pub fn list_program_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = list_rg_files(dir);
    if dir.is_dir() {
        walk_md(dir, dir, &mut files);
    }
    files.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    files.dedup();
    files
}

fn walk_md(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for ent in entries {
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if skipped_part(root, &path, &name) {
            continue;
        }
        if path.is_dir() {
            walk_md(root, &path, out);
        } else if path.is_file() && name.to_ascii_lowercase().ends_with(".md") {
            if let Ok(text) = fs::read_to_string(&path) {
                if !crate::markdown::blocks(&text).is_empty() {
                    out.push(path);
                }
            }
        }
    }
}

fn walk_rg(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for ent in entries {
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if skipped_part(root, &path, &name) {
            continue;
        }
        if path.is_dir() {
            walk_rg(root, &path, out);
        } else if path.is_file() && name.to_ascii_lowercase().ends_with(".rg") {
            out.push(path);
        }
    }
}

fn skipped_part(root: &Path, file: &Path, name: &str) -> bool {
    if name.starts_with('.') || name == "build" {
        let Ok(rel) = file.strip_prefix(root) else {
            return name.starts_with('.') || name == "build";
        };
        if rel.components().count() == 0 {
            return false;
        }
        return true;
    }
    false
}

struct Printer {
    opts: Options,
    out: String,
    indent: i32,
}

const OR: i32 = 1;
const AND: i32 = 2;
const EQ: i32 = 3;
const CMP: i32 = 4;
const BITOR: i32 = 5;
const XOR: i32 = 6;
const BITAND: i32 = 7;
const SHIFT: i32 = 8;
const ADD: i32 = 9;
const MUL: i32 = 10;
const UNARY: i32 = 11;
const POSTFIX: i32 = 13;
const ATOM: i32 = 20;

impl Printer {
    fn line(&mut self) {
        self.out.push('\n');
    }

    fn pad(&mut self) {
        for _ in 0..self.indent.max(0) {
            self.out.push_str("    ");
        }
    }

    fn write(&mut self, s: &str) {
        self.out.push_str(s);
    }

    fn writeln(&mut self, s: &str) {
        self.pad();
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn program(&mut self, p: &Program) {
        self.emit_items(
            &p.items,
            &p.imports,
            p.file_mod.as_ref(),
            &p.fns,
            &p.structs,
            &p.classes,
            &p.traits,
            &p.enums,
            &p.impls,
            &p.signals,
            &p.mods,
            &p.singletons,
            &p.class_names,
            &p.consts,
            &p.macros,
            &p.trailing_comments,
            false,
        );
    }

    fn emit_items(
        &mut self,
        order: &[OrderedItem],
        imports: &[ImportDecl],
        file_mod: Option<&crate::ast::FileModDecl>,
        fns: &[FnDecl],
        structs: &[StructDecl],
        classes: &[ClassDecl],
        traits: &[TraitDecl],
        enums: &[EnumDecl],
        impls: &[ImplDecl],
        signals: &[SignalDecl],
        mods: &[ModDecl],
        singletons: &[String],
        class_names: &[ClassName],
        consts: &[ConstDecl],
        macros: &[MacroDecl],
        trailing: &[String],
        in_mod: bool,
    ) {
        let mut prev = ItemKind::Import;
        let mut first = true;
        for it in order {
            let blank = self.opts.blank_between_items
                && !first
                && !(prev == ItemKind::Import && it.kind == ItemKind::Import);
            if blank {
                self.line();
            }
            first = false;
            prev = it.kind;
            self.emit_comments(&it.leading_comments);
            match it.kind {
                ItemKind::Import => {
                    if let Some(im) = imports.get(it.index) {
                        self.import_decl(im);
                    }
                }
                ItemKind::FileMod => {
                    if let Some(decl) = file_mod {
                        self.file_mod_decl(decl);
                    }
                }
                ItemKind::Fn => {
                    if let Some(f) = fns.get(it.index) {
                        self.fn_item(f, in_mod);
                    }
                }
                ItemKind::Struct => {
                    if let Some(s) = structs.get(it.index) {
                        self.struct_decl(s, in_mod);
                    }
                }
                ItemKind::Class => {
                    if let Some(c) = classes.get(it.index) {
                        self.class_decl(c, in_mod);
                    }
                }
                ItemKind::Trait => {
                    if let Some(t) = traits.get(it.index) {
                        self.trait_decl(t, in_mod);
                    }
                }
                ItemKind::Enum => {
                    if let Some(e) = enums.get(it.index) {
                        self.enum_decl(e, in_mod);
                    }
                }
                ItemKind::Impl => {
                    if let Some(im) = impls.get(it.index) {
                        self.impl_decl(im);
                    }
                }
                ItemKind::Signal => {
                    if let Some(sig) = signals.get(it.index) {
                        self.signal(sig, in_mod);
                    }
                }
                ItemKind::Mod => {
                    if let Some(m) = mods.get(it.index) {
                        self.mod_decl(m, in_mod);
                    }
                }
                ItemKind::Singleton => {
                    if let Some(name) = singletons.get(it.index) {
                        self.pad();
                        self.write("singleton ");
                        self.write(name);
                        self.write(";\n");
                    }
                }
                ItemKind::ClassName => {
                    if let Some(name) = class_names.get(it.index) {
                        self.pad();
                        self.write("class_name ");
                        self.write(&name.name);
                        self.write(";\n");
                    }
                }
                ItemKind::Const => {
                    if let Some(c) = consts.get(it.index) {
                        self.const_decl(c);
                    }
                }
                ItemKind::Macro => {
                    if let Some(m) = macros.get(it.index) {
                        self.macro_decl(m);
                    }
                }
            }
        }
        if self.opts.keep_comments && !trailing.is_empty() {
            if !first {
                self.line();
            }
            self.emit_comments(trailing);
        }
    }

    fn emit_comments(&mut self, comments: &[String]) {
        if !self.opts.keep_comments {
            return;
        }
        for c in comments {
            if c.is_empty() {
                self.line();
                continue;
            }
            self.pad();
            self.write(c);
            self.write("\n");
        }
    }

    fn item_vis(&mut self, is_pub: bool, in_mod: bool) {
        if !is_pub {
            self.write("private ");
        } else if in_mod {
            self.write("pub ");
        }
    }

    fn fn_vis(&mut self, vis: Vis, is_pub: bool, in_mod: bool) {
        if vis == Vis::Private || !is_pub {
            self.write("private ");
        } else if vis == Vis::Protected {
            self.write("protected ");
        } else if in_mod && is_pub {
            self.write("pub ");
        }
    }

    fn mod_decl(&mut self, m: &ModDecl, in_mod: bool) {
        self.pad();
        self.item_vis(m.is_pub, in_mod);
        self.write("mod ");
        self.write(&m.name);
        self.write(" {\n");
        self.indent += 1;
        self.emit_items(
            &m.items,
            &m.imports,
            None,
            &m.fns,
            &m.structs,
            &m.classes,
            &m.traits,
            &m.enums,
            &m.impls,
            &m.signals,
            &m.mods,
            &m.singletons,
            &m.class_names,
            &m.consts,
            &m.macros,
            &m.trailing_comments,
            true,
        );
        self.indent -= 1;
        self.writeln("}");
    }

    fn path_sep(colon: bool) -> &'static str {
        if colon {
            "::"
        } else {
            "."
        }
    }

    fn write_path(&mut self, path: &[String], colon: bool) {
        for (i, part) in path.iter().enumerate() {
            if i > 0 {
                self.write(Self::path_sep(colon));
            }
            self.write(part);
        }
    }

    fn file_mod_decl(&mut self, decl: &crate::ast::FileModDecl) {
        self.pad();
        self.write("mod ");
        self.write_path(&decl.path, decl.colon);
        self.write(";\n");
    }

    fn import_decl(&mut self, im: &ImportDecl) {
        self.pad();
        if im.is_from {
            self.write("from ");
            let module = im.from_module_segments();
            if module.is_empty() {
                if let Some(head) = im.path.first() {
                    self.write(head);
                }
            } else {
                self.write_path(module, im.colon);
            }
            self.write(" import ");
            let item = im.imported_name();
            if item.is_empty() {
                if let Some(last) = im.path.last() {
                    self.write(last);
                }
            } else {
                self.write(item);
            }
        } else {
            self.write("import ");
            self.write_path(&im.path, im.colon);
        }
        if !im.alias.is_empty() {
            self.write(" as ");
            self.write(&im.alias);
        }
        for extra in &im.more {
            self.write(", ");
            self.write_path(&extra.path, im.colon);
            if !extra.alias.is_empty() {
                self.write(" as ");
                self.write(&extra.alias);
            }
        }
        self.write(";\n");
    }

    fn fn_item(&mut self, func: &FnDecl, in_mod: bool) {
        self.emit_comments(&func.leading_comments);
        if func.is_test {
            self.writeln("@test");
        }
        if func.is_deprecated {
            self.writeln("@deprecated");
        }
        if func.is_constexpr {
            self.writeln("@constexpr");
        }
        if func.is_ufcs {
            self.writeln("@ufcs");
        }
        if func.is_extern() {
            self.pad();
            self.fn_vis(func.vis, func.is_pub, in_mod);
            self.write("extern ");
            self.write(&func.extern_lang);
            self.write(" ");
            self.write(&escape_string(&func.extern_lib));
            self.write(" ");
            self.write(&escape_string(&func.extern_symbol));
            self.write(" fn ");
            self.write(&func.name);
            self.type_params(&func.type_params);
            self.write_sig(func);
            self.write(";\n");
            return;
        }
        self.pad();
        if func.is_abstract {
            self.write("abstract ");
        }
        if func.is_final {
            self.write("final ");
        }
        if func.is_static {
            self.write("static ");
        }
        self.fn_vis(func.vis, func.is_pub, in_mod);
        if func.is_async {
            self.write("async ");
        }
        self.write("fn ");
        self.write(&func.name);
        self.type_params(&func.type_params);
        self.write_sig(func);
        if func.is_abstract {
            self.write(";\n");
            return;
        }
        self.write(" ");
        self.block_open();
        self.stmts(&func.body);
        self.block_close(true);
    }

    fn fn_inline(&mut self, func: &FnDecl) {
        if func.is_async {
            self.write("async ");
        }
        self.write("fn ");
        self.type_params(&func.type_params);
        self.write("(");
        self.write_params(func);
        self.write(")");
        if func.throws_ex {
            self.write(" throws");
        }
        if !func.return_type.is_empty() {
            self.write(": ");
            self.write(&pretty_ty(&func.return_type));
        }
        self.write(" ");
        self.block_open();
        self.stmts(&func.body);
        self.block_close(false);
    }

    fn write_sig(&mut self, func: &FnDecl) {
        self.write("(");
        self.write_params(func);
        self.write(")");
        if func.throws_ex {
            self.write(" throws");
        }
        if !func.return_type.is_empty() {
            self.write(": ");
            self.write(&pretty_ty(&func.return_type));
        }
    }

    fn write_params(&mut self, func: &FnDecl) {
        for i in 0..func.params.len() {
            if i > 0 {
                self.write(", ");
            }
            self.write(&func.params[i]);
            if let Some(ty) = func.param_types.get(i) {
                if !ty.is_empty() {
                    self.write(": ");
                    self.write(&pretty_ty(ty));
                }
            }
            if let Some(Some(def)) = func.param_defaults.get(i) {
                self.write(" = ");
                self.expr(Some(def), 0);
            }
        }
        if func.is_vararg {
            if !func.params.is_empty() {
                self.write(", ");
            }
            self.write("...");
        }
    }

    fn type_params(&mut self, params: &[TypeParam]) {
        if params.is_empty() {
            return;
        }
        self.write("[");
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                self.write(", ");
            }
            self.write(&p.name);
            if !p.bounds.is_empty() {
                self.write(": ");
                for (b, bound) in p.bounds.iter().enumerate() {
                    if b > 0 {
                        self.write(" + ");
                    }
                    self.write(bound);
                }
            }
        }
        self.write("]");
    }

    fn type_args(&mut self, args: &[String]) {
        if args.is_empty() {
            return;
        }
        self.write("[");
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                self.write(", ");
            }
            self.write(a);
        }
        self.write("]");
    }

    fn signal(&mut self, sig: &SignalDecl, in_mod: bool) {
        self.emit_comments(&sig.leading_comments);
        self.pad();
        self.item_vis(sig.is_pub, in_mod);
        self.write("signal ");
        self.write(&sig.name);
        self.write("(");
        for i in 0..sig.params.len() {
            if i > 0 {
                self.write(", ");
            }
            self.write(&sig.params[i]);
            if let Some(ty) = sig.param_types.get(i) {
                if !ty.is_empty() {
                    self.write(": ");
                    self.write(ty);
                }
            }
        }
        self.write(");\n");
    }

    fn macro_decl(&mut self, m: &MacroDecl) {
        self.pad();
        self.write("macro ");
        self.write(&m.name);
        self.write(" {\n");
        self.indent += 1;
        for rule in &m.rules {
            self.pad();
            self.write("(");
            for (i, part) in rule.parts.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                match part {
                    MacroPart::One { name, literal } => {
                        self.write("$");
                        self.write(name);
                        self.write(if *literal { ":literal" } else { ":expr" });
                    }
                    MacroPart::Repeat { name, literal } => {
                        self.write("$($");
                        self.write(name);
                        self.write(if *literal { ":literal" } else { ":expr" });
                        self.write("),*");
                    }
                }
            }
            self.write(") = ");
            self.expr(Some(&rule.template), 0);
            self.write(";\n");
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn const_decl(&mut self, c: &ConstDecl) {
        self.emit_comments(&c.leading_comments);
        self.pad();
        self.write("const ");
        self.write(&c.name);
        if !c.type_name.is_empty() {
            self.write(": ");
            self.write(&c.type_name);
        }
        self.write(" = ");
        self.expr(c.value.as_ref(), 0);
        self.write(";\n");
    }

    fn derives(&mut self, names: &[String]) {
        if names.is_empty() {
            return;
        }
        self.pad();
        self.write("@derive(");
        for (i, name) in names.iter().enumerate() {
            if i > 0 {
                self.write(", ");
            }
            self.write(name);
        }
        self.write(")\n");
    }

    fn struct_decl(&mut self, s: &StructDecl, in_mod: bool) {
        self.derives(&s.derives);
        self.pad();
        self.item_vis(s.is_pub, in_mod);
        self.write(if s.is_data { "data " } else { "struct " });
        self.write(&s.name);
        self.type_params(&s.type_params);
        if !s.impl_traits.is_empty() {
            self.write(" impl ");
            for (i, t) in s.impl_traits.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                self.write(t);
            }
        }
        self.write(" {\n");
        self.indent += 1;
        for i in 0..s.fields.len() {
            if let Some(comments) = s.field_leading_comments.get(i) {
                self.emit_comments(comments);
            }
            self.pad();
            if let Some(v) = s.field_vis.get(i) {
                if *v == Vis::Private {
                    self.write("private ");
                } else if *v == Vis::Protected {
                    self.write("protected ");
                }
            }
            if s.field_optional.get(i).copied().unwrap_or(false) {
                self.write("@optional ");
            }
            if s.field_state.get(i).copied().unwrap_or(false) {
                self.write("@State ");
            }
            if s.field_binding.get(i).copied().unwrap_or(false) {
                self.write("@Binding ");
            }
            self.write(&s.fields[i]);
            if let Some(ty) = s.field_types.get(i) {
                if !ty.is_empty() {
                    self.write(": ");
                    self.write(ty);
                }
            }
            if let Some(Some(default)) = s.field_defaults.get(i) {
                self.write(" = ");
                self.expr(Some(default), 0);
            }
            self.write(";\n");
        }
        for sig in &s.signals {
            self.signal(sig, false);
        }
        for m in &s.methods {
            if m.generated {
                continue;
            }
            self.line();
            self.fn_item(m, false);
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn class_decl(&mut self, c: &ClassDecl, in_mod: bool) {
        self.derives(&c.derives);
        self.pad();
        if c.is_abstract {
            self.write("abstract ");
        }
        if c.is_final {
            self.write("final ");
        }
        self.item_vis(c.is_pub, in_mod);
        if c.registered {
            self.write("class_name ");
        } else {
            self.write("class ");
        }
        self.write(&c.name);
        self.type_params(&c.type_params);
        if !c.parent.is_empty() {
            self.write(" extends ");
            self.write(&c.parent);
        }
        if !c.impl_traits.is_empty() {
            self.write(" impl ");
            for (i, t) in c.impl_traits.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                self.write(t);
            }
        }
        self.write(" {\n");
        self.indent += 1;
        for nested in &c.classes {
            self.emit_comments(&nested.leading_comments);
            self.class_decl(nested, false);
        }
        for f in &c.fields {
            self.emit_comments(&f.leading_comments);
            self.class_field(f);
        }
        for cd in &c.consts {
            self.const_decl(cd);
        }
        for sig in &c.signals {
            self.signal(sig, false);
        }
        for m in &c.methods {
            if m.generated {
                continue;
            }
            self.line();
            self.fn_item(m, false);
        }
        for ti in &c.trait_impls {
            self.line();
            self.emit_comments(&ti.leading_comments);
            self.pad();
            self.write("impl ");
            self.write(&ti.trait_name);
            self.type_params(&ti.type_params);
            self.write(" {\n");
            self.indent += 1;
            for m in &ti.methods {
                self.fn_item(m, false);
            }
            self.indent -= 1;
            self.writeln("}");
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn class_field(&mut self, f: &ClassField) {
        self.pad();
        if f.vis == Vis::Private {
            self.write("private ");
        } else if f.vis == Vis::Protected {
            self.write("protected ");
        }
        if f.optional {
            self.write("@optional ");
        }
        if f.exported {
            self.write("export ");
        }
        if f.has_range {
            self.write("range(");
            self.write(&f.range_min);
            self.write(", ");
            self.write(&f.range_max);
            if !f.range_step.is_empty() {
                self.write(", ");
                self.write(&f.range_step);
            }
            for s in &f.range_suffixes {
                self.write(", ");
                self.write(&escape_string(s));
            }
            self.write(") ");
        }
        if f.has_enum {
            self.write("enum(");
            for (n, name) in f.enum_names.iter().enumerate() {
                if n > 0 {
                    self.write(", ");
                }
                self.write(&escape_string(name));
            }
            self.write(") ");
        }
        if f.has_flags {
            self.write("flags(");
            for (n, name) in f.flag_names.iter().enumerate() {
                if n > 0 {
                    self.write(", ");
                }
                self.write(&escape_string(name));
            }
            self.write(") ");
        }
        if f.has_file {
            self.write("file(");
            for (n, name) in f.file_filters.iter().enumerate() {
                if n > 0 {
                    self.write(", ");
                }
                self.write(&escape_string(name));
            }
            self.write(") ");
        }
        if f.has_dir {
            self.write("dir ");
        }
        if f.has_multiline {
            self.write("multiline ");
        }
        if f.onready {
            self.write("@onready ");
        }
        self.write("var ");
        self.write(&f.name);
        if !f.ty.is_empty() {
            self.write(": ");
            self.write(&f.ty);
        }
        if f.has_default {
            self.write(" = ");
            self.expr(f.default_value.as_ref(), 0);
        }
        let set_first = match (&f.setter, &f.getter) {
            (Some(set), Some(get)) => set.span.offset <= get.span.offset,
            _ => f.setter.is_some(),
        };
        if set_first {
            self.field_setter(f.setter.as_ref());
            self.field_getter(f.getter.as_ref());
        } else {
            self.field_getter(f.getter.as_ref());
            self.field_setter(f.setter.as_ref());
        }
        self.write(";\n");
    }

    fn field_setter(&mut self, func: Option<&FnDecl>) {
        let Some(func) = func else {
            return;
        };
        let param = func
            .params
            .iter()
            .find(|name| name.as_str() != "self")
            .map(String::as_str)
            .unwrap_or("value");
        self.write(" set(");
        self.write(param);
        self.write(") ");
        self.block_open();
        self.stmts(&func.body);
        self.block_close(false);
    }

    fn field_getter(&mut self, func: Option<&FnDecl>) {
        let Some(func) = func else {
            return;
        };
        self.write(" get ");
        self.block_open();
        self.stmts(&func.body);
        self.block_close(false);
    }

    fn trait_decl(&mut self, t: &TraitDecl, in_mod: bool) {
        self.pad();
        self.item_vis(t.is_pub, in_mod);
        self.write("trait ");
        self.write(&t.name);
        self.type_params(&t.type_params);
        self.write(" {\n");
        self.indent += 1;
        for m in &t.methods {
            self.emit_comments(&m.leading_comments);
            self.pad();
            self.write("fn ");
            self.write(&m.name);
            self.write("(");
            for i in 0..m.params.len() {
                if i > 0 {
                    self.write(", ");
                }
                self.write(&m.params[i]);
                if let Some(ty) = m.param_types.get(i) {
                    if !ty.is_empty() {
                        self.write(": ");
                        self.write(ty);
                    }
                }
            }
            self.write(")");
            if m.throws_ex {
                self.write(" throws");
            }
            if !m.return_type.is_empty() {
                self.write(": ");
                self.write(&m.return_type);
            }
            self.write(";\n");
        }
        for sig in &t.signals {
            self.signal(sig, false);
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn enum_decl(&mut self, e: &EnumDecl, in_mod: bool) {
        self.derives(&e.derives);
        self.pad();
        self.item_vis(e.is_pub, in_mod);
        self.write("enum ");
        self.write(&e.name);
        self.type_params(&e.type_params);
        self.write(" {\n");
        self.indent += 1;
        for (i, v) in e.variants.iter().enumerate() {
            self.emit_comments(&v.leading_comments);
            self.pad();
            self.write(&v.name);
            self.enum_payload(v);
            if i + 1 < e.variants.len() {
                self.write(",");
            }
            self.line();
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn enum_payload(&mut self, v: &EnumVariant) {
        let n = v.field_names.len().max(v.field_types.len());
        if n > 0 {
            self.write("(");
            for i in 0..n {
                if i > 0 {
                    self.write(", ");
                }
                let name = v.field_names.get(i).map(String::as_str).unwrap_or("");
                let ty = v.field_types.get(i).map(String::as_str).unwrap_or("");
                if !name.is_empty() {
                    self.write(name);
                    if !ty.is_empty() {
                        self.write(": ");
                        self.write(ty);
                    }
                } else if !ty.is_empty() {
                    self.write(ty);
                } else {
                    self.write("_");
                }
            }
            self.write(")");
        } else if v.arity > 0 {
            self.write("(");
            for a in 0..v.arity {
                if a > 0 {
                    self.write(", ");
                }
                self.write("_");
            }
            self.write(")");
        }
    }

    fn impl_decl(&mut self, im: &ImplDecl) {
        self.pad();
        self.write("impl");
        self.type_params(&im.type_params);
        self.write(" ");
        if !im.trait_name.is_empty() {
            self.write(&im.trait_name);
            self.write(" for ");
            self.write(&im.type_name);
        } else {
            self.write(&im.type_name);
        }
        self.write(" {\n");
        self.indent += 1;
        for m in &im.methods {
            self.fn_item(m, false);
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn block_open(&mut self) {
        self.write("{\n");
        self.indent += 1;
    }

    fn block_close(&mut self, newline_after: bool) {
        self.indent -= 1;
        self.pad();
        self.write("}");
        if newline_after {
            self.line();
        }
    }

    fn stmts(&mut self, body: &[Stmt]) {
        for s in body {
            self.stmt(s);
        }
    }

    fn end_stmt(&mut self, s: &Stmt) {
        self.write(";");
        if self.opts.keep_comments && !s.trailing_comment.is_empty() {
            self.write(" ");
            self.write(&s.trailing_comment);
        }
        self.write("\n");
    }

    fn stmt(&mut self, s: &Stmt) {
        if s.generated {
            return;
        }
        if self.opts.keep_comments {
            self.emit_comments(&s.leading_comments);
        }
        match s.kind {
            StmtKind::Comment => {}
            StmtKind::Expr => {
                self.pad();
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::Var | StmtKind::Const => {
                self.pad();
                self.write(if s.kind == StmtKind::Const {
                    "const "
                } else {
                    "var "
                });
                self.write(&s.name);
                if !s.type_name.is_empty() {
                    self.write(": ");
                    self.write(&s.type_name);
                }
                self.write(" = ");
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::Assign => {
                self.pad();
                self.write(&s.name);
                self.write(" ");
                self.write(&s.op);
                self.write(" ");
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::FieldAssign => {
                self.pad();
                self.expr(s.target.as_ref(), 0);
                self.write(".");
                self.write(&s.name);
                self.write(" ");
                self.write(&s.op);
                self.write(" ");
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::IndexAssign => {
                self.pad();
                if let Some(target) = s.target.as_ref() {
                    if target.kind == ExprKind::Index && target.kids.len() >= 2 {
                        self.expr(target.kids.first(), POSTFIX);
                        self.write("[");
                        self.expr(target.kids.get(1), 0);
                        self.write("]");
                    } else {
                        self.expr(Some(target), 0);
                    }
                }
                self.write(" ");
                self.write(&s.op);
                self.write(" ");
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::Return => {
                self.pad();
                self.write("return");
                if s.has_expr {
                    self.write(" ");
                    self.expr(s.expr.as_ref(), 0);
                }
                self.end_stmt(s);
            }
            StmtKind::If => self.stmt_if(s),
            StmtKind::While => {
                self.pad();
                self.write("while (");
                self.expr(s.expr.as_ref(), 0);
                self.write(") ");
                self.block_open();
                self.stmts(&s.body);
                self.block_close(true);
            }
            StmtKind::For => {
                self.pad();
                self.write("for ");
                self.write(&s.name);
                self.write(" in ");
                self.expr(s.expr.as_ref(), 0);
                self.write(" ");
                self.block_open();
                self.stmts(&s.body);
                self.block_close(true);
            }
            StmtKind::Match => self.stmt_match(s),
            StmtKind::Pass => {
                self.pad();
                self.write("pass");
                self.end_stmt(s);
            }
            StmtKind::Break => {
                self.pad();
                self.write("break");
                self.end_stmt(s);
            }
            StmtKind::Continue => {
                self.pad();
                self.write("continue");
                self.end_stmt(s);
            }
            StmtKind::Throw => {
                self.pad();
                self.write("throw ");
                self.expr(s.expr.as_ref(), 0);
                self.end_stmt(s);
            }
            StmtKind::Do => {
                self.pad();
                self.write("do ");
                self.block_open();
                self.stmts(&s.body);
                self.block_close(false);
                if !s.name.is_empty() {
                    self.write(" catch ");
                    self.write(&s.name);
                    self.write(" ");
                    self.block_open();
                    self.stmts(&s.else_body);
                    self.block_close(false);
                }
                self.line();
            }
        }
    }

    fn stmt_if(&mut self, s: &Stmt) {
        self.pad();
        self.write("if (");
        self.expr(s.expr.as_ref(), 0);
        self.write(") ");
        self.block_open();
        self.stmts(&s.body);
        self.block_close(false);
        if !s.else_body.is_empty() {
            if s.else_body.len() == 1 && s.else_body[0].kind == StmtKind::If {
                let mut cur = &s.else_body[0];
                loop {
                    self.write(" elif (");
                    self.expr(cur.expr.as_ref(), 0);
                    self.write(") ");
                    self.block_open();
                    self.stmts(&cur.body);
                    self.block_close(false);
                    if cur.else_body.len() == 1 && cur.else_body[0].kind == StmtKind::If {
                        cur = &cur.else_body[0];
                        continue;
                    }
                    if !cur.else_body.is_empty() {
                        self.write(" else ");
                        self.block_open();
                        self.stmts(&cur.else_body);
                        self.block_close(false);
                    }
                    break;
                }
            } else {
                self.write(" else ");
                self.block_open();
                self.stmts(&s.else_body);
                self.block_close(false);
            }
        }
        self.line();
    }

    fn stmt_match(&mut self, s: &Stmt) {
        self.pad();
        self.write("match ");
        self.expr(s.expr.as_ref(), 0);
        self.write(" {\n");
        self.indent += 1;
        for arm in &s.arms {
            self.pad();
            match arm.pat {
                Pat::Wildcard => self.write("_"),
                Pat::Int => self.write(&arm.number.to_string()),
                Pat::Float => {
                    if !arm.text.is_empty() {
                        self.write(&arm.text);
                    } else {
                        self.write(&float_fallback(arm.real));
                    }
                }
                Pat::String => self.write(&escape_string(&arm.text)),
                Pat::Bool => self.write(if arm.boolean_value { "true" } else { "false" }),
                Pat::Variant => self.match_variant(arm),
            }
            self.write(" {\n");
            self.indent += 1;
            self.stmts(&arm.body);
            self.indent -= 1;
            self.writeln("}");
        }
        self.indent -= 1;
        self.writeln("}");
    }

    fn match_variant(&mut self, arm: &MatchArm) {
        self.write(&arm.name);
        let named = arm.field_names.iter().any(|n| !n.is_empty());
        if named {
            let n = arm.field_names.len().max(arm.binds.len());
            self.write("(");
            for i in 0..n {
                if i > 0 {
                    self.write(", ");
                }
                let fname = arm.field_names.get(i).map(String::as_str).unwrap_or("");
                let bind = arm.binds.get(i).map(String::as_str).unwrap_or("");
                if !fname.is_empty() {
                    self.write(fname);
                    if !bind.is_empty() {
                        self.write(": ");
                        self.write(bind);
                    }
                } else if !bind.is_empty() {
                    self.write(bind);
                }
            }
            self.write(")");
        } else if !arm.binds.is_empty() {
            self.write("(");
            for (i, b) in arm.binds.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                self.write(b);
            }
            self.write(")");
        } else if !arm.field_names.is_empty() {
            self.write("(");
            self.write(")");
        }
    }

    fn expr(&mut self, e: Option<&Expr>, parent: i32) {
        let Some(e) = e else {
            return;
        };
        let prec = expr_prec(e);
        let wrap = prec < parent;
        if wrap {
            self.write("(");
        }
        self.expr_body(e);
        if wrap {
            self.write(")");
        }
    }

    fn expr_body(&mut self, e: &Expr) {
        match e.kind {
            ExprKind::Int => self.write(&e.number.to_string()),
            ExprKind::Float => {
                if !e.text.is_empty() {
                    self.write(&e.text);
                } else {
                    self.write(&float_fallback(e.real));
                }
            }
            ExprKind::String => self.write(&escape_string(&e.text)),
            ExprKind::Format => {
                self.write("f\"");
                for (n, kid) in e.kids.iter().enumerate() {
                    let lit = e.names.get(n).map(String::as_str) == Some("lit");
                    if lit && kid.kind == ExprKind::String {
                        self.write(&escape_format_body(&kid.text));
                    } else {
                        self.write("{");
                        self.expr(Some(kid), 0);
                        self.write("}");
                    }
                }
                self.write("\"");
            }
            ExprKind::Bool => self.write(if e.boolean_value { "true" } else { "false" }),
            ExprKind::Var => {
                if !e.module.is_empty() {
                    self.write(&e.module);
                    self.write(".");
                }
                self.write(&e.text);
                self.type_args(&e.type_args);
            }
            ExprKind::Unary => {
                self.write(&e.text);
                self.expr(e.kids.first(), UNARY);
            }
            ExprKind::Binary => {
                let prec = bin_prec(&e.text);
                self.expr(e.kids.first(), prec);
                self.write(" ");
                self.write(&e.text);
                self.write(" ");
                self.expr(e.kids.get(1), prec + 1);
            }
            ExprKind::Call => {
                let mut start = 0;
                if !e.text.is_empty() {
                    self.write(&e.text);
                } else if let Some(callee) = e.kids.first() {
                    self.expr(Some(callee), POSTFIX);
                    start = 1;
                }
                self.type_args(&e.type_args);
                self.write("(");
                let end = if e.trailing && !e.kids.is_empty() {
                    e.kids.len() - 1
                } else {
                    e.kids.len()
                };
                for (i, kid) in e.kids.iter().enumerate().skip(start) {
                    if i >= end {
                        break;
                    }
                    if i > start {
                        self.write(", ");
                    }
                    self.expr(Some(kid), 0);
                }
                self.write(")");
                if e.trailing {
                    if let Some(lambda) = e.kids.last() {
                        self.write(" ");
                        self.expr(Some(lambda), 0);
                    }
                }
            }
            ExprKind::MethodCall => {
                self.expr(e.kids.first(), POSTFIX);
                self.write(".");
                self.write(&e.text);
                self.type_args(&e.type_args);
                self.write("(");
                let end = if e.trailing && e.kids.len() > 1 {
                    e.kids.len() - 1
                } else {
                    e.kids.len()
                };
                for (i, kid) in e.kids.iter().enumerate().skip(1) {
                    if i >= end {
                        break;
                    }
                    if i > 1 {
                        self.write(", ");
                    }
                    self.expr(Some(kid), 0);
                }
                self.write(")");
                if e.trailing {
                    if let Some(lambda) = e.kids.last() {
                        self.write(" ");
                        self.expr(Some(lambda), 0);
                    }
                }
            }
            ExprKind::Builder => {
                if let Some(call) = e.kids.first() {
                    self.expr(Some(call), POSTFIX);
                }
                self.write(" {\n");
                self.indent += 1;
                for child in e.kids.iter().skip(1) {
                    self.pad();
                    self.expr(Some(child), 0);
                    self.write(";\n");
                }
                self.indent -= 1;
                self.pad();
                self.write("}");
            }
            ExprKind::Member => {
                self.expr(e.kids.first(), POSTFIX);
                self.write(".");
                self.write(&e.text);
            }
            ExprKind::Index => {
                self.expr(e.kids.first(), POSTFIX);
                self.write("[");
                self.expr(e.kids.get(1), 0);
                self.write("]");
            }
            ExprKind::Array => {
                self.write("[");
                for (i, kid) in e.kids.iter().enumerate() {
                    if i > 0 {
                        self.write(", ");
                    }
                    self.expr(Some(kid), 0);
                }
                self.write("]");
            }
            ExprKind::Map => {
                self.write("{");
                let mut i = 0;
                while i + 1 < e.kids.len() {
                    if i > 0 {
                        self.write(", ");
                    }
                    self.expr(e.kids.get(i), 0);
                    self.write(": ");
                    self.expr(e.kids.get(i + 1), 0);
                    i += 2;
                }
                self.write("}");
            }
            ExprKind::StructLit => {
                self.write(&e.text);
                self.type_args(&e.type_args);
                self.write(" {");
                if !e.names.is_empty() {
                    self.write(" ");
                    for (i, name) in e.names.iter().enumerate() {
                        if i > 0 {
                            self.write(", ");
                        }
                        self.write(name);
                        self.write(": ");
                        if let Some(kid) = e.kids.get(i) {
                            self.expr(Some(kid), 0);
                        }
                    }
                    self.write(" ");
                }
                self.write("}");
            }
            ExprKind::Range => {
                self.expr(e.kids.first(), 1);
                if e.text.is_empty() {
                    self.write(if e.boolean_value { "..=" } else { ".." });
                } else {
                    self.write(&e.text);
                }
                self.expr(e.kids.get(1), 1);
            }
            ExprKind::Try => {
                self.write("try ");
                self.expr(e.kids.first(), UNARY);
            }
            ExprKind::Await => {
                self.write("await ");
                self.expr(e.kids.first(), UNARY);
            }
            ExprKind::Cast => {
                self.expr(e.kids.first(), POSTFIX);
                self.write(" as ");
                self.write(&e.text);
            }
            ExprKind::Is => {
                self.expr(e.kids.first(), POSTFIX);
                self.write(" is ");
                self.write(&e.text);
            }
            ExprKind::If => self.write_if_expr(e, true),
            ExprKind::New => {
                self.write("new ");
                self.write(&e.text);
            }
            ExprKind::NodePath => {
                self.write(if e.boolean_value { "%" } else { "$" });
                if plain_node_path(&e.text) {
                    self.write(&e.text);
                } else {
                    self.write(&escape_string(&e.text));
                }
            }
            ExprKind::Null => self.write("null"),
            ExprKind::Macro => {
                self.write(&e.text);
                self.write("!");
                let (open, close) = match e.module.as_str() {
                    "[" => ("[", "]"),
                    "{" => ("{", "}"),
                    _ => ("(", ")"),
                };
                self.write(open);
                for (i, kid) in e.kids.iter().enumerate() {
                    if i > 0 {
                        self.write(", ");
                    }
                    self.expr(Some(kid), 0);
                }
                self.write(close);
            }
            ExprKind::Hole => {
                self.write("$");
                self.write(&e.text);
                if e.boolean_value {
                    self.write(":text");
                }
            }
            ExprKind::Repeat => {
                self.write("$($");
                self.write(&e.text);
                self.write("),*");
            }
            ExprKind::Lambda => {
                if let Some(func) = e.lambda.as_ref() {
                    self.fn_inline(func);
                } else {
                    self.write("fn () {}");
                }
            }
        }
    }

    fn write_if_expr(&mut self, e: &Expr, first: bool) {
        if e.kind != ExprKind::If || e.kids.len() < 3 {
            return;
        }
        self.write(if first { "if " } else { "elif " });
        self.expr(e.kids.first(), 0);
        self.write(" { ");
        self.expr(e.kids.get(1), 0);
        self.write(" } ");
        if let Some(alt) = e.kids.get(2) {
            if alt.kind == ExprKind::If {
                self.write_if_expr(alt, false);
            } else {
                self.write("else { ");
                self.expr(Some(alt), 0);
                self.write(" }");
            }
        }
    }
}

fn expr_prec(e: &Expr) -> i32 {
    match e.kind {
        ExprKind::Binary => bin_prec(&e.text),
        ExprKind::Range => 0,
        ExprKind::Unary | ExprKind::Try | ExprKind::Await | ExprKind::New => UNARY,
        ExprKind::Call
        | ExprKind::MethodCall
        | ExprKind::Member
        | ExprKind::Index
        | ExprKind::Cast
        | ExprKind::Is
        | ExprKind::Builder => POSTFIX,
        _ => ATOM,
    }
}

fn bin_prec(op: &str) -> i32 {
    match op {
        "||" => OR,
        "&&" => AND,
        "==" | "!=" => EQ,
        "<" | "<=" | ">" | ">=" => CMP,
        "|" => BITOR,
        "^" => XOR,
        "&" => BITAND,
        "<<" | ">>" => SHIFT,
        "+" | "-" => ADD,
        "*" | "/" | "%" => MUL,
        _ => 0,
    }
}

fn plain_node_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let bytes = path.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !is_ident_start(bytes[i] as char) {
            return false;
        }
        i += 1;
        while i < bytes.len() && is_ident_part(bytes[i] as char) {
            i += 1;
        }
        if i == bytes.len() {
            return true;
        }
        if bytes[i] != b'/' {
            return false;
        }
        i += 1;
    }
    false
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_part(c: char) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

fn escape_string(s: &str) -> String {
    let mut o = String::from("\"");
    push_escaped(&mut o, s, false);
    o.push('"');
    o
}

fn escape_format_body(s: &str) -> String {
    let mut o = String::new();
    push_escaped(&mut o, s, true);
    o
}

fn push_escaped(o: &mut String, s: &str, braces: bool) {
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '{' if braces => o.push_str("{{"),
            '}' if braces => o.push_str("}}"),
            c if (c as u32) < 32 => {
                let _ = std::fmt::Write::write_fmt(o, format_args!("\\x{:02x}", c as u32));
            }
            c => o.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_a_macro_and_its_calls() {
        let source = "macro twice($n:expr) = $n + $n;\nfn main(): Int {\n    var xs = vec![1, 2, 3];\n    print!(\"{} {}\", \"Ada\", 3);\n    assert!(1 > 0);\n    return twice!(len(xs));\n}\n";
        let formatted = format_source(source, "macro.rg", &Options::default());
        assert!(formatted.ok, "{}", formatted.message);
        assert!(formatted.out.contains("macro twice {"));
        assert!(formatted.out.contains("($n:expr) = $n + $n;"));
        assert!(formatted.out.contains("twice!(len(xs))"));
        assert!(formatted.out.contains("vec![1, 2, 3]"));
        assert!(formatted.out.contains("print!(\"{} {}\", \"Ada\", 3)"));
        assert!(formatted.out.contains("assert!(1 > 0)"));
        let again = format_source(&formatted.out, "macro.rg", &Options::default());
        assert!(again.ok, "{}", again.message);
        assert_eq!(again.out, formatted.out);
    }

    #[test]
    fn formats_nested_from_imports() {
        let source = "from std.math import clamp;\nfrom pkg.math import add as plus;\nfn main(): Int {\n    return plus(clamp(1, 0, 2), 3);\n}\n";
        let formatted = format_source(source, "from_nested.rg", &Options::default());
        assert!(formatted.ok, "{}", formatted.message);
        assert!(formatted.out.contains("from std.math import clamp;"));
        assert!(formatted.out.contains("from pkg.math import add as plus;"));
        let again = format_source(&formatted.out, "from_nested.rg", &Options::default());
        assert!(again.ok, "{}", again.message);
        assert_eq!(again.out, formatted.out);
    }
}

#[cfg(test)]
mod derive_tests {
    use super::*;

    #[test]
    fn formats_derive_on_struct_data_and_class() {
        let source = "@derive(Debug, Clone, Eq)\nstruct Point { x: Int; y: Int; }\n@derive(Debug)\ndata Vec2 { x: Int; y: Int; }\n@derive(Debug)\nclass Flag {\n    var on: Bool = false;\n    var n: Int = 0;\n}\n@derive(Debug)\nenum Move {\n    Stay,\n    Go(x: Int, y: Int),\n    Note(String)\n}\n";
        let formatted = format_source(source, "derive.rg", &Options::default());
        assert!(formatted.ok, "{}", formatted.message);
        assert!(formatted
            .out
            .contains("@derive(Debug, Clone, Eq)\nstruct Point"));
        assert!(formatted.out.contains("@derive(Debug)\ndata Vec2"));
        assert!(formatted.out.contains("@derive(Debug)\nclass Flag"));
        assert!(formatted.out.contains("@derive(Debug)\nenum Move"));
        assert!(!formatted.out.contains("fn debug"));
        let again = format_source(&formatted.out, "derive.rg", &Options::default());
        assert!(again.ok, "{}", again.message);
        assert_eq!(again.out, formatted.out);
    }
}

fn float_fallback(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_negative() {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    let s = format!("{n}");
    if let Some(stripped) = s.strip_suffix(".0") {
        stripped.to_string()
    } else {
        s
    }
}

fn pretty_ty(ty: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = ty.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ')' && i + 1 < chars.len() && chars[i + 1] == ':' {
            out.push_str("):");
            i += 2;
            if i >= chars.len() || chars[i] != ' ' {
                out.push(' ');
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}
