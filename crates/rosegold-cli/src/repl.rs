use std::io::{self, BufRead, IsTerminal, Write};

use rosegold_eval::Repl;
use rosegold_syntax::repl_incomplete;

const PROMPT: &str = "rg> ";
const CONTINUE: &str = "... ";

pub fn run_stdio() -> i32 {
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    run_loop(&mut input, &mut stdout, &mut stderr, interactive)
}

pub fn run_loop<R: BufRead, W: Write, E: Write>(
    input: &mut R,
    stdout: &mut W,
    stderr: &mut E,
    interactive: bool,
) -> i32 {
    let mut session = Repl::from_cwd();
    if interactive {
        let _ = writeln!(stdout, "RoseGold REPL. Type :help for commands.");
        let _ = stdout.flush();
    }
    let mut pending = String::new();
    loop {
        if interactive {
            let prompt = if pending.is_empty() { PROMPT } else { CONTINUE };
            let _ = write!(stdout, "{prompt}");
            let _ = stdout.flush();
        }
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) => {
                if !pending.trim().is_empty() {
                    let _ = writeln!(stderr, "incomplete input");
                }
                return 0;
            }
            Ok(_) => {}
            Err(err) => {
                let _ = writeln!(stderr, "{err}");
                return 1;
            }
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if pending.is_empty() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with(':') {
                if handle_meta(trimmed, &mut session, stdout, stderr) {
                    return 0;
                }
                continue;
            }
        }
        if !pending.is_empty() {
            pending.push('\n');
        }
        pending.push_str(line);
        if repl_incomplete(&pending) {
            continue;
        }
        let source = std::mem::take(&mut pending);
        let outcome = session.eval(&source);
        if !outcome.stdout.is_empty() {
            let _ = write!(stdout, "{}", outcome.stdout);
            let _ = stdout.flush();
        }
        if !outcome.error.is_empty() {
            let _ = writeln!(stderr, "{}", outcome.error);
            let _ = stderr.flush();
        }
    }
}

fn handle_meta<W: Write, E: Write>(
    line: &str,
    session: &mut Repl,
    stdout: &mut W,
    stderr: &mut E,
) -> bool {
    let mut parts = line.splitn(2, char::is_whitespace);
    let cmd = parts.next().unwrap_or("");
    let arg = parts.next().unwrap_or("").trim();
    match cmd {
        ":help" => {
            let _ = writeln!(
                stdout,
                "Commands:\n  :help          show this help\n  :reset         clear session state\n  :type <expr>   show the inferred type of an expression\n  :quit, :exit   leave the REPL"
            );
            let _ = stdout.flush();
            false
        }
        ":reset" => {
            session.reset();
            let _ = writeln!(stdout, "session reset");
            let _ = stdout.flush();
            false
        }
        ":type" => {
            if arg.is_empty() {
                let _ = writeln!(stderr, "Usage: :type <expr>");
                let _ = stderr.flush();
                return false;
            }
            let outcome = session.type_of(arg);
            if !outcome.stdout.is_empty() {
                let _ = write!(stdout, "{}", outcome.stdout);
                let _ = stdout.flush();
            }
            if !outcome.error.is_empty() {
                let _ = writeln!(stderr, "{}", outcome.error);
                let _ = stderr.flush();
            }
            false
        }
        ":quit" | ":exit" => true,
        other => {
            let _ = writeln!(stderr, "unknown command {other}. Type :help for commands.");
            let _ = stderr.flush();
            false
        }
    }
}
