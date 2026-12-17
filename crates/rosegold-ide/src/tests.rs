use rosegold_syntax::*;

pub struct TestFn {
    pub name: String,
    pub line: u32,
    pub col: u32,
}

pub fn in_file(source: &str, path: &str) -> Vec<TestFn> {
    let (program, _) = parse_source(source, path);
    let mut out = Vec::new();
    collect_program(&program, &mut out);
    out
}

fn collect_program(program: &Program, out: &mut Vec<TestFn>) {
    collect_fns(&program.fns, out);
    collect_structs(&program.structs, out);
    collect_classes(&program.classes, out);
    collect_impls(&program.impls, out);
    collect_mods(&program.mods, out);
}

fn collect_mods(mods: &[ModDecl], out: &mut Vec<TestFn>) {
    for m in mods {
        collect_fns(&m.fns, out);
        collect_structs(&m.structs, out);
        collect_classes(&m.classes, out);
        collect_impls(&m.impls, out);
        collect_mods(&m.mods, out);
    }
}

fn collect_structs(structs: &[StructDecl], out: &mut Vec<TestFn>) {
    for s in structs {
        collect_fns(&s.methods, out);
    }
}

fn collect_classes(classes: &[ClassDecl], out: &mut Vec<TestFn>) {
    for c in classes {
        collect_fns(&c.methods, out);
        for nested in &c.trait_impls {
            collect_fns(&nested.methods, out);
        }
        collect_classes(&c.classes, out);
    }
}

fn collect_impls(impls: &[ImplDecl], out: &mut Vec<TestFn>) {
    for decl in impls {
        collect_fns(&decl.methods, out);
    }
}

fn collect_fns(fns: &[FnDecl], out: &mut Vec<TestFn>) {
    for func in fns {
        if !func.is_test || func.name.is_empty() {
            continue;
        }
        out.push(TestFn {
            name: func.name.clone(),
            line: func.span.line,
            col: func.span.col,
        });
    }
}

#[cfg(test)]
mod unit {
    use super::in_file;

    #[test]
    fn finds_test_functions() {
        let tests = in_file(
            "@test\nfn add() {\n    assert(1 == 1);\n}\nfn main(): Int {\n    return 0;\n}\n",
            "tests.rg",
        );
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].name, "add");
        assert_eq!(tests[0].line, 2);
    }

    #[test]
    fn skips_comments_and_plain_functions() {
        let tests = in_file(
            "/#\n  @test\n  fn fake() {}\n#/\nfn helper(): Int {\n    return 0;\n}\n",
            "tests.rg",
        );
        assert!(tests.is_empty(), "{:?}", tests.iter().map(|t| &t.name).collect::<Vec<_>>());
    }
}
