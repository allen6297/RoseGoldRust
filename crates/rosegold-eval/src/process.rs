#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
use std::collections::HashMap;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
use std::io::{Read, Write};
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
use std::process::{Command, Stdio};

use crate::value::Value;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
use crate::value::MapData;

pub fn run(program: &str, args: &[String], opts: Option<&Value>) -> Result<Value, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (program, args, opts);
        return Err("process.run is not available in the browser".to_string());
    }
    #[cfg(target_os = "ios")]
    {
        let _ = (program, args, opts);
        return Err("process.run is not available on iOS".to_string());
    }
    #[cfg(target_os = "android")]
    {
        let _ = (program, args, opts);
        return Err("process.run is not available on Android".to_string());
    }
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "ios"),
        not(target_os = "android")
    ))]
    {
        run_native(program, args, opts)
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
fn run_native(program: &str, args: &[String], opts: Option<&Value>) -> Result<Value, String> {
    if program.is_empty() {
        return Err("process.run program is empty".to_string());
    }
    let mut cmd = Command::new(program);
    cmd.args(args);
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut stdin_text = None;
    if let Some(opts) = opts {
        let Value::Map(map) = opts else {
            return Err("process.run_opts expects Map".to_string());
        };
        let map = map.borrow();
        if let Some(cwd) = map.fields.get("cwd") {
            let Value::String(path) = cwd else {
                return Err("process.run_opts cwd expects String".to_string());
            };
            if !path.is_empty() {
                cmd.current_dir(path);
            }
        }
        if let Some(env) = map.fields.get("env") {
            let Value::Map(env_map) = env else {
                return Err("process.run_opts env expects Map".to_string());
            };
            let env_map = env_map.borrow();
            let mut overlay = HashMap::new();
            for key in &env_map.order {
                let Some(val) = env_map.fields.get(key) else {
                    continue;
                };
                let Value::String(s) = val else {
                    return Err("process.run_opts env values expect String".to_string());
                };
                overlay.insert(key.clone(), s.clone());
            }
            for (k, v) in overlay {
                cmd.env(k, v);
            }
        }
        if let Some(stdin) = map.fields.get("stdin") {
            let Value::String(s) = stdin else {
                return Err("process.run_opts stdin expects String".to_string());
            };
            stdin_text = Some(s.clone());
        }
    }

    let mut child = cmd
        .spawn()
        .map_err(|err| format!("cannot run '{program}': {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        if let Some(text) = stdin_text {
            stdin
                .write_all(text.as_bytes())
                .map_err(|err| format!("cannot write stdin: {err}"))?;
        }
    }
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    if let Some(mut out) = child.stdout.take() {
        out.read_to_end(&mut stdout)
            .map_err(|err| format!("cannot read stdout: {err}"))?;
    }
    if let Some(mut err) = child.stderr.take() {
        err.read_to_end(&mut stderr)
            .map_err(|err| format!("cannot read stderr: {err}"))?;
    }
    let status = child
        .wait()
        .map_err(|err| format!("cannot wait for '{program}': {err}"))?;
    let code = status.code().unwrap_or(1) as i64;
    let mut data = MapData {
        order: vec!["code".into(), "stdout".into(), "stderr".into()],
        fields: HashMap::new(),
    };
    data.fields.insert("code".into(), Value::Int(code));
    data.fields.insert(
        "stdout".into(),
        Value::String(String::from_utf8_lossy(&stdout).into_owned()),
    );
    data.fields.insert(
        "stderr".into(),
        Value::String(String::from_utf8_lossy(&stderr).into_owned()),
    );
    Ok(Value::map(data))
}

pub fn string_args(value: &Value) -> Result<Vec<String>, String> {
    let Value::Array(items) = value else {
        return Err("process.run expects Array[String]".to_string());
    };
    let mut out = Vec::new();
    for item in items.borrow().iter() {
        let Value::String(s) = item else {
            return Err("process.run expects Array[String]".to_string());
        };
        out.push(s.clone());
    }
    Ok(out)
}
