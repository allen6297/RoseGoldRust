use std::sync::{Mutex, MutexGuard, OnceLock};

use rosegold_eval::run_source;

fn env_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|err| err.into_inner())
}

fn desktop_present() -> bool {
    if std::env::var("RG_UI_HEADLESS")
        .ok()
        .is_some_and(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
    {
        return false;
    }
    if cfg!(windows) || cfg!(target_os = "macos") {
        return true;
    }
    std::env::var("DISPLAY").ok().is_some_and(|v| !v.is_empty())
}

#[test]
fn hidden_window_widget_state_without_display() {
    let _guard = env_lock();
    let result = run_source(
        r#"
import ui;
fn main(): Int {
    var w = try ui.open_hidden("rg-hidden", 160, 100);
    checks.that(w.alive());
    checks.eq(w.width, 160);
    checks.eq(w.height, 100);
    w.click_at(20, 24);
    w.key_at(13, "");
    w.set_title("hidden-title");
    checks.eq_string(w.title, "hidden-title");
    w.close();
    checks.eq(ui.count(), 0);
    print(ui.platform());
    return 0;
}
"#,
        "hidden.rg",
        &["hidden.rg".to_string()],
    );
    assert!(result.ok && result.exit_code == 0, "{}", result.message);
    assert!(
        result.out.contains("linux")
            || result.out.contains("windows")
            || result.out.contains("macos"),
        "{}",
        result.out
    );
}

#[test]
fn visible_window_needs_a_desktop() {
    let _guard = env_lock();
    let result = run_source(
        r#"
import ui;
fn main(): Int {
    var w = try ui.open("rg-visible", 120, 80);
    checks.that(w.alive());
    w.close();
    checks.eq(ui.count(), 0);
    return 0;
}
"#,
        "visible.rg",
        &["visible.rg".to_string()],
    );
    if desktop_present() {
        if cfg!(target_os = "macos")
            && !result.ok
            && result.message.contains("cannot create window")
        {
            // AppKit windows must be created on the process main thread.
            // `cargo test` runs this case on a worker thread.
            return;
        }
        assert!(result.ok && result.exit_code == 0, "{}", result.message);
    } else {
        assert!(
            result.message.contains("cannot create window"),
            "{}",
            result.message
        );
    }
}

#[test]
fn forced_headless_refuses_visible_windows() {
    let _guard = env_lock();
    let previous = std::env::var("RG_UI_HEADLESS").ok();
    std::env::set_var("RG_UI_HEADLESS", "1");
    let visible = run_source(
        r#"
import ui;
fn main(): Int {
    var w = try ui.open("rg-headless", 80, 60);
    w.close();
    return 0;
}
"#,
        "headless.rg",
        &["headless.rg".to_string()],
    );
    let hidden = run_source(
        r#"
import ui;
fn main(): Int {
    print(ui.backend());
    var w = try ui.open_hidden("rg-headless-hidden", 80, 60);
    checks.that(w.alive());
    w.close();
    return 0;
}
"#,
        "headless_hidden.rg",
        &["headless_hidden.rg".to_string()],
    );
    match previous {
        Some(value) => std::env::set_var("RG_UI_HEADLESS", value),
        None => std::env::remove_var("RG_UI_HEADLESS"),
    }
    assert!(
        visible.message.contains("cannot create window"),
        "{}",
        visible.message
    );
    assert!(hidden.ok && hidden.exit_code == 0, "{}", hidden.message);
    assert!(hidden.out.contains("none"), "{}", hidden.out);
}

#[test]
fn supports_and_use_headless_backend() {
    let _guard = env_lock();
    let result = run_source(
        r#"
import ui;
fn main(): Int {
    checks.that(ui.supports("hidden"));
    checks.that(ui.supports("widgets"));
    try ui.use("headless");
    checks.eq_string(ui.backend(), "none");
    checks.that(!ui.supports("visible"));
    var w = try ui.open_hidden("rg-use-none", 64, 48);
    checks.that(w.alive());
    w.close();
    return 0;
}
"#,
        "use_backend.rg",
        &["use_backend.rg".to_string()],
    );
    assert!(result.ok && result.exit_code == 0, "{}", result.message);
}

#[test]
fn use_unknown_backend_throws() {
    let _guard = env_lock();
    let result = run_source(
        r#"
import ui;
fn main(): Int {
    try ui.use("not-a-backend");
    return 0;
}
"#,
        "bad_backend.rg",
        &["bad_backend.rg".to_string()],
    );
    assert!(
        result.message.contains("unknown ui backend"),
        "{}",
        result.message
    );
}
