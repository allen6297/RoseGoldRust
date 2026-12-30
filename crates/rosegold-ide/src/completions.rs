use std::collections::HashSet;
use std::path::Path;

use rosegold_check::{
    crate_of, export_index, files_for_crate, list_rg_files, lookup, stdlib_children, type_head,
    Project,
};
use rosegold_syntax::*;

use crate::idents;
use crate::keywords::{ATTRIBUTES, EXPORT_HINTS, KEYWORDS, TYPES};
use crate::pos::{self, char_len};
use crate::walk::{
    self, enclosing_class, enclosing_fn, external_type_source, find_enum, guess_type,
    has_class_or_struct, has_named_type, has_signal, parse_quiet, Visit,
};

#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub kind: String,
    pub detail: String,
}

const COLOR_VARIANTS: &[(&str, &str)] = &[
    ("Black", "Color.Black"),
    ("Red", "Color.Red"),
    ("Green", "Color.Green"),
    ("Yellow", "Color.Yellow"),
    ("Blue", "Color.Blue"),
    ("Magenta", "Color.Magenta"),
    ("Cyan", "Color.Cyan"),
    ("White", "Color.White"),
    ("Rgb", "Color.Rgb(r, g, b)"),
    ("Argb", "Color.Argb(a, r, g, b)"),
];

const BUILTIN_MACROS: &[(&str, &str)] = &[
    ("vec!", "vec!($($item:expr),*)"),
    ("print!", "print!($fmt:literal, $($arg:expr),*)"),
    ("assert!", "assert!($cond:expr)"),
];

const DERIVE_PATTERN: &str = "derive!($kind:expr, $name:literal, $($field:literal),*)";

const BUILTINS: &[(&str, &str)] = &[
    ("print", "print(...)"),
    ("assert", "assert(cond)"),
    ("len", "len(xs) — Array, String, or Map"),
    ("checks.eq", "checks.eq(a, b)"),
    ("checks.neq", "checks.neq(a, b)"),
    ("checks.eq_string", "checks.eq_string(a, b)"),
    ("checks.that", "checks.that(cond)"),
    ("argv", "argv(i) — script path at 0"),
    ("argv_len", "argv_len() — argc"),
];

pub fn suggest(source: &str, path: &str, offset: usize) -> Vec<Item> {
    let offset = pos::clamp_offset(source, offset);
    let mut out = Vec::new();
    if in_comment_or_string(source, path, offset) {
        return Vec::new();
    }
    let prefix = idents::line_prefix(source, offset);
    if after_at(&prefix) {
        for (name, detail) in ATTRIBUTES {
            add(&mut out, name, "keyword", detail);
        }
        add(&mut out, "derive(Debug)", "keyword", "@derive(Debug)");
        add(&mut out, "derive(Clone)", "keyword", "@derive(Clone)");
        add(&mut out, "derive(Eq)", "keyword", "@derive(Eq)");
        return unique(out);
    }
    if after_export(&prefix) {
        for (name, detail) in EXPORT_HINTS {
            add(&mut out, name, "keyword", detail);
        }
        return unique(out);
    }
    let from_crate = idents::from_import_crate(&prefix);
    if !from_crate.is_empty() {
        add_from_import_names(&mut out, &from_crate, path);
        return unique(out);
    }
    if idents::after_import_or_from(&prefix) {
        let recv = member_recv(&prefix);
        if recv == "std" {
            add_stdlib_children(&mut out);
        } else {
            add_import_crates(&mut out, path);
        }
        return unique(out);
    }
    let recv = member_recv(&prefix);
    let program = parse_quiet(source, path);
    if !recv.is_empty() {
        add_member(&mut out, &recv, &program, source, path, offset);
        return unique(out);
    }
    if after_colon_type(&prefix) {
        add_types(&mut out, path);
        add_file_types(&mut out, &program);
        return unique(out);
    }
    for kw in KEYWORDS {
        let detail = if *kw == "macro" {
            "macro name($n:expr) = $n;"
        } else {
            "keyword"
        };
        add(&mut out, kw, "keyword", detail);
    }
    for ty in TYPES {
        add(&mut out, ty, "type", "type");
    }
    for (name, detail) in BUILTINS {
        add(&mut out, name, "function", detail);
    }
    for (name, detail) in BUILTIN_MACROS {
        add(&mut out, name, "macro", detail);
    }
    add(&mut out, "std", "module", "stdlib");
    add_file_symbols(&mut out, &program);
    add_file_macros(&mut out, &program);
    add_locals(&mut out, &program, pos::line_col(source, offset).0);
    unique(out)
}

fn add_member(
    out: &mut Vec<Item>,
    recv: &str,
    program: &Program,
    source: &str,
    path: &str,
    offset: usize,
) {
    let crate_name = crate_of(recv, program, path);
    let key = if crate_name.is_empty() {
        recv.to_string()
    } else {
        crate_name
    };
    match key.as_str() {
        "std" => {
            add_stdlib_children(out);
            add(out, "v4", "function", "std.v4()");
            add(out, "nil", "function", "std.nil()");
            add(out, "parse", "function", "std.parse(s) throws");
            add(out, "valid", "function", "std.valid(s)");
            add(out, "UUID", "struct", "data UUID");
        }
        "math" => add_rows(
            out,
            "method",
            &[
                ("int_min", "math.int_min()"),
                ("abs", "math.abs(n)"),
                ("sign", "math.sign(n)"),
                ("min", "math.min(a, b)"),
                ("max", "math.max(a, b)"),
                ("clamp", "math.clamp(v, lo, hi)"),
                ("even", "math.even(n)"),
                ("odd", "math.odd(n)"),
                ("gcd", "math.gcd(a, b)"),
                ("pow", "math.pow(a, b) — Int"),
                ("rand_int", "math.rand_int(n)"),
                ("seed", "math.seed(n)"),
                ("sin", "math.sin(n)"),
                ("cos", "math.cos(n)"),
                ("tan", "math.tan(n)"),
                ("atan2", "math.atan2(y, x)"),
                ("sqrt", "math.sqrt(n)"),
                ("hypot", "math.hypot(a, b)"),
                ("powf", "math.powf(a, b) — Float"),
                ("to_int", "math.to_int(n)"),
                ("to_float", "math.to_float(n)"),
                ("floor", "math.floor(n)"),
                ("ceil", "math.ceil(n)"),
                ("round", "math.round(n)"),
                ("fabs", "math.fabs(n)"),
                ("minf", "math.minf(a, b)"),
                ("maxf", "math.maxf(a, b)"),
                ("clampf", "math.clampf(v, lo, hi)"),
                ("pi", "math.pi()"),
                ("tau", "math.tau()"),
                ("rad", "math.rad(degrees)"),
                ("deg", "math.deg(radians)"),
                ("random", "math.random() — 0..1"),
                ("lerp", "math.lerp(a, b, t)"),
                ("move_toward", "math.move_toward(current, target, delta)"),
            ],
        ),
        "str" => add_rows(
            out,
            "method",
            &[
                ("contains", "str.contains(s, sub)"),
                ("starts_with", "str.starts_with(s, prefix)"),
                ("ends_with", "str.ends_with(s, suffix)"),
                ("length", "str.length(s)"),
                ("is_empty", "str.is_empty(s)"),
                ("is_blank", "str.is_blank(s)"),
                ("repeat", "str.repeat(s, n)"),
                ("upper", "str.upper(s)"),
                ("lower", "str.lower(s)"),
                ("trim", "str.trim(s)"),
                ("trim_start", "str.trim_start(s)"),
                ("trim_end", "str.trim_end(s)"),
                ("slice", "str.slice(s, start, end)"),
                ("split", "str.split(s, sep)"),
                ("lines", "str.lines(s)"),
                ("replace", "str.replace(s, old, with)"),
                ("find", "str.find(s, sub) — index or -1"),
                ("last_find", "str.last_find(s, sub) — index or -1"),
                ("count", "str.count(s, sub)"),
                ("char_at", "str.char_at(s, i)"),
                ("capitalize", "str.capitalize(s)"),
                ("strip_prefix", "str.strip_prefix(s, prefix)"),
                ("strip_suffix", "str.strip_suffix(s, suffix)"),
                ("pad_left", "str.pad_left(s, width, fill)"),
                ("pad_right", "str.pad_right(s, width, fill)"),
                ("bytes", "str.bytes(s)"),
                ("utf8", "str.utf8(raw) throws"),
                ("hex_encode", "str.hex_encode(s) throws"),
                ("hex_decode", "str.hex_decode(s) throws"),
                ("base64_encode", "str.base64_encode(s) throws"),
                ("base64_decode", "str.base64_decode(s) throws"),
                ("base64url_encode", "str.base64url_encode(s) throws"),
                ("base64url_decode", "str.base64url_decode(s) throws"),
                ("url_encode", "str.url_encode(s) throws"),
                ("url_decode", "str.url_decode(s) throws"),
                ("sha256", "str.sha256(s) throws"),
                ("sha256_bytes", "str.sha256_bytes(raw) throws"),
            ],
        ),
        "io" => add_rows(
            out,
            "method",
            &[
                ("exists", "io.exists(path)"),
                ("remove", "io.remove(path)"),
                ("read_text", "io.read_text(path) throws"),
                ("read_lines", "io.read_lines(path) throws"),
                ("write_text", "io.write_text(path, content) throws"),
                ("write_lines", "io.write_lines(path, lines) throws"),
                ("append_text", "io.append_text(path, content) throws"),
                ("list_dir", "io.list_dir(path) throws"),
                ("mkdir", "io.mkdir(path) throws"),
                ("copy", "io.copy(src, dst) throws"),
                ("rename", "io.rename(src, dst) throws"),
                ("read_bytes", "io.read_bytes(path) throws"),
                ("write_bytes", "io.write_bytes(path, bytes) throws"),
                ("read_line", "io.read_line() throws"),
                ("read_stdin", "io.read_stdin() throws"),
            ],
        ),
        "time" => {
            add(out, "Date", "struct", "data Date");
            add_rows(
                out,
                "method",
                &[
                    ("now", "time.now()"),
                    ("sleep", "time.sleep(ms)"),
                    ("delay", "time.delay(ms)"),
                    ("parts", "time.parts(ms)"),
                    (
                        "from_parts",
                        "time.from_parts(year, month, day, hour, minute, second, millisecond) throws",
                    ),
                    ("iso", "time.iso(ms)"),
                    ("parse_iso", "time.parse_iso(s) throws"),
                    ("valid_iso", "time.valid_iso(s)"),
                    ("format", "time.format(ms, pattern) throws"),
                    ("leap_year", "time.leap_year(year)"),
                ],
            );
        }
        "path" => add_rows(
            out,
            "method",
            &[
                ("join", "path.join(a, b)"),
                ("parent", "path.parent(p)"),
                ("stem", "path.stem(p)"),
                ("filename", "path.filename(p)"),
                ("extension", "path.extension(p)"),
            ],
        ),
        "collections" => add_rows(
            out,
            "method",
            &[
                ("contains", "collections.contains(xs, item)"),
                ("index_of", "collections.index_of(xs, item)"),
                ("count", "collections.count(xs, item)"),
                ("is_empty", "collections.is_empty(xs)"),
                ("first", "collections.first(xs, fallback)"),
                ("last", "collections.last(xs, fallback)"),
                ("sum", "collections.sum(xs)"),
                ("product", "collections.product(xs)"),
                ("min", "collections.min(xs, fallback)"),
                ("max", "collections.max(xs, fallback)"),
                ("join", "collections.join(xs, sep)"),
                ("reversed", "collections.reversed(xs)"),
                ("concat", "collections.concat(a, b)"),
                ("unique", "collections.unique(xs)"),
                ("union", "collections.union(a, b)"),
                ("intersection", "collections.intersection(a, b)"),
                ("difference", "collections.difference(a, b)"),
                ("is_subset", "collections.is_subset(xs, ys)"),
                ("contains_all", "collections.contains_all(xs, items)"),
                ("take", "collections.take(xs, n)"),
                ("drop", "collections.drop(xs, n)"),
                ("slice", "collections.slice(xs, start, end)"),
                ("flatten", "collections.flatten(rows)"),
                ("any", "collections.any(xs)"),
                ("all", "collections.all(xs)"),
            ],
        ),
        "helpers" => add_rows(
            out,
            "method",
            &[
                ("id", "helpers.id(namespace, name)"),
                ("namespace_of", "helpers.namespace_of(id)"),
                ("name_of", "helpers.name_of(id)"),
                ("same_id", "helpers.same_id(left, right)"),
                ("holding", "helpers.holding(id)"),
                ("block_at", "helpers.block_at(x, y, z)"),
                ("air", "helpers.air(x, y, z)"),
                ("replace_block", "helpers.replace_block(x, y, z, was, next)"),
                ("floor_block", "helpers.floor_block(n)"),
                ("chunk_of", "helpers.chunk_of(n)"),
                ("stack_at_least", "helpers.stack_at_least(slot, n)"),
            ],
        ),
        "audio" => add_rows(
            out,
            "method",
            &[
                ("backend", "audio.backend()"),
                ("load", "audio.load(path) throws"),
                ("load_bytes", "audio.load_bytes(bytes) throws"),
                ("play", "audio.play(sound) throws"),
                ("play_file", "audio.play_file(path) throws"),
                ("stop", "audio.stop(voice)"),
                ("stop_all", "audio.stop_all()"),
                ("set_volume", "audio.set_volume(volume)"),
                ("volume", "audio.volume()"),
                ("wait", "audio.wait(voice)"),
                ("playing", "audio.playing(voice)"),
                ("tone", "audio.tone(freq, duration_ms) throws"),
                ("tone_wave", "audio.tone_wave(freq, duration_ms, wave) throws"),
                ("unload", "audio.unload(sound)"),
                ("duration_ms", "audio.duration_ms(sound)"),
                ("sample_rate", "audio.sample_rate(sound)"),
                ("channels", "audio.channels(sound)"),
            ],
        ),
        "html" => add_rows(
            out,
            "method",
            &[
                ("escape", "html.escape(s)"),
                ("text", "html.text(s)"),
                ("attr", "html.attr(name, value)"),
                ("void_tag", "html.void_tag(name, attrs)"),
                ("tag", "html.tag(name, attrs, inner)"),
                ("comment", "html.comment(s)"),
                ("decl", "html.decl(css)"),
                ("rule", "html.rule(selector, body)"),
                ("sheet", "html.sheet(rules)"),
                ("style_attr", "html.style_attr(decls)"),
                ("page", "html.page(title, css, body)"),
                ("write", "html.write(path, html) throws"),
            ],
        ),
        "parsing" => add_rows(
            out,
            "module",
            &[
                ("json", "mod json"),
                ("csv", "mod csv"),
                ("toml", "mod toml"),
                ("yaml", "mod yaml"),
            ],
        ),
        "json" => add_rows(
            out,
            "method",
            &[
                ("parse", "json.parse(s) throws"),
                ("stringify", "json.stringify(v)"),
                ("valid", "json.valid(s)"),
            ],
        ),
        "compress" => add_rows(
            out,
            "method",
            &[
                ("gzip", "compress.gzip(bytes) throws"),
                ("gunzip", "compress.gunzip(bytes) throws"),
                ("deflate", "compress.deflate(bytes) throws"),
                ("inflate", "compress.inflate(bytes) throws"),
                ("zlib", "compress.zlib(bytes) throws"),
                ("unzlib", "compress.unzlib(bytes) throws"),
            ],
        ),
        "toml" => add_rows(
            out,
            "method",
            &[
                ("parse", "toml.parse(s) throws"),
                ("stringify", "toml.stringify(v) throws"),
                ("valid", "toml.valid(s)"),
            ],
        ),
        "yaml" => add_rows(
            out,
            "method",
            &[
                ("parse", "yaml.parse(s) throws"),
                ("stringify", "yaml.stringify(v) throws"),
                ("valid", "yaml.valid(s)"),
            ],
        ),
        "csv" => add_rows(
            out,
            "method",
            &[
                ("parse", "csv.parse(s, delim) throws"),
                ("parse_maps", "csv.parse_maps(s, delim) throws"),
                ("stringify", "csv.stringify(rows, delim) throws"),
                ("stringify_maps", "csv.stringify_maps(rows, headers, delim) throws"),
            ],
        ),
        "url" => {
            add(out, "Url", "struct", "data Url");
            add_rows(
                out,
                "method",
                &[
                    ("parse", "url.parse(s) throws"),
                    ("build", "url.build(u)"),
                    ("valid", "url.valid(s)"),
                    ("parse_query", "url.parse_query(q) throws"),
                    ("encode_query", "url.encode_query(pairs) throws"),
                ],
            );
        }
        "http" => {
            add(out, "Response", "struct", "data Response");
            add_rows(
                out,
                "method",
                &[
                    ("get", "http.get(url) throws"),
                    ("request", "http.request(method, url, opts) throws"),
                ],
            );
        }
        "log" => add_rows(
            out,
            "method",
            &[
                ("debug", "log.debug(msg)"),
                ("info", "log.info(msg)"),
                ("warn", "log.warn(msg)"),
                ("error", "log.error(msg)"),
                ("set_level", "log.set_level(name) throws"),
                ("level", "log.level()"),
                ("enabled", "log.enabled(name) throws"),
                ("format_line", "log.format_line(name, msg) throws"),
            ],
        ),
        "regex" => add_rows(
            out,
            "method",
            &[
                ("valid", "regex.valid(pattern)"),
                (
                    "is_match",
                    "regex.is_match(pattern, text) — search anywhere",
                ),
                ("find", "regex.find(pattern, text) — start index or -1"),
                (
                    "find_match",
                    "regex.find_match(pattern, text) — matched text or \"\"",
                ),
                (
                    "captures",
                    "regex.captures(pattern, text) — [full, g1, …] or []",
                ),
                (
                    "findall",
                    "regex.findall(pattern, text) — non-overlapping matches",
                ),
                (
                    "replace",
                    "regex.replace(pattern, text, with) — $1 backrefs",
                ),
                ("split", "regex.split(pattern, text)"),
            ],
        ),
        "vec" => {
            add(out, "Vec2", "class", "class Vec2");
            add(out, "Vec3", "class", "class Vec3");
        }
        "ui" => {
            add_rows(
                out,
                "function",
                &[
                    ("open", "ui.open(title, width, height) throws"),
                    (
                        "open_theme",
                        "ui.open_theme(title, width, height, theme) throws",
                    ),
                    ("open_hidden", "ui.open_hidden(title, width, height) throws"),
                    (
                        "open_hidden_theme",
                        "ui.open_hidden_theme(title, width, height, theme) throws",
                    ),
                    ("run", "ui.run()"),
                    ("count", "ui.count()"),
                    ("backend", "ui.backend()"),
                    ("platform", "ui.platform()"),
                    ("kind", "ui.kind()"),
                    ("font_height", "ui.font_height()"),
                    ("text_width", "ui.text_width(s)"),
                    ("rgb", "ui.rgb(r, g, b)"),
                    ("argb", "ui.argb(a, r, g, b)"),
                    ("default_theme", "ui.default_theme()"),
                    ("clipboard_get", "ui.clipboard_get()"),
                    ("clipboard_set", "ui.clipboard_set(s)"),
                    ("padding", "w.padding(n)"),
                    ("background", "w.background(color)"),
                    ("style", "w.style(Style { fill, pad })"),
                    ("confirm", "ui.confirm(w, title, message, ok)"),
                    ("alert", "ui.alert(w, title, message)"),
                    ("menu", "ui.menu(w, items)"),
                    ("button", "ui.button(theme, text)"),
                    ("label", "ui.label(theme, text)"),
                    ("field", "ui.field(theme, placeholder)"),
                ],
            );
            add(out, "Color", "enum", "enum Color");
            add(out, "Theme", "class", "class Theme");
            add(out, "Window", "class", "class Window");
            add(out, "Label", "class", "class Label");
            add(out, "Button", "class", "class Button");
            add(out, "TextField", "class", "class TextField");
            add(out, "VStack", "class", "class VStack");
            add(out, "HStack", "class", "class HStack");
            add(out, "Style", "class", "class Style");
            add(out, "Widget", "trait", "trait Widget");
            add(out, "Checkbox", "class", "class Checkbox");
            add(out, "Toggle", "class", "class Toggle");
            add(out, "Slider", "class", "class Slider");
            add(out, "Dropdown", "class", "class Dropdown");
            add(out, "ScrollView", "class", "class ScrollView");
            add(out, "Canvas", "class", "class Canvas");
            add(out, "ImageView", "class", "class ImageView");
        }
        "checks" => add_rows(
            out,
            "method",
            &[
                ("eq", "checks.eq(a, b)"),
                ("neq", "checks.neq(a, b)"),
                ("eq_string", "checks.eq_string(a, b)"),
                ("that", "checks.that(cond)"),
            ],
        ),
        "process" => add_rows(
            out,
            "method",
            &[
                ("argv", "process.argv(i)"),
                ("argc", "process.argc()"),
                ("env", "process.env(name) — value or null"),
                ("has_env", "process.has_env(name)"),
                ("run", "process.run(program, args) throws"),
                ("run_opts", "process.run_opts(program, args, opts) throws"),
            ],
        ),
        _ => add_unknown_recv(out, recv, program, source, path, offset),
    }
    if key != "self" && key != "super" {
        add_crate_members(out, &key, path);
    }
}

fn add_crate_members(out: &mut Vec<Item>, crate_name: &str, path: &str) {
    for file in files_for_crate(crate_name, path) {
        let path = file.display().to_string();
        let Some(src) = crate::buffers::read_text(&path) else {
            continue;
        };
        add_file_symbols(out, &parse_quiet(&src, &path));
    }
}

fn add_unknown_recv(
    out: &mut Vec<Item>,
    recv: &str,
    program: &Program,
    source: &str,
    path: &str,
    offset: usize,
) {
    if let Some(en) = find_enum(program, recv) {
        add_enum_variants(out, en);
        add_type_members(out, program, &en.name, true, path);
        return;
    }
    if recv == "Color" {
        add_color_members(out);
        return;
    }
    if has_signal(program, recv) {
        add(out, "connect", "method", &format!("{recv}.connect(fn)"));
        add(out, "emit", "method", &format!("{recv}.emit()"));
        add(
            out,
            "emit_deferred",
            "method",
            &format!("{recv}.emit_deferred()"),
        );
        add(
            out,
            "disconnect",
            "method",
            &format!("{recv}.disconnect(fn)"),
        );
        return;
    }
    let line = pos::line_col(source, offset).0;
    let mut type_name = recv.to_string();
    if !has_named_type(program, recv) {
        if recv == "self" || recv == "super" {
            let class = enclosing_class(program, line);
            type_name = class.map(|c| c.name.clone()).unwrap_or_default();
            if recv == "super" {
                type_name = class.map(|c| c.parent.clone()).unwrap_or_default();
            }
        } else {
            type_name = guess_type(program, recv, line);
        }
    }
    add_type_members(out, program, &type_name, recv == "super", path);
}

fn add_types(out: &mut Vec<Item>, path: &str) {
    for ty in TYPES {
        let mut detail = "type".to_string();
        if let Some(ex) = lookup(ty, path) {
            if !ex.crate_name.is_empty() {
                detail = format!("crate {}", ex.crate_name);
            }
        }
        add(out, ty, "type", &detail);
    }
    for (name, hits) in export_index(path).iter() {
        for ex in hits {
            if ex.kind == "fn" {
                continue;
            }
            add(out, name, "type", &format!("crate {}", ex.crate_name));
            break;
        }
    }
}

fn add_file_types(out: &mut Vec<Item>, program: &Program) {
    struct V<'a> {
        out: &'a mut Vec<Item>,
    }
    impl Visit for V<'_> {
        fn on_class(&mut self, c: &ClassDecl) {
            add(self.out, &c.name, "class", "class");
        }
        fn on_struct(&mut self, s: &StructDecl) {
            add(
                self.out,
                &s.name,
                "struct",
                if s.is_data { "data" } else { "struct" },
            );
        }
        fn on_trait(&mut self, t: &TraitDecl) {
            add(self.out, &t.name, "trait", "trait");
        }
        fn on_enum(&mut self, e: &EnumDecl) {
            add(self.out, &e.name, "enum", "enum");
        }
    }
    walk::walk_program(program, &mut V { out });
}

pub(crate) fn macro_signature(program: &Program, name: &str) -> Option<String> {
    if let Some(decl) = find_macro(program, name) {
        return Some(format_macro_call(&decl.name, &decl.rules));
    }
    builtin_macro_pattern(name)
}

pub(crate) fn find_macro<'a>(program: &'a Program, name: &str) -> Option<&'a MacroDecl> {
    find_macro_in(&program.macros, &program.mods, name)
}

fn find_macro_in<'a>(
    macros: &'a [MacroDecl],
    mods: &'a [ModDecl],
    name: &str,
) -> Option<&'a MacroDecl> {
    for decl in macros {
        if decl.name == name {
            return Some(decl);
        }
    }
    for module in mods {
        if let Some(hit) = find_macro_in(&module.macros, &module.mods, name) {
            return Some(hit);
        }
    }
    None
}

pub(crate) fn macro_holes(program: &Program, name: &str) -> Option<Vec<Vec<String>>> {
    if let Some(decl) = find_macro(program, name) {
        if decl.rules.is_empty() {
            return Some(vec![Vec::new()]);
        }
        return Some(decl.rules.iter().map(holes_of).collect());
    }
    builtin_macro_holes(name)
}

pub(crate) fn builtin_macro_holes(name: &str) -> Option<Vec<Vec<String>>> {
    match name {
        "vec" => Some(vec![vec!["$($item:expr),*".to_string()]]),
        "print" => Some(vec![vec![
            "$fmt:literal".to_string(),
            "$($arg:expr),*".to_string(),
        ]]),
        "assert" => Some(vec![vec!["$cond:expr".to_string()]]),
        "derive" => Some(vec![vec![
            "$kind:expr".to_string(),
            "$name:literal".to_string(),
            "$($field:literal),*".to_string(),
        ]]),
        _ => None,
    }
}

fn holes_of(rule: &MacroRule) -> Vec<String> {
    rule.parts.iter().map(hole_text).collect()
}

fn hole_text(part: &MacroPart) -> String {
    match part {
        MacroPart::One { name, literal } => binder_text(name, *literal, false),
        MacroPart::Repeat { name, literal } => binder_text(name, *literal, true),
    }
}

fn binder_text(name: &str, literal: bool, repeat: bool) -> String {
    let mut out = String::new();
    push_binder(&mut out, name, literal, repeat);
    out
}

pub(crate) fn builtin_macro_pattern(name: &str) -> Option<String> {
    let label = format!("{name}!");
    for (builtin, detail) in BUILTIN_MACROS {
        if *builtin == label {
            return Some((*detail).to_string());
        }
    }
    if name == "derive" {
        return Some(DERIVE_PATTERN.to_string());
    }
    None
}

fn add_file_macros(out: &mut Vec<Item>, program: &Program) {
    add_mod_macros(out, &program.macros, &program.mods);
}

fn add_mod_macros(out: &mut Vec<Item>, macros: &[MacroDecl], mods: &[ModDecl]) {
    for decl in macros {
        if decl.name.is_empty() {
            continue;
        }
        let label = format!("{}!", decl.name);
        let detail = format_macro_call(&decl.name, &decl.rules);
        if let Some(existing) = out
            .iter_mut()
            .find(|item| item.kind == "macro" && item.label == label)
        {
            existing.detail = detail;
            continue;
        }
        add(out, &label, "macro", &detail);
    }
    for module in mods {
        add_mod_macros(out, &module.macros, &module.mods);
    }
}

fn format_macro_call(name: &str, rules: &[MacroRule]) -> String {
    if rules.is_empty() {
        return format!("{name}!()");
    }
    let mut out = String::new();
    for (i, rule) in rules.iter().enumerate() {
        if i > 0 {
            out.push_str(" | ");
        }
        out.push_str(name);
        out.push_str("!(");
        for (j, part) in rule.parts.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            match part {
                MacroPart::One { name, literal } => {
                    push_binder(&mut out, name, *literal, false);
                }
                MacroPart::Repeat { name, literal } => {
                    push_binder(&mut out, name, *literal, true);
                }
            }
        }
        out.push(')');
    }
    out
}

fn push_binder(out: &mut String, name: &str, literal: bool, repeat: bool) {
    let kind = if literal { "literal" } else { "expr" };
    if repeat {
        out.push_str("$($");
        out.push_str(name);
        out.push(':');
        out.push_str(kind);
        out.push_str("),*");
    } else {
        out.push('$');
        out.push_str(name);
        out.push(':');
        out.push_str(kind);
    }
}

fn add_file_symbols(out: &mut Vec<Item>, program: &Program) {
    struct V<'a> {
        out: &'a mut Vec<Item>,
    }
    impl Visit for V<'_> {
        fn on_fn(&mut self, func: &FnDecl) {
            add_fn(self.out, func);
        }
        fn on_class(&mut self, c: &ClassDecl) {
            add(self.out, &c.name, "class", "class");
            for method in &c.methods {
                add_fn(self.out, method);
            }
        }
        fn on_struct(&mut self, s: &StructDecl) {
            add(
                self.out,
                &s.name,
                "struct",
                if s.is_data { "data" } else { "struct" },
            );
            for method in &s.methods {
                add_fn(self.out, method);
            }
        }
        fn on_trait(&mut self, t: &TraitDecl) {
            add(self.out, &t.name, "trait", "trait");
        }
        fn on_enum(&mut self, e: &EnumDecl) {
            add(self.out, &e.name, "enum", "enum");
        }
        fn on_signal(&mut self, s: &SignalDecl) {
            add(self.out, &s.name, "function", "signal");
        }
        fn on_mod(&mut self, m: &ModDecl) {
            add(self.out, &m.name, "module", "mod");
        }
    }
    walk::walk_program(program, &mut V { out });
    add_registered_names(
        out,
        &program.class_names,
        &program.singletons,
        &program.mods,
    );
}

fn add_registered_names(
    out: &mut Vec<Item>,
    class_names: &[ClassName],
    singletons: &[String],
    mods: &[ModDecl],
) {
    for entry in class_names {
        add(out, &entry.name, "class", "class_name");
    }
    for name in singletons {
        add(out, name, "variable", "singleton");
    }
    for module in mods {
        add_registered_names(out, &module.class_names, &module.singletons, &module.mods);
    }
}

fn add_fn(out: &mut Vec<Item>, func: &FnDecl) {
    let mut detail = format!("fn {}(", func.name);
    for (i, name) in func.params.iter().enumerate() {
        if i > 0 {
            detail.push_str(", ");
        }
        detail.push_str(name);
        if let Some(ty) = func.param_types.get(i) {
            if !ty.is_empty() {
                detail.push_str(": ");
                detail.push_str(ty);
            }
        }
    }
    detail.push(')');
    if !func.return_type.is_empty() {
        detail.push_str(": ");
        detail.push_str(&func.return_type);
    }
    add(out, &func.name, "function", &detail);
}

fn add_locals(out: &mut Vec<Item>, program: &Program, line: u32) {
    let Some(func) = enclosing_fn(program, line) else {
        return;
    };
    for (i, name) in func.params.iter().enumerate() {
        if name == "self" {
            continue;
        }
        let ty = func.param_types.get(i).map(|s| s.as_str()).unwrap_or("");
        add(
            out,
            name,
            "variable",
            if ty.is_empty() { "param" } else { ty },
        );
    }
    collect_locals(&func.body, line, out);
}

fn collect_locals(stmts: &[Stmt], line: u32, out: &mut Vec<Item>) {
    for s in stmts {
        if s.span.line > line {
            continue;
        }
        if matches!(s.kind, StmtKind::Var | StmtKind::Const | StmtKind::For) && !s.name.is_empty() {
            let mut detail = match s.kind {
                StmtKind::Const => "const",
                StmtKind::For => "for",
                _ => "var",
            }
            .to_string();
            if !s.type_name.is_empty() {
                detail = s.type_name.clone();
            }
            add(out, &s.name, "variable", &detail);
        }
        collect_locals(&s.body, line, out);
        collect_locals(&s.else_body, line, out);
        for arm in &s.arms {
            for bind in &arm.binds {
                add(out, bind, "variable", "match");
            }
            collect_locals(&arm.body, line, out);
        }
    }
}

fn add_type_members(
    out: &mut Vec<Item>,
    program: &Program,
    type_name: &str,
    skip_fields: bool,
    from_file: &str,
) {
    add_type_members_depth(out, program, type_name, skip_fields, from_file, 0);
}

fn add_type_members_depth(
    out: &mut Vec<Item>,
    program: &Program,
    type_name: &str,
    skip_fields: bool,
    from_file: &str,
    depth: u32,
) {
    if type_name.is_empty() || depth > 8 {
        return;
    }
    let head = type_head(type_name);
    if !has_class_or_struct(program, &head) {
        if let Some((path, src)) = external_type_source(program, &head, from_file) {
            let ext = parse_quiet(&src, &path);
            add_type_members_depth(out, &ext, &head, skip_fields, from_file, depth + 1);
        }
        return;
    }
    struct V<'a> {
        out: &'a mut Vec<Item>,
        program: &'a Program,
        head: String,
        skip_fields: bool,
        from_file: &'a str,
        depth: u32,
    }
    impl Visit for V<'_> {
        fn on_class(&mut self, c: &ClassDecl) {
            if c.name != self.head {
                return;
            }
            if !self.skip_fields {
                for field in &c.fields {
                    add(self.out, &field.name, "field", &field.ty);
                }
            }
            for method in &c.methods {
                add_fn(self.out, method);
            }
            for signal in &c.signals {
                add(self.out, &signal.name, "function", "signal");
            }
            let parent = c.parent.clone();
            add_type_members_depth(
                self.out,
                self.program,
                &parent,
                true,
                self.from_file,
                self.depth + 1,
            );
        }
        fn on_struct(&mut self, s: &StructDecl) {
            if s.name != self.head {
                return;
            }
            if !self.skip_fields {
                for (i, name) in s.fields.iter().enumerate() {
                    let ty = s.field_types.get(i).map(|t| t.as_str()).unwrap_or("");
                    add(self.out, name, "field", ty);
                }
            }
            for method in &s.methods {
                add_fn(self.out, method);
            }
        }
    }
    walk::walk_program(
        program,
        &mut V {
            out,
            program,
            head: head.clone(),
            skip_fields,
            from_file,
            depth,
        },
    );
    for im in &program.impls {
        if head == type_head(&im.type_name) {
            for method in &im.methods {
                add_fn(out, method);
            }
        }
    }
}

fn add_enum_variants(out: &mut Vec<Item>, en: &EnumDecl) {
    for v in &en.variants {
        add(out, &v.name, "enum", &variant_detail(en, v));
    }
}

fn add_color_members(out: &mut Vec<Item>) {
    for (name, detail) in COLOR_VARIANTS {
        add(out, name, "enum", detail);
    }
}

fn variant_detail(en: &EnumDecl, v: &EnumVariant) -> String {
    let mut detail = format!("{}.{}", en.name, v.name);
    if v.arity <= 0 {
        return detail;
    }
    detail.push('(');
    for i in 0..v.arity {
        if i > 0 {
            detail.push_str(", ");
        }
        let field = v
            .field_names
            .get(i as usize)
            .map(|s| s.as_str())
            .unwrap_or("");
        detail.push_str(if field.is_empty() { "_" } else { field });
    }
    detail.push(')');
    detail
}

fn in_comment_or_string(source: &str, path: &str, offset: usize) -> bool {
    let mut junk = Vec::new();
    let tokens = tokenize(source, path, &mut junk);
    let probe = offset.saturating_sub(1);
    for t in tokens {
        if t.kind != Tok::LineComment && t.kind != Tok::BlockComment && t.kind != Tok::String {
            continue;
        }
        let start = pos::offset(source, t.line(), t.col());
        let end = token_end(source, &t, start);
        if probe >= start && probe < end {
            return true;
        }
    }
    false
}

fn token_end(source: &str, t: &Token, start: usize) -> usize {
    if t.kind == Tok::String {
        let chars: Vec<char> = source.chars().collect();
        let mut i = start.min(chars.len());
        if i < chars.len() && chars[i] == '"' {
            i += 1;
        }
        while i < chars.len() {
            let c = chars[i];
            i += 1;
            if c == '\\' && i < chars.len() {
                i += 1;
            } else if c == '"' {
                break;
            }
        }
        return i;
    }
    let len = char_len(&t.text).max(1);
    start.saturating_add(len).min(char_len(source))
}

fn after_at(prefix: &str) -> bool {
    let chars: Vec<char> = prefix.chars().collect();
    let i = skip_ident(&chars);
    i > 0 && chars[i - 1] == '@'
}

fn add_stdlib_children(out: &mut Vec<Item>) {
    for child in stdlib_children() {
        add(out, child, "module", &format!("std.{child}"));
    }
}

fn add_import_crates(out: &mut Vec<Item>, path: &str) {
    add(out, "std", "module", "stdlib");
    add_stdlib_children(out);
    let start = if path.is_empty() {
        Path::new(".").to_path_buf()
    } else {
        Path::new(path).to_path_buf()
    };
    let Ok(Some(project)) = Project::find(&start) else {
        return;
    };
    let mut names: Vec<_> = project.modules.keys().cloned().collect();
    names.sort();
    for name in names {
        add(out, &name, "module", "project module");
    }
}

fn add_from_import_names(out: &mut Vec<Item>, crate_name: &str, path: &str) {
    let want = if crate_name.len() > 4 && crate_name.starts_with("std.") {
        &crate_name[4..]
    } else {
        crate_name
    };
    for (name, hits) in export_index(path).iter() {
        for ex in hits {
            if crate_equals(&ex.crate_name, crate_name, want) {
                let kind = if ex.kind.is_empty() {
                    "value"
                } else {
                    ex.kind.as_str()
                };
                add(out, name, kind, &ex.crate_name);
                break;
            }
        }
    }
    add_project_module_names(out, crate_name, path);
    for file in files_for_crate(crate_name, path) {
        let shown = file.display().to_string();
        let Some(text) = crate::buffers::read_text(&shown) else {
            continue;
        };
        add_file_symbols(out, &parse_quiet(&text, &shown));
    }
}

fn crate_equals(got: &str, crate_name: &str, want: &str) -> bool {
    got == crate_name || got == want || got == format!("std.{want}")
}

fn add_project_module_names(out: &mut Vec<Item>, crate_name: &str, path: &str) {
    let start = if path.is_empty() {
        Path::new(".").to_path_buf()
    } else {
        Path::new(path).to_path_buf()
    };
    let Ok(Some(project)) = Project::find(&start) else {
        return;
    };
    let Some(mapped) = project.module_path(crate_name) else {
        return;
    };
    let files = if mapped.is_dir() {
        list_rg_files(&mapped)
    } else {
        vec![mapped]
    };
    for file in files {
        if !file.is_file() {
            continue;
        }
        let Some(text) = crate::buffers::read_text(&file.display().to_string()) else {
            continue;
        };
        add_file_symbols(out, &parse_quiet(&text, &file.display().to_string()));
    }
}

fn after_export(prefix: &str) -> bool {
    let line = idents::ltrim(prefix);
    let Some(rest) = line.strip_prefix("export") else {
        return false;
    };
    if !rest.is_empty() && !rest.chars().next().is_some_and(|c| c.is_whitespace()) {
        return false;
    }
    let rest = rest.trim_start();
    rest.is_empty() || rest.chars().all(idents::ident_char)
}

fn after_colon_type(prefix: &str) -> bool {
    let chars: Vec<char> = prefix.chars().collect();
    let mut i = skip_ident(&chars);
    while i > 0 && chars[i - 1].is_whitespace() {
        i -= 1;
    }
    i > 0 && chars[i - 1] == ':'
}

fn member_recv(prefix: &str) -> String {
    let chars: Vec<char> = prefix.chars().collect();
    let i = skip_ident(&chars);
    if i == 0 || chars[i - 1] != '.' {
        return String::new();
    }
    let end = i - 1;
    let mut start = end;
    while start > 0 && idents::ident_char(chars[start - 1]) {
        start -= 1;
    }
    chars[start..end].iter().collect()
}

fn skip_ident(chars: &[char]) -> usize {
    let mut i = chars.len();
    while i > 0 && idents::ident_char(chars[i - 1]) {
        i -= 1;
    }
    i
}

fn add_rows(out: &mut Vec<Item>, kind: &str, rows: &[(&str, &str)]) {
    for (label, detail) in rows {
        add(out, label, kind, detail);
    }
}

fn add(out: &mut Vec<Item>, label: &str, kind: &str, detail: &str) {
    if label.is_empty() {
        return;
    }
    out.push(Item {
        label: label.to_string(),
        kind: kind.to_string(),
        detail: detail.to_string(),
    });
}

fn unique(items: Vec<Item>) -> Vec<Item> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in items {
        if seen.insert(format!("{}:{}", item.kind, item.label)) {
            out.push(item);
        }
    }
    out
}
