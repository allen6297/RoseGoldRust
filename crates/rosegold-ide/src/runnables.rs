use rosegold_syntax::*;

pub struct Runnable {
    pub name: String,
    pub kind: String,
    pub line: u32,
    pub col: u32,
    pub runnable: bool,
    pub reason: String,
}

pub fn in_file(source: &str, path: &str) -> Vec<Runnable> {
    let (program, _) = parse_source(source, path);
    let mut out = Vec::new();
    collect_fns(&program.fns, "", &mut out);
    collect_mods(&program.mods, "", &mut out);
    out
}

fn collect_mods(mods: &[ModDecl], prefix: &str, out: &mut Vec<Runnable>) {
    for m in mods {
        let next = if prefix.is_empty() {
            m.name.clone()
        } else {
            format!("{prefix}.{}", m.name)
        };
        collect_fns(&m.fns, &next, out);
        collect_mods(&m.mods, &next, out);
    }
}

fn collect_fns(fns: &[FnDecl], prefix: &str, out: &mut Vec<Runnable>) {
    for func in fns {
        if func.name.is_empty() || func.generated {
            continue;
        }
        let name = if prefix.is_empty() {
            func.name.clone()
        } else {
            format!("{prefix}.{}", func.name)
        };
        let required = required_args(func);
        let mut runnable = true;
        let mut reason = String::new();
        if func.is_extern() {
            runnable = false;
            reason = "extern function".to_string();
        } else if func.is_abstract {
            runnable = false;
            reason = "abstract function".to_string();
        } else if required > 0 {
            runnable = false;
            reason = format!("takes {required} argument(s)");
        }
        let kind = if func.name == "main" && prefix.is_empty() {
            "main"
        } else if func.is_test {
            "test"
        } else {
            "function"
        };
        out.push(Runnable {
            name,
            kind: kind.to_string(),
            line: func.span.line,
            col: func.span.col,
            runnable,
            reason,
        });
    }
}

fn required_args(func: &FnDecl) -> usize {
    let mut n = 0usize;
    for i in 0..func.params.len() {
        let has_default = func
            .param_defaults
            .get(i)
            .and_then(|d| d.as_ref())
            .is_some();
        if !has_default {
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod unit {
    use super::in_file;

    #[test]
    fn lists_main_zero_arg_and_nested() {
        let found = in_file(
            "fn greet(): Int {\n    return 1;\n}\nfn add(a: Int, b: Int): Int {\n    return a + b;\n}\nmod util {\n    pub fn ping(): Int {\n        return 2;\n    }\n}\nfn main(): Int {\n    return 0;\n}\n",
            "t.rg",
        );
        let names: Vec<_> = found.iter().map(|f| f.name.as_str()).collect();
        assert!(names.contains(&"greet"), "{names:?}");
        assert!(names.contains(&"add"), "{names:?}");
        assert!(names.contains(&"util.ping"), "{names:?}");
        assert!(names.contains(&"main"), "{names:?}");
        let greet = found.iter().find(|f| f.name == "greet").unwrap();
        assert!(greet.runnable);
        assert_eq!(greet.kind, "function");
        let add = found.iter().find(|f| f.name == "add").unwrap();
        assert!(!add.runnable);
        let main = found.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(main.kind, "main");
        assert!(main.runnable);
    }

    #[test]
    fn default_args_are_runnable() {
        let found = in_file(
            "fn greet(name: String = \"world\"): Int {\n    return 0;\n}\n",
            "t.rg",
        );
        assert_eq!(found.len(), 1);
        assert!(found[0].runnable);
    }
}
