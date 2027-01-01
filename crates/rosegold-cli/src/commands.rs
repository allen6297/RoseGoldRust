use std::fs;
use std::path::{Path, PathBuf};

use rosegold_check::{check_owned, check_source};
use rosegold_eval::{
    dump_ir, emit_llvm, godot_project_dir, install_godot_host, launch_godot_project, link_godot,
    link_native, link_native_live, link_native_target, open_godot, run_file_fn_live, run_file_live,
    Outcome,
};
use rosegold_syntax::Diagnostic;

use crate::format::{self, list_program_files, list_rg_files, Options};
use crate::project::{self, Project};
use crate::scaffold;
use crate::suite;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn execute(args: &[String], cwd: &Path, stdin: &str) -> i32 {
    if args.is_empty()
        || args.first().map(String::as_str) == Some("--help")
        || args.first().map(String::as_str) == Some("-h")
    {
        print_help();
        return 0;
    }
    let stripped;
    let args = match take_block_flag(args) {
        Ok(None) => args,
        Ok(Some(next)) => {
            stripped = next;
            &stripped
        }
        Err(message) => {
            eprintln!("{message}");
            return 2;
        }
    };
    let ui_stripped;
    let args = match take_ui_flag(args) {
        Ok(None) => args,
        Ok(Some(next)) => {
            ui_stripped = next;
            &ui_stripped
        }
        Err(message) => {
            eprintln!("{message}");
            return 2;
        }
    };
    let cmd = args[0].as_str();
    let rest = &args[1..];
    if is_command(cmd, "help") {
        print_help();
        return 0;
    }
    if is_command(cmd, "run") {
        return run_program(rest, cwd);
    }
    if cmd == "repl" || cmd == "--repl" {
        if !rest.is_empty() {
            eprintln!("Usage: repl");
            return 2;
        }
        return crate::repl::run_stdio();
    }
    if is_command(cmd, "check") {
        return check_program(rest, cwd, stdin);
    }
    if cmd == "md-blocks" || cmd == "--md-blocks" {
        return md_blocks_program(rest, cwd);
    }
    if is_command(cmd, "fmt") {
        return fmt_program(rest, cwd);
    }
    if is_command(cmd, "test") {
        return test_program(rest, cwd);
    }
    if is_command(cmd, "new") {
        return new_program(rest, cwd);
    }
    if cmd == "ide" {
        let mut input = std::io::Cursor::new(stdin.as_bytes());
        let mut output = std::io::stdout();
        rosegold_ide::serve(&mut input, &mut output);
        return 0;
    }
    if cmd == "lsp" {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout();
        rosegold_ide::serve_lsp(stdin.lock(), &mut stdout);
        return 0;
    }
    if cmd == "dap" {
        if !rest.is_empty() {
            eprintln!("Usage: dap");
            return 2;
        }
        return crate::dap::serve_stdio();
    }
    if is_command(cmd, "ir") {
        return ir_program(rest, cwd);
    }
    if is_command(cmd, "llvm") {
        return llvm_program(rest, cwd);
    }
    if is_command(cmd, "godot") {
        return godot_program(rest, cwd);
    }
    if is_command(cmd, "web") {
        return crate::web::web_program(rest, cwd);
    }
    if cmd == "mobile" {
        return crate::mobile::mobile_program(rest, cwd);
    }
    if is_command(cmd, "version") {
        println!("version : {VERSION}");
        return 0;
    }
    eprintln!("Unknown command: {cmd}");
    eprintln!(
        "Commands: check, run, repl, test, fmt, new, ide, lsp, dap, ir, llvm, godot, web, mobile, version, help"
    );
    2
}

fn ir_program(args: &[String], cwd: &Path) -> i32 {
    if args.len() > 1 {
        eprintln!("Usage: ir [file]");
        return 2;
    }
    let path = args.first().map(String::as_str).unwrap_or("");
    let file = match resolve_entry(path, cwd) {
        Err(err) => {
            eprintln!("{}", err.to_human());
            return 1;
        }
        Ok(file) => file,
    };
    let Some(file) = file else {
        eprintln!("Usage: ir [file]");
        return 2;
    };
    let source = match fs::read_to_string(&file) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    if let Err(err) =
        rosegold_syntax::markdown::require_program(&file.display().to_string(), &source)
    {
        eprintln!("{err}");
        return 1;
    }
    match dump_ir(&source, &file.display().to_string()) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    }
}

fn godot_program(args: &[String], cwd: &Path) -> i32 {
    let usage = "Usage: godot [file] [-o out] | godot --run [file]";
    let mut run = false;
    let mut out_arg = String::new();
    let mut path = String::new();
    let mut extra = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--run" {
            run = true;
        } else if a == "-o" {
            if i + 1 >= args.len() {
                eprintln!("{usage}");
                return 2;
            }
            i += 1;
            out_arg = args[i].clone();
        } else if path.is_empty() {
            path = a.to_string();
        } else if run {
            extra.push(a.to_string());
        } else {
            eprintln!("{usage}");
            return 2;
        }
        i += 1;
    }
    let file = match resolve_godot_entry(&path, cwd) {
        Err(err) => {
            eprintln!("{}", err.to_human());
            return 1;
        }
        Ok(file) => file,
    };
    let Some(file) = file else {
        eprintln!("{usage}");
        return 2;
    };
    let source = match fs::read_to_string(&file) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let file_name = file.display().to_string();
    let (program, diags) = rosegold_syntax::parse_source(&source, &file_name);
    if !diags.is_empty() {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return if diags.iter().any(is_error) { 1 } else { 0 };
    }
    let (checker, diags) = check_owned(program, &source, &file_name, true);
    if diags.iter().any(is_error) {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return 1;
    }
    let output = if !out_arg.is_empty() {
        Some(cwd.join(&out_arg))
    } else {
        let stem = file.file_name().and_then(|s| s.to_str()).unwrap_or("a");
        let stem = match stem.rfind('.') {
            Some(dot) if dot > 0 => &stem[..dot],
            _ => stem,
        };
        Some(cwd.join("build").join(stem))
    };
    let result = link_godot(&checker, output.as_deref(), cwd);
    if !result.ok {
        let message = result.message.trim();
        eprintln!(
            "{}",
            if message.is_empty() {
                "link failed"
            } else {
                message
            }
        );
        return if result.exit_code == 0 {
            1
        } else {
            result.exit_code
        };
    }
    print!("{}", result.stdout);
    let library = result.stdout.lines().next().unwrap_or("").trim();
    if library.is_empty() {
        eprintln!("link produced no library");
        return 1;
    }
    let host = if let Some(project) = godot_project_dir(&file) {
        match install_godot_host(&project.join("bin")) {
            Ok(path) => {
                let addon = project.join("addons").join("rosegold");
                if addon.join("plugin.cfg").is_file() {
                    if let Err(err) = install_godot_host(&addon.join("bin")) {
                        eprintln!("{err}");
                        return 1;
                    }
                }
                path
            }
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        }
    } else {
        match rosegold_eval::build_godot_host() {
            Ok(path) => path,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        }
    };
    println!("{}", host.display());
    if !run {
        return 0;
    }
    let launched = if let Some(project) = godot_project_dir(&file) {
        launch_godot_project(&project, &extra)
    } else {
        open_godot(&checker, &file, Path::new(library), &extra)
    };
    print!("{}", launched.stdout);
    if !launched.ok {
        let message = launched.message.trim();
        if !message.is_empty() {
            eprintln!("{message}");
        }
        return if launched.exit_code == 0 {
            1
        } else {
            launched.exit_code
        };
    }
    launched.exit_code
}

fn resolve_godot_entry(path: &str, cwd: &Path) -> Result<Option<PathBuf>, Diagnostic> {
    if !path.is_empty() {
        return resolve_entry(path, cwd);
    }
    let demo = cwd.join("godot").join("demo").join("player.rg");
    if demo.is_file() {
        return Ok(Some(demo));
    }
    let local = cwd.join("player.rg");
    if local.is_file() && cwd.join("project.godot").is_file() {
        return Ok(Some(local));
    }
    Ok(None)
}

fn llvm_program(args: &[String], cwd: &Path) -> i32 {
    let usage = "Usage: llvm [file] | llvm --link [file] [-o out] | llvm --run [file] [args...] | llvm --test [file] | llvm --test --run [file] | llvm --godot [file] [-o out] | llvm --target <triple> --link [file] [-o out]";
    let mut link = false;
    let mut run = false;
    let mut test = false;
    let mut godot = false;
    let mut out_arg = String::new();
    let mut target = String::new();
    let mut path = String::new();
    let mut extra = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--link" {
            link = true;
        } else if a == "--godot" {
            godot = true;
            link = true;
        } else if a == "--run" {
            run = true;
            link = true;
        } else if a == "--test" {
            test = true;
        } else if a == "--target" {
            if i + 1 >= args.len() {
                eprintln!("{usage}");
                return 2;
            }
            i += 1;
            target = args[i].clone();
            link = true;
        } else if a == "-o" {
            if i + 1 >= args.len() {
                eprintln!("{usage}");
                return 2;
            }
            i += 1;
            out_arg = args[i].clone();
        } else if path.is_empty() {
            path = a.to_string();
        } else if run {
            extra.push(a.to_string());
        } else {
            eprintln!("{usage}");
            return 2;
        }
        i += 1;
    }
    let file = match resolve_entry(&path, cwd) {
        Err(err) => {
            eprintln!("{}", err.to_human());
            return 1;
        }
        Ok(file) => file,
    };
    let Some(file) = file else {
        eprintln!("{usage}");
        return 2;
    };
    if godot && test {
        eprintln!("{usage}");
        return 2;
    }
    let source = match fs::read_to_string(&file) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let file_name = file.display().to_string();
    if let Err(err) = rosegold_syntax::markdown::require_program(&file_name, &source) {
        eprintln!("{err}");
        return 1;
    }
    let (program, diags) = rosegold_syntax::parse_source(&source, &file_name);
    if !diags.is_empty() {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return if diags.iter().any(is_error) { 1 } else { 0 };
    }
    let (checker, diags) = check_owned(program, &source, &file_name, godot);
    if diags.iter().any(is_error) {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return 1;
    }
    if test && !checker.program.fns.iter().any(|f| f.is_test) {
        eprintln!("no @test functions");
        return 0;
    }
    if !link {
        print!("{}", emit_llvm(&checker, test));
        return 0;
    }
    let output = if !out_arg.is_empty() {
        Some(cwd.join(&out_arg))
    } else if run && !godot {
        None
    } else {
        let stem = file.file_name().and_then(|s| s.to_str()).unwrap_or("a");
        let stem = match stem.rfind('.') {
            Some(dot) if dot > 0 => &stem[..dot],
            _ => stem,
        };
        Some(cwd.join("build").join(stem))
    };
    let mut argv = Vec::new();
    argv.push(file_name);
    argv.extend(extra.iter().cloned());
    let target_opt = if target.is_empty() {
        None
    } else {
        Some(target.as_str())
    };
    let result = if godot {
        link_godot(&checker, output.as_deref(), cwd)
    } else if target_opt.is_some() {
        link_native_target(
            &checker,
            test,
            output.as_deref(),
            run,
            &argv,
            cwd,
            false,
            target_opt,
        )
    } else if run && !test {
        link_native_live(&checker, test, output.as_deref(), run, &argv, cwd, false)
    } else {
        link_native(&checker, test, output.as_deref(), run, &argv, cwd, false)
    };
    if godot && run {
        if !result.ok {
            let message = result.message.trim();
            eprintln!(
                "{}",
                if message.is_empty() {
                    "link failed"
                } else {
                    message
                }
            );
            return if result.exit_code == 0 {
                1
            } else {
                result.exit_code
            };
        }
        print!("{}", result.stdout);
        let library = result.stdout.lines().next().unwrap_or("").trim();
        if library.is_empty() {
            eprintln!("link produced no library");
            return 1;
        }
        let launched = open_godot(&checker, &file, Path::new(library), &extra);
        print!("{}", launched.stdout);
        if !launched.ok {
            let message = launched.message.trim();
            if !message.is_empty() {
                eprintln!("{message}");
            }
            return if launched.exit_code == 0 {
                1
            } else {
                launched.exit_code
            };
        }
        if !launched.stdout.is_empty()
            && !launched.stdout.ends_with('\n')
            && launched.exit_code != 0
        {
            println!();
        }
        return launched.exit_code;
    }
    if !run {
        if !result.ok {
            let message = result.message.trim();
            eprintln!(
                "{}",
                if message.is_empty() {
                    "link failed"
                } else {
                    message
                }
            );
            return if result.exit_code == 0 {
                1
            } else {
                result.exit_code
            };
        }
        print!("{}", result.stdout);
        return 0;
    }
    if !run || test {
        print!("{}", result.stdout);
    }
    if !result.ok
        && !result.message.is_empty()
        && (result.stdout.is_empty() || !result.stdout.contains(&result.message))
    {
        eprintln!("{}", result.message.trim());
    }
    if !result.stdout.is_empty() && !result.stdout.ends_with('\n') && result.exit_code != 0 {
        println!();
    }
    result.exit_code
}

pub fn fmt_program(args: &[String], cwd: &Path) -> i32 {
    let mut write = false;
    let mut check_only = false;
    let mut opts = Options::default();
    let mut path = String::new();
    for a in args {
        if a == "--write" || a == "-w" {
            write = true;
        } else if a == "--check" {
            check_only = true;
        } else if a == "--compact" {
            opts.blank_between_items = false;
        } else if a == "--no-comments" {
            opts.keep_comments = false;
        } else if path.is_empty() {
            path = a.clone();
        }
    }
    let file = match resolve_entry(&path, cwd) {
        Err(err) => {
            eprintln!("{}", err.to_human());
            return 1;
        }
        Ok(file) => file,
    };
    if file.is_none() && !path.is_empty() {
        let target = project::resolve(cwd, Path::new(&path));
        if target.is_dir() {
            return fmt_directory(&target, &opts, write, check_only);
        }
    }
    let Some(file) = file else {
        if path.is_empty() {
            eprintln!("Usage: fmt [--write|-w] [--check] [--compact] [--no-comments] [file|dir]");
        } else {
            eprintln!("cannot open {path}");
        }
        return 2;
    };
    fmt_file(&file, &opts, write, check_only)
}

fn fmt_directory(dir: &Path, opts: &Options, write: bool, check_only: bool) -> i32 {
    let files = list_rg_files(dir);
    let mut code = 0;
    for file in files {
        let next = fmt_file(&file, opts, write, check_only);
        if next > code {
            code = next;
        }
    }
    code
}

fn normalize_newlines(source: &str) -> String {
    source.replace("\r\n", "\n").replace('\r', "\n")
}

fn with_original_newlines(formatted: &str, original: &str) -> String {
    if original.contains("\r\n") {
        formatted.replace('\n', "\r\n")
    } else {
        formatted.to_string()
    }
}

fn fmt_file(file: &Path, opts: &Options, write: bool, check_only: bool) -> i32 {
    let original = match fs::read_to_string(file) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("cannot open {}", file.display());
            return 2;
        }
    };
    let normalized = normalize_newlines(&original);
    let path = file.display().to_string();
    let fmt = if rosegold_syntax::is_markdown_path(&path) {
        rosegold_syntax::markdown::format_markdown(&normalized, &path, opts)
    } else {
        format::format_source(&normalized, &path, opts)
    };
    if !fmt.ok {
        eprintln!("{}: {}", file.display(), fmt.message);
        return if fmt.exit_code != 0 { fmt.exit_code } else { 1 };
    }
    if check_only {
        if fmt.out != normalized {
            eprintln!("{} needs formatting", file.display());
            return 1;
        }
        return 0;
    }
    let written = with_original_newlines(&fmt.out, &original);
    if write {
        if written != original && fs::write(file, &written).is_err() {
            eprintln!("cannot write {}", file.display());
            return 2;
        }
        return 0;
    }
    print!("{}", written);
    0
}

fn run_program(args: &[String], cwd: &Path) -> i32 {
    let mut fn_name = String::new();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--fn" {
            if i + 1 >= args.len() || args[i + 1].starts_with('-') {
                eprintln!("Usage: run [--fn name] [file] [args...]");
                return 2;
            }
            if !fn_name.is_empty() {
                eprintln!("Usage: run [--fn name] [file] [args...]");
                return 2;
            }
            fn_name = args[i + 1].clone();
            i += 2;
            continue;
        }
        if let Some(name) = arg.strip_prefix("--fn=") {
            if name.is_empty() || !fn_name.is_empty() {
                eprintln!("Usage: run [--fn name] [file] [args...]");
                return 2;
            }
            fn_name = name.to_string();
            i += 1;
            continue;
        }
        rest.push(args[i].clone());
        i += 1;
    }
    let path = if rest.is_empty() {
        ""
    } else {
        rest[0].as_str()
    };
    let file = match resolve_entry(path, cwd) {
        Err(err) => {
            eprintln!("{}", err.to_human());
            return 1;
        }
        Ok(Some(file)) => file,
        Ok(None) => {
            eprintln!("Usage: run [--fn name] [file] [args...]");
            return 2;
        }
    };
    let argv = if !rest.is_empty() && is_project_name(&rest[0]) {
        let mut argv = vec![file.display().to_string()];
        argv.extend(rest.iter().skip(1).cloned());
        argv
    } else if rest.is_empty() {
        vec![file.display().to_string()]
    } else {
        rest
    };
    let result = if fn_name.is_empty() {
        run_file_live(&file, &argv)
    } else {
        run_file_fn_live(&file, &argv, &fn_name)
    };
    print_run_live(&result);
    exit_of(&result)
}

fn check_program(args: &[String], cwd: &Path, stdin: &str) -> i32 {
    let mut json = false;
    let mut from_stdin = false;
    let mut path = String::new();
    for a in args {
        if a == "--json" || a == "-j" {
            json = true;
        } else if a == "--stdin" {
            from_stdin = true;
        } else if path.is_empty() {
            path = a.clone();
        }
    }
    let file = if from_stdin {
        None
    } else {
        match resolve_entry(&path, cwd) {
            Err(err) => {
                if json {
                    print!("{}", diagnostics_json(&[err]));
                } else {
                    eprintln!("{}", err.to_human());
                }
                return 1;
            }
            Ok(file) => file,
        }
    };
    if !from_stdin && file.is_none() && path.is_empty() {
        eprintln!("Usage: check [--json] [--stdin] [file|dir]");
        return 2;
    }
    let mut dir = None;
    if !from_stdin && file.is_none() && !path.is_empty() {
        let target = project::resolve(cwd, Path::new(&path));
        if target.is_dir() {
            dir = Some(target);
        }
    }
    if !from_stdin && file.is_none() && dir.is_none() {
        eprintln!("cannot open {path}");
        return 2;
    }
    let diags = if from_stdin {
        if path.is_empty() {
            eprintln!("Usage: check [--json] [--stdin] <file>");
            return 2;
        }
        {
            if let Err(err) = rosegold_syntax::markdown::require_program(&path, stdin) {
                let diag = Diagnostic::new(path.clone(), 1, 1, "error", err, "error");
                if json {
                    print!("{}", diagnostics_json(&[diag]));
                } else {
                    eprintln!("{}", diag.to_human());
                }
                return 1;
            }
            check_source(stdin, &path)
        }
    } else if let Some(dir) = dir {
        check_directory(&dir)
    } else {
        let file = file.unwrap();
        match fs::read_to_string(&file) {
            Ok(source) => {
                let path = file.display().to_string();
                if let Err(err) = rosegold_syntax::markdown::require_program(&path, &source) {
                    let diag = Diagnostic::new(path, 1, 1, "error", err, "error");
                    if json {
                        print!("{}", diagnostics_json(&[diag]));
                    } else {
                        eprintln!("{}", diag.to_human());
                    }
                    return 1;
                }
                check_source(&source, &file.display().to_string())
            }
            Err(_) => {
                eprintln!("cannot open {}", file.display());
                return 2;
            }
        }
    };
    if json {
        print!("{}", diagnostics_json(&diags));
    } else {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
    }
    if diags.iter().any(is_error) {
        1
    } else {
        0
    }
}

fn check_directory(dir: &Path) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for file in list_program_files(dir) {
        match fs::read_to_string(&file) {
            Ok(source) => diags.extend(check_source(&source, &file.display().to_string())),
            Err(err) => diags.push(Diagnostic::new(
                file.display().to_string(),
                1,
                1,
                "error",
                err.to_string(),
                "error",
            )),
        }
    }
    diags
}

fn test_program(args: &[String], cwd: &Path) -> i32 {
    let mut native = false;
    let mut json = false;
    let mut filter = String::new();
    let mut path_arg = String::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--native" {
            native = true;
        } else if a == "--json" || a == "-j" {
            json = true;
        } else if a == "--filter" {
            i += 1;
            if i >= args.len() {
                eprintln!("Usage: test [--native] [--json] [--filter name] [file|dir]");
                return 2;
            }
            filter = args[i].clone();
        } else if let Some(value) = a.strip_prefix("--filter=") {
            filter = value.to_string();
        } else if path_arg.is_empty() {
            path_arg = a.to_string();
        } else {
            eprintln!("Usage: test [--native] [--json] [--filter name] [file|dir]");
            return 2;
        }
        i += 1;
    }
    if json || !filter.is_empty() {
        return test_program_report(cwd, &path_arg, native, json, &filter);
    }
    let result = if path_arg.is_empty() {
        let manifest = cwd.join(rosegold_check::PROJECT_FILE);
        if manifest.is_file() {
            match project::load(&manifest) {
                Ok(project) => suite::test_project(&project, native),
                Err(err) => fail_outcome(&err.to_human()),
            }
        } else {
            suite::test_language(cwd, native)
        }
    } else {
        let target = project::resolve(cwd, Path::new(&path_arg));
        if !target.exists() {
            eprintln!("cannot open {path_arg}");
            return 2;
        }
        suite::test_path(&target, native, cwd)
    };
    print_run(&result);
    exit_of(&result)
}

fn test_program_report(cwd: &Path, path_arg: &str, native: bool, json: bool, filter: &str) -> i32 {
    let files = match test_files(cwd, path_arg) {
        Ok(files) => files,
        Err(err) => {
            eprintln!("{err}");
            return 2;
        }
    };
    let mut cases = Vec::new();
    for file in files {
        match rosegold_eval::test_cases(&file, filter) {
            Ok(found) => cases.extend(found),
            Err(err) => cases.push(rosegold_eval::TestCase {
                name: file
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("test")
                    .to_string(),
                file: file.display().to_string(),
                line: 1,
                ok: false,
                message: err,
            }),
        }
    }
    if native {
        // Native execution stays on the existing text path; JSON reports the interpreter results.
    }
    let failed = cases.iter().filter(|c| !c.ok).count();
    let passed = cases.len() - failed;
    if json {
        print!("{}", test_cases_json(passed, failed, &cases));
    } else {
        for case in &cases {
            if case.ok {
                println!("ok {}", case.name);
            } else {
                println!(
                    "FAIL {}:{}:{}: {}",
                    case.file, case.line, case.name, case.message
                );
            }
        }
        println!("{passed}/{} tests passed", cases.len());
    }
    if failed == 0 && !cases.is_empty() {
        0
    } else if cases.is_empty() {
        eprintln!("no tests matched");
        1
    } else {
        1
    }
}

fn test_files(cwd: &Path, path_arg: &str) -> Result<Vec<PathBuf>, String> {
    let target = if path_arg.is_empty() {
        let manifest = cwd.join(rosegold_check::PROJECT_FILE);
        if manifest.is_file() {
            match project::load(&manifest) {
                Ok(project) => project.test_target(),
                Err(err) => return Err(err.to_human()),
            }
        } else {
            cwd.to_path_buf()
        }
    } else {
        project::resolve(cwd, Path::new(path_arg))
    };
    if target.is_file() {
        return Ok(vec![target]);
    }
    if !target.is_dir() {
        return Err(format!("cannot open {}", target.display()));
    }
    let mut files = list_program_files(&target);
    files.retain(|file| {
        let Ok(source) = fs::read_to_string(file) else {
            return false;
        };
        let shown = file.display().to_string();
        rosegold_syntax::analysis_source(&shown, &source).contains("@test")
    });
    Ok(files)
}

fn test_cases_json(passed: usize, failed: usize, cases: &[rosegold_eval::TestCase]) -> String {
    let mut ss = String::from("{\n");
    ss.push_str(&format!(
        "  \"ok\": {},\n",
        if failed == 0 { "true" } else { "false" }
    ));
    ss.push_str(&format!("  \"passed\": {passed},\n"));
    ss.push_str(&format!("  \"failed\": {failed},\n"));
    ss.push_str("  \"tests\": [\n");
    for (i, case) in cases.iter().enumerate() {
        if i > 0 {
            ss.push_str(",\n");
        }
        ss.push_str("    {\n");
        ss.push_str(&format!(
            "      \"name\": \"{}\",\n",
            json_escape(&case.name)
        ));
        ss.push_str(&format!(
            "      \"file\": \"{}\",\n",
            json_escape(&case.file)
        ));
        ss.push_str(&format!("      \"line\": {},\n", case.line));
        ss.push_str(&format!(
            "      \"ok\": {},\n",
            if case.ok { "true" } else { "false" }
        ));
        ss.push_str(&format!(
            "      \"message\": \"{}\"\n",
            json_escape(&case.message)
        ));
        ss.push_str("    }");
    }
    ss.push_str("\n  ]\n}\n");
    ss
}

fn new_program(args: &[String], cwd: &Path) -> i32 {
    if args.first().map(String::as_str) == Some("module") {
        if args.len() != 2 {
            eprintln!("Usage: new module <name>");
            return 2;
        }
        return print_scaffold(scaffold::add_module(cwd, &args[1]));
    }
    if args.len() > 1 {
        eprintln!("Usage: new [dir]");
        return 2;
    }
    let dir = if args.is_empty() {
        cwd.to_path_buf()
    } else {
        project::resolve(cwd, Path::new(&args[0]))
    };
    print_scaffold(scaffold::create(&dir))
}

fn print_scaffold(result: scaffold::ScaffoldResult) -> i32 {
    if !result.message.is_empty() {
        if result.ok {
            println!("{}", result.message);
        } else {
            eprintln!("{}", result.message);
        }
    }
    result.exit_code
}

fn resolve_entry(path: &str, cwd: &Path) -> Result<Option<PathBuf>, Diagnostic> {
    if !path.is_empty() {
        let file = project::resolve(cwd, Path::new(path));
        if file.is_file() && project::is_project_file(&file) {
            let project = project::load(&file)?;
            if !project.entry_file.is_file() {
                return Err(missing_entry(&project));
            }
            return Ok(Some(project.entry_file));
        }
        if file.is_file() {
            return Ok(Some(file));
        }
        return Ok(None);
    }
    let Some(manifest) = project::locate(cwd) else {
        return Ok(None);
    };
    let project = project::load(&manifest)?;
    if !project.entry_file.is_file() {
        return Err(missing_entry(&project));
    }
    Ok(Some(project.entry_file))
}

fn missing_entry(project: &Project) -> Diagnostic {
    Diagnostic::new(
        project.file.display().to_string(),
        1,
        1,
        "error",
        format!("entry '{}' not found", project.entry),
        "error",
    )
}

fn take_ui_flag(args: &[String]) -> Result<Option<Vec<String>>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut seen = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--" {
            out.extend(args[i..].iter().cloned());
            break;
        }
        if arg == "--ui" {
            if i + 1 >= args.len() {
                return Err("Usage: --ui name".to_string());
            }
            let name = args[i + 1].trim();
            if name.is_empty() {
                return Err("Usage: --ui name".to_string());
            }
            std::env::set_var("RG_UI_BACKEND", name);
            seen = true;
            i += 2;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--ui=") {
            let name = value.trim();
            if name.is_empty() {
                return Err("Usage: --ui name".to_string());
            }
            std::env::set_var("RG_UI_BACKEND", name);
            seen = true;
            i += 1;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    if seen {
        Ok(Some(out))
    } else {
        Ok(None)
    }
}

fn take_block_flag(args: &[String]) -> Result<Option<Vec<String>>, String> {
    let mut only = None;
    let mut out = Vec::new();
    let mut i = 0;
    let mut seen = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--" {
            out.extend(args[i..].iter().cloned());
            break;
        }
        if arg == "--block" {
            if i + 1 >= args.len() {
                return Err("Usage: --block n".to_string());
            }
            let index = args[i + 1]
                .parse::<usize>()
                .map_err(|_| format!("invalid --block {}", args[i + 1]))?;
            only = Some(index);
            seen = true;
            i += 2;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--block=") {
            let index = value
                .parse::<usize>()
                .map_err(|_| format!("invalid --block {value}"))?;
            only = Some(index);
            seen = true;
            i += 1;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    rosegold_syntax::markdown::set_only_block(only);
    if seen {
        Ok(Some(out))
    } else {
        Ok(None)
    }
}

fn md_blocks_program(args: &[String], cwd: &Path) -> i32 {
    let mut json = false;
    let mut path = String::new();
    for arg in args {
        if arg == "--json" || arg == "-j" {
            json = true;
        } else if path.is_empty() {
            path = arg.clone();
        } else {
            eprintln!("Usage: md-blocks [--json] <file.md>");
            return 2;
        }
    }
    if path.is_empty() {
        eprintln!("Usage: md-blocks [--json] <file.md>");
        return 2;
    }
    let file = project::resolve(cwd, Path::new(&path));
    let source = match fs::read_to_string(&file) {
        Ok(source) => source,
        Err(_) => {
            eprintln!("cannot open {}", file.display());
            return 2;
        }
    };
    if !rosegold_syntax::is_markdown_path(&file.display().to_string()) {
        eprintln!("{} is not a Markdown file", file.display());
        return 2;
    }
    let found = rosegold_syntax::markdown::blocks(&source);
    if json {
        println!("{}", rosegold_syntax::markdown::blocks_json(&source));
    } else {
        for block in &found {
            println!(
                "{} {} {}-{}",
                block.index, block.tag, block.start_line, block.end_line
            );
        }
    }
    0
}

fn is_project_name(name: &str) -> bool {
    Path::new(name).file_name().and_then(|n| n.to_str()) == Some(rosegold_check::PROJECT_FILE)
}

fn print_run_live(result: &Outcome) {
    if result.message.is_empty() {
        return;
    }
    if !result.ok {
        eprintln!("{}", result.message);
    } else if result.out.is_empty() {
        eprintln!("{}", result.message);
    }
}

fn print_run(result: &Outcome) {
    print!("{}", result.out);
    if result.message.is_empty() {
        return;
    }
    if !result.ok && !result.out.contains(&result.message) {
        eprintln!("{}", result.message);
    } else if result.ok && result.out.is_empty() {
        eprintln!("{}", result.message);
    }
}

fn exit_of(result: &Outcome) -> i32 {
    if !result.ok && result.exit_code == 0 {
        1
    } else {
        result.exit_code
    }
}

fn fail_outcome(message: &str) -> Outcome {
    Outcome {
        ok: false,
        out: String::new(),
        message: message.to_string(),
        exit_code: 1,
    }
}

fn is_error(d: &Diagnostic) -> bool {
    let s = d.severity.to_ascii_lowercase();
    !matches!(
        s.as_str(),
        "warning" | "warn" | "info" | "information" | "hint"
    )
}

fn diagnostics_json(diags: &[Diagnostic]) -> String {
    if diags.is_empty() {
        return "[]\n".to_string();
    }
    let mut ss = String::from("[\n");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            ss.push_str(",\n");
        }
        ss.push_str("  {\n");
        ss.push_str("    \"file\": \"");
        ss.push_str(&json_escape(&d.file));
        ss.push_str("\",\n");
        ss.push_str("    \"line\": ");
        ss.push_str(&d.line.to_string());
        ss.push_str(",\n");
        ss.push_str("    \"col\": ");
        ss.push_str(&d.col.to_string());
        ss.push_str(",\n");
        ss.push_str("    \"severity\": \"");
        ss.push_str(&json_escape(&d.severity));
        ss.push_str("\",\n");
        ss.push_str("    \"message\": \"");
        ss.push_str(&json_escape(&d.message));
        ss.push_str("\"\n");
        ss.push_str("  }");
    }
    ss.push_str("\n]\n");
    ss
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = std::fmt::Write::write_fmt(&mut out, format_args!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn print_help() {
    println!("Commands:");
    print_aliases("help");
    print_aliases("run");
    println!("      run [--fn name] [--block n] [--ui name] [file] [args...]");
    println!("      run --fn name   call one zero-argument function instead of main");
    println!("  repl");
    println!("      repl    interactive session; :help lists meta-commands");
    print_aliases("check");
    println!("      check [--json] [--stdin] [--block n] [file|dir]");
    println!("      check --stdin <file>   read source from stdin; <file> is the reported path");
    println!("  md-blocks [--json] <file.md>");
    println!("      md-blocks    list ```rg and ```rosegold fences; --block n is 0-based");
    print_aliases("fmt");
    println!("      fmt [--write|-w] [--check] [--compact] [--no-comments] [file|dir]");
    print_aliases("test");
    println!("      test [--native] [--json] [--filter name] [file|dir]");
    print_aliases("new");
    println!("      new [dir]");
    println!("      new module <name>");
    println!("  ide");
    println!("      ide    JSON language service on stdin (one request per line)");
    println!("  lsp");
    println!("      lsp    Language Server Protocol on stdin/stdout");
    println!("  dap");
    println!("      dap    Debug Adapter Protocol on stdin/stdout");
    print_aliases("ir");
    println!("      ir [file]");
    print_aliases("llvm");
    println!("      llvm [file]");
    println!("      llvm --link [file] [-o out]");
    println!("      llvm --run [--block n] [file] [args...]");
    println!("      llvm --test [file]");
    println!("      llvm --test --run [file]");
    println!("      llvm --godot [file] [-o out]");
    println!("      llvm --godot --run [file] [-o out]");
    println!("      llvm --target <triple> --link [file] [-o out]");
    print_aliases("godot");
    println!("      godot [file] [-o out]");
    println!("      godot --run [file]");
    print_aliases("web");
    println!("      web [file] [-o out.html] [--serve]");
    println!("  mobile");
    println!("      mobile new <name> [--ios] [--android]");
    println!("      mobile build [--ios] [--android] [dir]");
    print_aliases("version");
    println!("      version");
}

fn print_aliases(name: &str) {
    let letter = &name[..1];
    println!("  {name} : {letter}, -{letter}, --{letter}");
}

fn is_command(actual: &str, name: &str) -> bool {
    let letter = &name[..1];
    actual == name
        || actual == letter
        || actual == format!("-{letter}")
        || actual == format!("--{letter}")
}
