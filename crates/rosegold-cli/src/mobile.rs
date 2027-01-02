//! `rg mobile new` and `rg mobile build`.
//!
//! Scaffolds an iOS Swift host and an Android Kotlin/JNI host that embed the
//! RoseGold runtime through the C ABI. The sample app is a small `std.view`
//! counter drawn with UIKit or Android views.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAIN_RG: &str = "\
import ui;
import ui.mobile;
import view;
from view import Node;
from view import Text;

struct CounterView {
    @State count: Int = 0;

    fn body(self): Node {
        return view.vstack(12) {
            Text { text: \"RoseGold\" }.font(22);
            Text { text: f\"Count {count}\" }.font(20);
            view.button(\"Add\") fn () {
                count = count + 1;
            };
        }.padding(16).safe_area();
    }
}

fn main(): Int {
    print(\"hello from RoseGold\");
    if (ui.supports(\"safe_area\")) {
        print(f\"safe {try mobile.safe_top()}\");
    }
    if (ui.supports(\"lifecycle\")) {
        try mobile.on_lifecycle(fn (state: String) {
            print(state);
        });
    }
    if (ui.supports(\"back\")) {
        try view.on_back(fn (): Bool {
            return false;
        });
    }
    print(\"mobile ready\");
    try view.run(\"Counter\", CounterView {});
    return 0;
}
";

pub fn mobile_program(args: &[String], cwd: &Path) -> i32 {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_usage();
        return if args.is_empty() { 2 } else { 0 };
    }
    match args[0].as_str() {
        "new" => mobile_new(&args[1..], cwd),
        "build" => mobile_build(&args[1..], cwd),
        other => {
            eprintln!("Unknown mobile command: {other}");
            print_usage();
            2
        }
    }
}

fn print_usage() {
    eprintln!("Usage: mobile new <name> [--ios] [--android]");
    eprintln!("       mobile build [--ios] [--android] [dir]");
}

fn mobile_new(args: &[String], cwd: &Path) -> i32 {
    let mut name = None;
    let mut ios = false;
    let mut android = false;
    for arg in args {
        match arg.as_str() {
            "--ios" => ios = true,
            "--android" => android = true,
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag: {flag}");
                print_usage();
                return 2;
            }
            value => {
                if name.is_some() {
                    eprintln!("Usage: mobile new <name> [--ios] [--android]");
                    return 2;
                }
                name = Some(value.to_string());
            }
        }
    }
    let Some(name) = name else {
        eprintln!("Usage: mobile new <name> [--ios] [--android]");
        return 2;
    };
    if !valid_name(&name) {
        eprintln!("mobile new name must start with a letter and use only letters, digits, or _");
        return 2;
    }
    if !ios && !android {
        ios = true;
        android = true;
    }
    let dir = cwd.join(&name);
    if dir.exists() {
        eprintln!("{} already exists", dir.display());
        return 1;
    }
    if let Err(err) = fs::create_dir_all(&dir) {
        eprintln!("{err}");
        return 1;
    }
    if let Err(err) = write_file(&dir.join("main.rg"), MAIN_RG) {
        eprintln!("{err}");
        return 1;
    }
    if let Err(err) = write_file(&dir.join("README.md"), &readme(&name, ios, android)) {
        eprintln!("{err}");
        return 1;
    }
    if ios {
        if let Err(err) = write_ios(&dir, &name) {
            eprintln!("{err}");
            return 1;
        }
    }
    if android {
        if let Err(err) = write_android(&dir, &name) {
            eprintln!("{err}");
            return 1;
        }
    }
    if let Err(err) = sync_sources(&dir) {
        eprintln!("{err}");
        return 1;
    }
    println!("created {}", dir.display());
    0
}

fn mobile_build(args: &[String], cwd: &Path) -> i32 {
    let mut ios = false;
    let mut android = false;
    let mut dir = None;
    for arg in args {
        match arg.as_str() {
            "--ios" => ios = true,
            "--android" => android = true,
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag: {flag}");
                print_usage();
                return 2;
            }
            value => {
                if dir.is_some() {
                    eprintln!("Usage: mobile build [--ios] [--android] [dir]");
                    return 2;
                }
                dir = Some(value.to_string());
            }
        }
    }
    let root = match dir {
        Some(path) => cwd.join(path),
        None => cwd.to_path_buf(),
    };
    if !root.join("main.rg").is_file() {
        eprintln!("{} is not a mobile project (missing main.rg)", root.display());
        return 1;
    }
    let has_ios = root.join("ios").is_dir();
    let has_android = root.join("android").is_dir();
    if !ios && !android {
        ios = has_ios;
        android = has_android;
    }
    if ios && !has_ios {
        eprintln!("{} has no ios/ directory", root.display());
        return 1;
    }
    if android && !has_android {
        eprintln!("{} has no android/ directory", root.display());
        return 1;
    }
    let Some(toolchain) = find_toolchain_root(cwd) else {
        eprintln!("cannot find the RoseGold toolchain (crates/rosegold-embed). Set ROSEGOLD_HOME.");
        return 1;
    };
    if let Err(err) = sync_sources_from(&root, &toolchain) {
        eprintln!("{err}");
        return 1;
    }
    if ios {
        if let Err(err) = build_ios_libs(&toolchain, &root) {
            eprintln!("{err}");
            return 1;
        }
    }
    if android {
        if let Err(err) = build_android_libs(&toolchain, &root) {
            eprintln!("{err}");
            return 1;
        }
    }
    println!("built mobile runtime for {}", root.display());
    0
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}

fn subst(template: &str, name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let jni = format!("com_rosegold_{}", lower.replace('_', "_1"));
    template
        .replace("{{NAME}}", name)
        .replace("{{NAME_LOWER}}", &lower)
        .replace("{{PACKAGE}}", &format!("com.rosegold.{lower}"))
        .replace("{{JNI}}", &jni)
}

fn readme(name: &str, ios: bool, android: bool) -> String {
    let mut out = format!(
        "# {name}\n\nRoseGold mobile app. The host runs `main.rg` at startup and shows the `std.view` tree with UIKit or Android views.\n\n"
    );
    out.push_str("## Build the runtime\n\nFrom this directory, with the RoseGold toolchain on hand:\n\n```bash\nrg mobile build\n```\n\n`rg mobile build` compiles `librosegold` for the platforms in this project and copies the libraries plus `main.rg` and `builtin/` into the app resources.\n\n");
    if ios {
        out.push_str("## iOS\n\nNeeds macOS and Xcode.\n\n```bash\nrg mobile build --ios\nxcodebuild -project ios/");
        out.push_str(name);
        out.push_str(".xcodeproj -scheme ");
        out.push_str(name);
        out.push_str(" -sdk iphonesimulator -configuration Debug CODE_SIGNING_ALLOWED=NO build\n```\n\n");
    }
    if android {
        out.push_str("## Android\n\nNeeds the Android SDK, NDK, and JDK 17+.\n\n```bash\nrg mobile build --android\ncd android && gradle assembleDebug\n```\n\n");
    }
    out.push_str("Edit `main.rg`, then run `rg mobile build` again so the app bundle picks up the change.\n");
    out
}

fn write_ios(dir: &Path, name: &str) -> std::io::Result<()> {
    let ios = dir.join("ios");
    write_file(&ios.join(format!("{name}/Info.plist")), &subst(IOS_INFO, name))?;
    write_file(
        &ios.join(format!("{name}/{name}App.swift")),
        &subst(IOS_APP, name),
    )?;
    write_file(
        &ios.join(format!("{name}/ContentView.swift")),
        &subst(IOS_VIEW, name),
    )?;
    write_file(
        &ios.join(format!("{name}/RoseGoldHost.swift")),
        IOS_HOST,
    )?;
    write_file(
        &ios.join(format!("{name}/{name}-Bridging-Header.h")),
        IOS_BRIDGING,
    )?;
    write_file(
        &ios.join(format!("{name}.xcodeproj/project.pbxproj")),
        &subst(IOS_PBXPROJ, name),
    )?;
    write_file(
        &ios.join(format!("{name}.xcodeproj/xcshareddata/xcschemes/{name}.xcscheme")),
        &subst(IOS_SCHEME, name),
    )?;
    fs::create_dir_all(ios.join("libs"))?;
    Ok(())
}

fn write_android(dir: &Path, name: &str) -> std::io::Result<()> {
    let android = dir.join("android");
    write_file(&android.join("settings.gradle"), &subst(ANDROID_SETTINGS, name))?;
    write_file(&android.join("build.gradle"), ANDROID_ROOT_GRADLE)?;
    write_file(&android.join("gradle.properties"), ANDROID_PROPS)?;
    write_file(&android.join("app/build.gradle"), &subst(ANDROID_APP_GRADLE, name))?;
    write_file(
        &android.join("app/src/main/AndroidManifest.xml"),
        &subst(ANDROID_MANIFEST, name),
    )?;
    write_file(
        &android.join(format!(
            "app/src/main/java/com/rosegold/{}/MainActivity.kt",
            name.to_ascii_lowercase()
        )),
        &subst(ANDROID_ACTIVITY, name),
    )?;
    write_file(
        &android.join("app/src/main/cpp/CMakeLists.txt"),
        ANDROID_CMAKE,
    )?;
    write_file(
        &android.join("app/src/main/cpp/rosegold_jni.c"),
        &subst(ANDROID_JNI, name),
    )?;
    fs::create_dir_all(android.join("app/src/main/jniLibs"))?;
    Ok(())
}

fn sync_sources(project: &Path) -> std::io::Result<()> {
    let toolchain = find_toolchain_root(project);
    sync_sources_from(project, toolchain.as_deref().unwrap_or(project))
}

fn sync_sources_from(project: &Path, toolchain: &Path) -> std::io::Result<()> {
    let sources = collect_rg(project)?;
    if project.join("ios").is_dir() {
        let dest = project.join("ios/Resources/rg");
        let _ = fs::remove_dir_all(&dest);
        for (rel, text) in &sources {
            write_file(&dest.join(rel), text)?;
        }
        let builtin = toolchain.join("builtin");
        if builtin.is_dir() {
            let builtin_dest = project.join("ios/Resources/builtin");
            let _ = fs::remove_dir_all(&builtin_dest);
            copy_rg_tree(&builtin, &builtin_dest)?;
        }
    }
    if project.join("android").is_dir() {
        let dest = project.join("android/app/src/main/assets/rg");
        let _ = fs::remove_dir_all(&dest);
        for (rel, text) in &sources {
            write_file(&dest.join(rel), text)?;
        }
        let builtin = toolchain.join("builtin");
        if builtin.is_dir() {
            let builtin_dest = project.join("android/app/src/main/assets/builtin");
            let _ = fs::remove_dir_all(&builtin_dest);
            copy_rg_tree(&builtin, &builtin_dest)?;
        }
    }
    Ok(())
}

fn collect_rg(project: &Path) -> std::io::Result<Vec<(PathBuf, String)>> {
    let mut out = Vec::new();
    collect_rg_into(project, project, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn collect_rg_into(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, String)>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name == "ios" || name == "android" || name == "target" || name.starts_with('.') {
                continue;
            }
            collect_rg_into(root, &path, out)?;
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) == Some("rg") {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            out.push((rel, fs::read_to_string(&path)?));
        }
    }
    Ok(())
}

fn copy_rg_tree(src: &Path, dest: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if path.is_dir() {
            copy_rg_tree(&path, &target)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rg") {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn find_toolchain_root(start: &Path) -> Option<PathBuf> {
    if let Ok(home) = std::env::var("ROSEGOLD_HOME") {
        let path = PathBuf::from(home);
        if path.join("crates/rosegold-embed/Cargo.toml").is_file() {
            return Some(path);
        }
    }
    let mut cursor = start.to_path_buf();
    loop {
        if cursor.join("crates/rosegold-embed/Cargo.toml").is_file() {
            return Some(cursor);
        }
        if !cursor.pop() {
            break;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cursor = exe.parent()?.to_path_buf();
        loop {
            if cursor.join("crates/rosegold-embed/Cargo.toml").is_file() {
                return Some(cursor);
            }
            if !cursor.pop() {
                break;
            }
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    if manifest.join("crates/rosegold-embed/Cargo.toml").is_file() {
        return manifest.canonicalize().ok().or(Some(manifest));
    }
    None
}

fn build_ios_libs(toolchain: &Path, project: &Path) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("iOS libraries need macOS and Xcode".to_string());
    }
    let targets = [
        ("aarch64-apple-ios-sim", "ios-sim-arm64"),
        ("x86_64-apple-ios", "ios-sim-x86_64"),
        ("aarch64-apple-ios", "ios-device-arm64"),
    ];
    for (triple, _) in targets {
        run_cargo(toolchain, &["build", "-p", "rosegold-embed", "--release", "--target", triple])?;
    }
    let sim_arm = toolchain.join("target/aarch64-apple-ios-sim/release/librosegold.a");
    let sim_x86 = toolchain.join("target/x86_64-apple-ios/release/librosegold.a");
    let device = toolchain.join("target/aarch64-apple-ios/release/librosegold.a");
    let libs = project.join("ios/libs");
    fs::create_dir_all(&libs).map_err(|e| e.to_string())?;
    let sim_out = libs.join("librosegold-sim.a");
    if sim_arm.is_file() && sim_x86.is_file() {
        let status = Command::new("lipo")
            .args(["-create", "-output"])
            .arg(&sim_out)
            .arg(&sim_arm)
            .arg(&sim_x86)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("lipo failed to combine simulator libraries".to_string());
        }
    } else if sim_arm.is_file() {
        fs::copy(&sim_arm, &sim_out).map_err(|e| e.to_string())?;
    } else if sim_x86.is_file() {
        fs::copy(&sim_x86, &sim_out).map_err(|e| e.to_string())?;
    } else {
        return Err("simulator librosegold.a was not built".to_string());
    }
    if device.is_file() {
        fs::copy(&device, libs.join("librosegold-device.a")).map_err(|e| e.to_string())?;
    }
    let header_src = toolchain.join("crates/rosegold-embed/include/rosegold.h");
    fs::copy(&header_src, project.join("ios/libs/rosegold.h")).map_err(|e| e.to_string())?;
    Ok(())
}

fn build_android_libs(toolchain: &Path, project: &Path) -> Result<(), String> {
    let ndk = find_ndk().ok_or_else(|| {
        "Android NDK not found. Set ANDROID_NDK_HOME or ANDROID_HOME.".to_string()
    })?;
    let prebuilt = ndk_prebuilt(&ndk)?;
    let api = std::env::var("ROSEGOLD_ANDROID_API").unwrap_or_else(|_| "24".to_string());
    let targets = [
        ("aarch64-linux-android", "arm64-v8a", "aarch64-linux-android"),
        ("x86_64-linux-android", "x86_64", "x86_64-linux-android"),
        ("armv7-linux-androideabi", "armeabi-v7a", "armv7a-linux-androideabi"),
    ];
    let mut built = 0;
    for (triple, abi, clang) in targets {
        let compiler = prebuilt.join("bin").join(format!("{clang}{api}-clang"));
        if !compiler.is_file() {
            continue;
        }
        let linker_key = format!(
            "CARGO_TARGET_{}_LINKER",
            triple.replace('-', "_").to_ascii_uppercase()
        );
        let status = Command::new("cargo")
            .current_dir(toolchain)
            .env(format!("CC_{triple}"), &compiler)
            .env(
                format!("AR_{triple}"),
                prebuilt.join("bin").join("llvm-ar"),
            )
            .env(&linker_key, &compiler)
            .args([
                "build",
                "-p",
                "rosegold-embed",
                "--release",
                "--target",
                triple,
            ])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("cargo build failed for {triple}"));
        }
        let so = toolchain.join(format!("target/{triple}/release/librosegold.so"));
        if so.is_file() {
            let dest_dir = project.join(format!("android/app/src/main/jniLibs/{abi}"));
            fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
            fs::copy(&so, dest_dir.join("librosegold.so")).map_err(|e| e.to_string())?;
            built += 1;
        }
    }
    if built == 0 {
        return Err("no Android librosegold.so was built".to_string());
    }
    let header_src = toolchain.join("crates/rosegold-embed/include/rosegold.h");
    let header_dest = project.join("android/app/src/main/cpp/rosegold.h");
    fs::copy(&header_src, header_dest).map_err(|e| e.to_string())?;
    Ok(())
}

fn run_cargo(toolchain: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(toolchain)
        .args(args)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {} failed", args.join(" ")))
    }
}

fn find_ndk() -> Option<PathBuf> {
    for key in ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT"] {
        if let Ok(value) = std::env::var(key) {
            let path = PathBuf::from(value);
            if path.is_dir() {
                return Some(path);
            }
        }
    }
    let sdk = std::env::var("ANDROID_HOME")
        .or_else(|_| std::env::var("ANDROID_SDK_ROOT"))
        .ok()?;
    let ndk_dir = PathBuf::from(sdk).join("ndk");
    let mut versions: Vec<PathBuf> = fs::read_dir(ndk_dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.pop()
}

fn ndk_prebuilt(ndk: &Path) -> Result<PathBuf, String> {
    let dir = ndk.join("toolchains/llvm/prebuilt");
    let mut found: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    found.sort();
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("no NDK prebuilt toolchain under {}", dir.display()))
}

const IOS_INFO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleExecutable</key><string>$(EXECUTABLE_NAME)</string>
  <key>CFBundleIdentifier</key><string>$(PRODUCT_BUNDLE_IDENTIFIER)</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>{{NAME}}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSRequiresIPhoneOS</key><true/>
  <key>UILaunchScreen</key><dict/>
  <key>NSCameraUsageDescription</key><string>RoseGold uses the camera when an app asks for camera permission.</string>
  <key>NSPhotoLibraryUsageDescription</key><string>RoseGold uses the photo library when an app asks for photo permission.</string>
  <key>UISupportedInterfaceOrientations</key>
  <array>
    <string>UIInterfaceOrientationPortrait</string>
  </array>
</dict>
</plist>
"#;

const IOS_APP: &str = r#"import SwiftUI

@main
struct {{NAME}}App: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
"#;

const IOS_VIEW: &str = r#"import SwiftUI
import UIKit

struct ContentView: View {
    var body: some View {
        RoseGoldCanvas()
            .ignoresSafeArea()
    }
}

struct RoseGoldCanvas: UIViewRepresentable {
    func makeUIView(context: Context) -> RoseGoldHostView {
        let view = RoseGoldHostView()
        view.start()
        return view
    }

    func updateUIView(_ uiView: RoseGoldHostView, context: Context) {}
}
"#;

const IOS_HOST: &str = r#"import Foundation
import UIKit
import UserNotifications
import Photos
import AVFoundation

final class RoseGoldHostView: UIView {
    private var windowId: Int64 = 0
    private var timer: Timer?
    private var log = ""

    func start() {
        backgroundColor = .systemBackground
        RoseGoldHost.canvas = self
        RoseGoldHost.install()
        let result = RoseGoldHost.runBundledMain()
        if rosegold_ui_alive() == 0 {
            let label = UILabel()
            label.numberOfLines = 0
            label.font = .monospacedSystemFont(ofSize: 14, weight: .regular)
            label.text = result
            label.frame = bounds.insetBy(dx: 16, dy: 48)
            label.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            addSubview(label)
        }
        timer = Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [weak self] _ in
            guard let self else { return }
            if rosegold_ui_alive() != 0 {
                _ = rosegold_ui_tick()
            }
            self.persist()
        }
        persist()
    }

    func openWindow(id: Int64) {
        windowId = id
        subviews.forEach { $0.removeFromSuperview() }
    }

    func beginPaint() {
        subviews.forEach { $0.removeFromSuperview() }
    }

    func addWidget(kind: String, x: Int32, y: Int32, w: Int32, h: Int32, text: String, value: Int32) {
        let frame = CGRect(x: CGFloat(x), y: CGFloat(y) + 44, width: CGFloat(max(w, 1)), height: CGFloat(max(h, 1)))
        let cx = x + w / 2
        let cy = y + h / 2
        switch kind {
        case "label":
            let label = UILabel(frame: frame)
            label.text = text
            label.numberOfLines = 0
            label.textColor = color(value)
            addSubview(label)
        case "button":
            let button = UIButton(type: .system)
            button.frame = frame
            button.setTitle(text, for: .normal)
            button.backgroundColor = color(value)
            button.setTitleColor(.white, for: .normal)
            button.layer.cornerRadius = 8
            button.addAction(UIAction { [weak self] _ in
                self?.tap(x: cx, y: cy)
            }, for: .touchUpInside)
            addSubview(button)
        case "textfield":
            let field = UITextField(frame: frame)
            field.borderStyle = .roundedRect
            field.text = text
            field.addAction(UIAction { [weak self] _ in
                self?.tap(x: cx, y: cy)
            }, for: .editingDidBegin)
            addSubview(field)
        case "checkbox":
            let toggle = UISwitch(frame: frame)
            toggle.isOn = value != 0
            toggle.addAction(UIAction { [weak self] _ in
                self?.tap(x: cx, y: cy)
            }, for: .valueChanged)
            addSubview(toggle)
            if !text.isEmpty {
                let label = UILabel(frame: frame.offsetBy(dx: 56, dy: 0))
                label.text = text
                addSubview(label)
            }
        case "slider":
            let slider = UISlider(frame: frame)
            slider.minimumValue = 0
            slider.maximumValue = 100
            slider.value = Float(value)
            slider.addAction(UIAction { [weak self] action in
                guard let slider = action.sender as? UISlider else { return }
                let t = CGFloat(slider.value) / 100
                let px = x + 6 + Int32(t * CGFloat(max(w - 12, 1)))
                self?.tap(x: px, y: cy)
            }, for: .valueChanged)
            addSubview(slider)
        case "image":
            let image = UIImageView(frame: frame)
            image.contentMode = .scaleAspectFit
            if !text.isEmpty && !text.contains("://") {
                image.image = UIImage(contentsOfFile: text)
            }
            addSubview(image)
        default:
            break
        }
    }

    private func tap(x: Int32, y: Int32) {
        rosegold_ui_event(1, windowId, x, y, nil)
        rosegold_ui_event(2, windowId, x, y, nil)
        rosegold_ui_event(3, windowId, x, y, nil)
        _ = rosegold_ui_tick()
        persist()
    }

    private func persist() {
        var out = log
        let printed = String(cString: rosegold_last_output())
        if !printed.isEmpty {
            out = printed
        }
        if rosegold_ui_alive() != 0 {
            if !out.isEmpty && !out.hasSuffix("\n") {
                out += "\n"
            }
            out += "ui ready\n"
        }
        RoseGoldHost.writeOutput(out)
    }

    private func color(_ value: Int32) -> UIColor {
        let n = UInt32(bitPattern: value)
        let r = CGFloat((n >> 16) & 255) / 255
        let g = CGFloat((n >> 8) & 255) / 255
        let b = CGFloat(n & 255) / 255
        if n == 0 {
            return .label
        }
        return UIColor(red: r, green: g, blue: b, alpha: 1)
    }
}

enum RoseGoldHost {
    static var clip = ""
    static var permissionText = "unknown"
    static weak var canvas: RoseGoldHostView?
    static var watchingLifecycle = false

    static func watchLifecycle() {
        if watchingLifecycle {
            return
        }
        watchingLifecycle = true
        NotificationCenter.default.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { _ in
            "background".withCString { rosegold_ui_lifecycle($0) }
        }
        NotificationCenter.default.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main) { _ in
            "foreground".withCString { rosegold_ui_lifecycle($0) }
        }
    }

    static func haptic(_ kind: String) {
        switch kind {
        case "success":
            UINotificationFeedbackGenerator().notificationOccurred(.success)
        case "warning":
            UINotificationFeedbackGenerator().notificationOccurred(.warning)
        case "error":
            UINotificationFeedbackGenerator().notificationOccurred(.error)
        case "heavy":
            UIImpactFeedbackGenerator(style: .heavy).impactOccurred()
        case "light":
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        default:
            UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        }
    }

    static func share(_ text: String) {
        guard let canvas = canvas, let root = canvas.window?.rootViewController else {
            return
        }
        let sheet = UIActivityViewController(activityItems: [text], applicationActivities: nil)
        root.present(sheet, animated: true)
    }

    static func safeArea(_ edge: String) -> Int32 {
        let insets = canvas?.safeAreaInsets ?? .zero
        let value: CGFloat
        switch edge {
        case "bottom":
            value = insets.bottom
        case "left":
            value = insets.left
        case "right":
            value = insets.right
        default:
            value = insets.top
        }
        return Int32(value.rounded())
    }

    static func permission(_ name: String, request: Bool) -> UnsafePointer<CChar>? {
        permissionText = permissionStatus(name)
        if request && permissionText == "unknown" {
            requestPermission(name)
            permissionText = permissionStatus(name)
        }
        return (permissionText as NSString).utf8String
    }

    static func permissionStatus(_ name: String) -> String {
        switch name {
        case "camera":
            switch AVCaptureDevice.authorizationStatus(for: .video) {
            case .authorized:
                return "granted"
            case .denied, .restricted:
                return "denied"
            default:
                return "unknown"
            }
        case "photos":
            switch PHPhotoLibrary.authorizationStatus() {
            case .authorized, .limited:
                return "granted"
            case .denied, .restricted:
                return "denied"
            default:
                return "unknown"
            }
        default:
            return permissionText == "granted" || permissionText == "denied" ? permissionText : "unknown"
        }
    }

    static func requestPermission(_ name: String) {
        switch name {
        case "camera":
            AVCaptureDevice.requestAccess(for: .video) { _ in }
        case "photos":
            PHPhotoLibrary.requestAuthorization { _ in }
        default:
            UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { granted, _ in
                permissionText = granted ? "granted" : "denied"
            }
        }
    }

    static func install() {
        rosegold_ui_set_platform({ _ in
            RoseGoldHost.clip = UIPasteboard.general.string ?? ""
            return (RoseGoldHost.clip as NSString).utf8String
        }, { text, _ in
            UIPasteboard.general.string = text.map { String(cString: $0) } ?? ""
        }, { title, body, _ in
            let content = UNMutableNotificationContent()
            content.title = title.map { String(cString: $0) } ?? ""
            content.body = body.map { String(cString: $0) } ?? ""
            let request = UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
            UNUserNotificationCenter.current().add(request)
        }, { _ in
            RoseGoldHost.canvas?.traitCollection.userInterfaceStyle == .dark ? 1 : 0
        }, nil)
        rosegold_ui_set_mobile({ kind, _ in
            RoseGoldHost.haptic(kind.map { String(cString: $0) } ?? "medium")
        }, { text, _ in
            RoseGoldHost.share(text.map { String(cString: $0) } ?? "")
        }, { edge, _ in
            RoseGoldHost.safeArea(edge.map { String(cString: $0) } ?? "")
        }, { name, _ in
            RoseGoldHost.permission(name.map { String(cString: $0) } ?? "", request: false)
        }, { name, _ in
            RoseGoldHost.permission(name.map { String(cString: $0) } ?? "", request: true)
        }, nil)
        RoseGoldHost.watchLifecycle()
        rosegold_ui_set_host({ id, _, _, _, _ in
            RoseGoldHost.canvas?.openWindow(id: id)
        }, { _, _ in
            RoseGoldHost.canvas?.subviews.forEach { $0.removeFromSuperview() }
        }, { _, _ in
            RoseGoldHost.canvas?.beginPaint()
        }, { _, kind, x, y, w, h, text, value, _ in
            let kindText = kind.map { String(cString: $0) } ?? ""
            let body = text.map { String(cString: $0) } ?? ""
            RoseGoldHost.canvas?.addWidget(kind: kindText, x: x, y: y, w: w, h: h, text: body, value: value)
        }, { _, _ in
        }, nil)
    }

    static func runBundledMain() -> String {
        guard let root = Bundle.main.resourceURL?.appendingPathComponent("rg") else {
            return "missing bundled rg sources"
        }
        let main = root.appendingPathComponent("main.rg")
        guard let source = try? String(contentsOf: main, encoding: .utf8) else {
            return "cannot read main.rg"
        }
        mountSources(root)
        let rc = source.withCString { src in
            "main.rg".withCString { name in
                rosegold_run_source(src, name)
            }
        }
        var out = String(cString: rosegold_last_output())
        if rc != 0 {
            let err = String(cString: rosegold_last_error())
            if !err.isEmpty {
                if !out.isEmpty && !out.hasSuffix("\n") {
                    out += "\n"
                }
                out += err
            }
        }
        writeOutput(out)
        return out
    }

    private static func mountSources(_ root: URL) {
        guard let enumerator = FileManager.default.enumerator(at: root, includingPropertiesForKeys: nil) else {
            return
        }
        for case let url as URL in enumerator {
            guard url.pathExtension == "rg" else { continue }
            guard let source = try? String(contentsOf: url, encoding: .utf8) else { continue }
            let rel = url.path.replacingOccurrences(of: root.path + "/", with: "")
            let virt = "/app/" + rel
            virt.withCString { path in
                source.withCString { text in
                    rosegold_add_file(path, text)
                }
            }
        }
    }

    static func writeOutput(_ text: String) {
        guard let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first else {
            return
        }
        try? text.write(to: docs.appendingPathComponent("rosegold-output.txt"), atomically: true, encoding: .utf8)
    }
}

private final class LogBox {
    var text = ""
}
"#;

const IOS_BRIDGING: &str = "#import \"rosegold.h\"\n";

const IOS_SCHEME: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Scheme LastUpgradeVersion = "1500" version = "1.7">
  <BuildAction parallelizeBuildables = "YES" buildImplicitDependencies = "YES">
    <BuildActionEntries>
      <BuildActionEntry buildForTesting = "YES" buildForRunning = "YES" buildForProfiling = "YES" buildForArchiving = "YES" buildForAnalyzing = "YES">
        <BuildableReference BuildableIdentifier = "primary" BlueprintIdentifier = "A10000000000000000000001" BuildableName = "{{NAME}}.app" BlueprintName = "{{NAME}}" ReferencedContainer = "container:{{NAME}}.xcodeproj"/>
      </BuildActionEntry>
    </BuildActionEntries>
  </BuildAction>
  <LaunchAction buildConfiguration = "Debug" selectedDebuggerIdentifier = "Xcode.DebuggerFoundation.Debugger.LLDB" selectedLauncherIdentifier = "Xcode.DebuggerFoundation.Launcher.LLDB" launchStyle = "0" useCustomWorkingDirectory = "NO" ignoresPersistentStateOnLaunch = "NO" debugDocumentVersioning = "YES" debugServiceExtension = "internal" allowLocationSimulation = "YES">
    <BuildableProductRunnable runnableDebuggingMode = "0">
      <BuildableReference BuildableIdentifier = "primary" BlueprintIdentifier = "A10000000000000000000001" BuildableName = "{{NAME}}.app" BlueprintName = "{{NAME}}" ReferencedContainer = "container:{{NAME}}.xcodeproj"/>
    </BuildableProductRunnable>
  </LaunchAction>
</Scheme>
"#;

const IOS_PBXPROJ: &str = r#"// !$*UTF8*$!
{
	archiveVersion = 1;
	classes = {
	};
	objectVersion = 56;
	objects = {
		A10000000000000000000001 /* {{NAME}} */ = {isa = PBXNativeTarget; buildConfigurationList = A10000000000000000000020; buildPhases = (A10000000000000000000010, A10000000000000000000011, A10000000000000000000012); buildRules = (); dependencies = (); name = {{NAME}}; productName = {{NAME}}; productReference = A10000000000000000000002; productType = "com.apple.product-type.application"; };
		A10000000000000000000002 /* {{NAME}}.app */ = {isa = PBXFileReference; explicitFileType = wrapper.application; includeInIndex = 0; path = {{NAME}}.app; sourceTree = BUILT_PRODUCTS_DIR; };
		A10000000000000000000003 /* {{NAME}}App.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = {{NAME}}App.swift; sourceTree = "<group>"; };
		A10000000000000000000004 /* ContentView.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = ContentView.swift; sourceTree = "<group>"; };
		A10000000000000000000005 /* RoseGoldHost.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = RoseGoldHost.swift; sourceTree = "<group>"; };
		A10000000000000000000006 /* {{NAME}}-Bridging-Header.h */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.c.h; path = "{{NAME}}-Bridging-Header.h"; sourceTree = "<group>"; };
		A10000000000000000000007 /* Info.plist */ = {isa = PBXFileReference; lastKnownFileType = text.plist.xml; path = Info.plist; sourceTree = "<group>"; };
		A10000000000000000000008 /* rg */ = {isa = PBXFileReference; lastKnownFileType = folder; name = rg; path = Resources/rg; sourceTree = "<group>"; };
		A10000000000000000000009 /* builtin */ = {isa = PBXFileReference; lastKnownFileType = folder; name = builtin; path = Resources/builtin; sourceTree = "<group>"; };
		A1000000000000000000000A /* libs */ = {isa = PBXFileReference; lastKnownFileType = folder; path = libs; sourceTree = "<group>"; };
		A10000000000000000000010 /* Sources */ = {isa = PBXSourcesBuildPhase; buildActionMask = 2147483647; files = (A10000000000000000000031, A10000000000000000000032, A10000000000000000000033); runOnlyForDeploymentPostprocessing = 0; };
		A10000000000000000000011 /* Frameworks */ = {isa = PBXFrameworksBuildPhase; buildActionMask = 2147483647; files = (); runOnlyForDeploymentPostprocessing = 0; };
		A10000000000000000000012 /* Resources */ = {isa = PBXResourcesBuildPhase; buildActionMask = 2147483647; files = (A10000000000000000000034, A10000000000000000000035); runOnlyForDeploymentPostprocessing = 0; };
		A10000000000000000000031 /* {{NAME}}App.swift */ = {isa = PBXBuildFile; fileRef = A10000000000000000000003; };
		A10000000000000000000032 /* ContentView.swift */ = {isa = PBXBuildFile; fileRef = A10000000000000000000004; };
		A10000000000000000000033 /* RoseGoldHost.swift */ = {isa = PBXBuildFile; fileRef = A10000000000000000000005; };
		A10000000000000000000034 /* rg */ = {isa = PBXBuildFile; fileRef = A10000000000000000000008; };
		A10000000000000000000035 /* builtin */ = {isa = PBXBuildFile; fileRef = A10000000000000000000009; };
		A10000000000000000000040 /* {{NAME}} */ = {isa = PBXGroup; children = (A10000000000000000000003, A10000000000000000000004, A10000000000000000000005, A10000000000000000000006, A10000000000000000000007); path = {{NAME}}; sourceTree = "<group>"; };
		A10000000000000000000041 = {isa = PBXGroup; children = (A10000000000000000000040, A10000000000000000000008, A10000000000000000000009, A1000000000000000000000A, A10000000000000000000042); sourceTree = "<group>"; };
		A10000000000000000000042 /* Products */ = {isa = PBXGroup; children = (A10000000000000000000002); name = Products; sourceTree = "<group>"; };
		A10000000000000000000050 /* Project object */ = {isa = PBXProject; attributes = { LastUpgradeCheck = 1500; }; buildConfigurationList = A10000000000000000000021; compatibilityVersion = "Xcode 14.0"; developmentRegion = en; hasScannedForEncodings = 0; knownRegions = (en, Base); mainGroup = A10000000000000000000041; productRefGroup = A10000000000000000000042; projectDirPath = ""; projectRoot = ""; targets = (A10000000000000000000001); };
		A10000000000000000000022 /* Debug */ = {isa = XCBuildConfiguration; buildSettings = { ALWAYS_SEARCH_USER_PATHS = NO; CLANG_ENABLE_MODULES = YES; IPHONEOS_DEPLOYMENT_TARGET = 15.0; SDKROOT = iphoneos; SWIFT_VERSION = 5.0; }; name = Debug; };
		A10000000000000000000023 /* Release */ = {isa = XCBuildConfiguration; buildSettings = { ALWAYS_SEARCH_USER_PATHS = NO; CLANG_ENABLE_MODULES = YES; IPHONEOS_DEPLOYMENT_TARGET = 15.0; SDKROOT = iphoneos; SWIFT_VERSION = 5.0; }; name = Release; };
		A10000000000000000000024 /* Debug */ = {isa = XCBuildConfiguration; buildSettings = { CODE_SIGNING_ALLOWED = NO; GENERATE_INFOPLIST_FILE = NO; INFOPLIST_FILE = {{NAME}}/Info.plist; LD_RUNPATH_SEARCH_PATHS = "$(inherited) @executable_path/Frameworks"; LIBRARY_SEARCH_PATHS = "$(PROJECT_DIR)/libs"; OTHER_LDFLAGS = ("$(inherited)", "-lc++", "-liconv", "-framework", "Foundation"); "OTHER_LDFLAGS[sdk=iphonesimulator*]" = ("$(inherited)", "-lrosegold-sim", "-lc++", "-liconv", "-framework", "Foundation", "-framework", "UIKit", "-framework", "UserNotifications", "-framework", "Photos", "-framework", "AVFoundation"); "OTHER_LDFLAGS[sdk=iphoneos*]" = ("$(inherited)", "-lrosegold-device", "-lc++", "-liconv", "-framework", "Foundation", "-framework", "UIKit", "-framework", "UserNotifications", "-framework", "Photos", "-framework", "AVFoundation"); PRODUCT_BUNDLE_IDENTIFIER = com.rosegold.{{NAME_LOWER}}; PRODUCT_NAME = "{{NAME}}"; SDKROOT = iphoneos; SUPPORTED_PLATFORMS = "iphoneos iphonesimulator"; SUPPORTS_MACCATALYST = NO; SWIFT_OBJC_BRIDGING_HEADER = "{{NAME}}/{{NAME}}-Bridging-Header.h"; SWIFT_VERSION = 5.0; TARGETED_DEVICE_FAMILY = "1,2"; HEADER_SEARCH_PATHS = "$(PROJECT_DIR)/libs"; }; name = Debug; };
		A10000000000000000000025 /* Release */ = {isa = XCBuildConfiguration; buildSettings = { CODE_SIGNING_ALLOWED = NO; GENERATE_INFOPLIST_FILE = NO; INFOPLIST_FILE = {{NAME}}/Info.plist; LD_RUNPATH_SEARCH_PATHS = "$(inherited) @executable_path/Frameworks"; LIBRARY_SEARCH_PATHS = "$(PROJECT_DIR)/libs"; OTHER_LDFLAGS = ("$(inherited)", "-lc++", "-liconv", "-framework", "Foundation"); "OTHER_LDFLAGS[sdk=iphonesimulator*]" = ("$(inherited)", "-lrosegold-sim", "-lc++", "-liconv", "-framework", "Foundation", "-framework", "UIKit", "-framework", "UserNotifications", "-framework", "Photos", "-framework", "AVFoundation"); "OTHER_LDFLAGS[sdk=iphoneos*]" = ("$(inherited)", "-lrosegold-device", "-lc++", "-liconv", "-framework", "Foundation", "-framework", "UIKit", "-framework", "UserNotifications", "-framework", "Photos", "-framework", "AVFoundation"); PRODUCT_BUNDLE_IDENTIFIER = com.rosegold.{{NAME_LOWER}}; PRODUCT_NAME = "{{NAME}}"; SDKROOT = iphoneos; SUPPORTED_PLATFORMS = "iphoneos iphonesimulator"; SUPPORTS_MACCATALYST = NO; SWIFT_OBJC_BRIDGING_HEADER = "{{NAME}}/{{NAME}}-Bridging-Header.h"; SWIFT_VERSION = 5.0; TARGETED_DEVICE_FAMILY = "1,2"; HEADER_SEARCH_PATHS = "$(PROJECT_DIR)/libs"; }; name = Release; };
		A10000000000000000000020 /* {{NAME}} */ = {isa = XCConfigurationList; buildConfigurations = (A10000000000000000000024, A10000000000000000000025); defaultConfigurationIsVisible = 0; defaultConfigurationName = Release; };
		A10000000000000000000021 /* Project */ = {isa = XCConfigurationList; buildConfigurations = (A10000000000000000000022, A10000000000000000000023); defaultConfigurationIsVisible = 0; defaultConfigurationName = Release; };
	};
	rootObject = A10000000000000000000050 /* Project object */;
}
"#;

const ANDROID_SETTINGS: &str = r#"pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "{{NAME}}"
include(":app")
"#;

const ANDROID_ROOT_GRADLE: &str = r#"plugins {
    id "com.android.application" version "8.5.2" apply false
    id "org.jetbrains.kotlin.android" version "1.9.24" apply false
}
"#;

const ANDROID_PROPS: &str = "org.gradle.jvmargs=-Xmx2g\nandroid.useAndroidX=true\n";

const ANDROID_APP_GRADLE: &str = r#"plugins {
    id "com.android.application"
    id "org.jetbrains.kotlin.android"
}

android {
    namespace "{{PACKAGE}}"
    compileSdk 34
    defaultConfig {
        applicationId "{{PACKAGE}}"
        minSdk 24
        targetSdk 34
        versionCode 1
        versionName "0.1.0"
        ndk {
            abiFilters "arm64-v8a", "x86_64", "armeabi-v7a"
        }
        externalNativeBuild {
            cmake {
                arguments "-DANDROID_STL=c++_shared"
            }
        }
    }
    buildTypes {
        release {
            minifyEnabled false
        }
    }
    compileOptions {
        sourceCompatibility JavaVersion.VERSION_17
        targetCompatibility JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    externalNativeBuild {
        cmake {
            path "src/main/cpp/CMakeLists.txt"
        }
    }
    sourceSets {
        main {
            jniLibs.srcDirs = ["src/main/jniLibs"]
        }
    }
}

dependencies {
}
"#;

const ANDROID_MANIFEST: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
  <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
  <uses-permission android:name="android.permission.CAMERA" />
  <uses-permission android:name="android.permission.READ_MEDIA_IMAGES" />
  <uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" />
  <uses-permission android:name="android.permission.VIBRATE" />
  <application
      android:label="{{NAME}}"
      android:theme="@android:style/Theme.Material.Light.NoActionBar">
    <activity
        android:name=".MainActivity"
        android:exported="true">
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
"#;

const ANDROID_ACTIVITY: &str = r#"package {{PACKAGE}}

import android.app.Activity
import android.graphics.Color
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import java.io.File

class MainActivity : Activity() {
    private lateinit var root: FrameLayout
    private var windowId = 0L
    private val handler = Handler(Looper.getMainLooper())
    private val pending = ArrayList<String>()
    private var shown = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this)
        root.setBackgroundColor(Color.WHITE)
        setContentView(root)
        val output = try {
            ensureRuntime()
            nativeSetHost()
            runRoseGold()
        } catch (err: Throwable) {
            err.stackTraceToString()
        }
        if (nativeAlive() == 0) {
            val text = TextView(this)
            text.setPadding(32, 48, 32, 32)
            text.text = output
            root.addView(text)
        }
        persist(output)
        handler.post(object : Runnable {
            override fun run() {
                if (nativeAlive() != 0) {
                    nativeTick()
                    persist(nativeOutput())
                }
                handler.postDelayed(this, 50)
            }
        })
    }

    fun onUiOpen(id: Long) {
        windowId = id
        root.removeAllViews()
    }

    fun onUiClose(id: Long) {
        root.removeAllViews()
    }

    fun onUiBegin(id: Long) {
        pending.clear()
    }

    fun onUiWidget(kind: String, x: Int, y: Int, w: Int, h: Int, text: String, value: Int) {
        pending.add(listOf(kind, x.toString(), y.toString(), w.toString(), h.toString(), text, value.toString()).joinToString("\u0001"))
    }

    fun platformClipGet(): String {
        val clip = getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager
        val item = clip.primaryClip
        if (item == null || item.itemCount == 0) {
            return ""
        }
        return item.getItemAt(0).coerceToText(this).toString()
    }

    fun platformClipSet(text: String) {
        val clip = getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager
        clip.setPrimaryClip(android.content.ClipData.newPlainText("RoseGold", text))
    }

    fun platformNotify(title: String, body: String) {
        val manager = getSystemService(NOTIFICATION_SERVICE) as android.app.NotificationManager
        if (android.os.Build.VERSION.SDK_INT >= 26) {
            val channel = android.app.NotificationChannel("rosegold", "RoseGold", android.app.NotificationManager.IMPORTANCE_DEFAULT)
            manager.createNotificationChannel(channel)
        }
        if (android.os.Build.VERSION.SDK_INT >= 33 && checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 41)
            android.widget.Toast.makeText(this, title + ": " + body, android.widget.Toast.LENGTH_SHORT).show()
            return
        }
        val builder = if (android.os.Build.VERSION.SDK_INT >= 26) {
            android.app.Notification.Builder(this, "rosegold")
        } else {
            android.app.Notification.Builder(this)
        }
        builder.setContentTitle(title).setContentText(body).setSmallIcon(android.R.drawable.ic_dialog_info)
        manager.notify(1, builder.build())
    }

    fun platformHaptic(kind: String) {
        val vibrator = if (android.os.Build.VERSION.SDK_INT >= 31) {
            val manager = getSystemService(VIBRATOR_MANAGER_SERVICE) as android.os.VibratorManager
            manager.defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            getSystemService(VIBRATOR_SERVICE) as android.os.Vibrator
        }
        val ms = when (kind) {
            "light" -> 20L
            "heavy" -> 60L
            else -> 40L
        }
        if (android.os.Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(android.os.VibrationEffect.createOneShot(ms, android.os.VibrationEffect.DEFAULT_AMPLITUDE))
        } else {
            @Suppress("DEPRECATION")
            vibrator.vibrate(ms)
        }
    }

    fun platformShare(text: String) {
        val intent = android.content.Intent(android.content.Intent.ACTION_SEND)
        intent.type = "text/plain"
        intent.putExtra(android.content.Intent.EXTRA_TEXT, text)
        startActivity(android.content.Intent.createChooser(intent, "Share"))
    }

    fun platformSafe(edge: String): Int {
        val insets = root.rootWindowInsets ?: return 0
        return when (edge) {
            "bottom" -> insets.systemWindowInsetBottom
            "left" -> insets.systemWindowInsetLeft
            "right" -> insets.systemWindowInsetRight
            else -> insets.systemWindowInsetTop
        }
    }

    fun platformPermission(name: String): String {
        return permissionStatus(name)
    }

    fun platformRequestPermission(name: String): String {
        val status = permissionStatus(name)
        if (status == "unknown") {
            val permission = permissionName(name)
            if (permission != null) {
                requestPermissions(arrayOf(permission), 42)
            }
        }
        return permissionStatus(name)
    }

    private fun permissionName(name: String): String? {
        return when (name) {
            "camera" -> android.Manifest.permission.CAMERA
            "photos" -> if (android.os.Build.VERSION.SDK_INT >= 33) android.Manifest.permission.READ_MEDIA_IMAGES else android.Manifest.permission.READ_EXTERNAL_STORAGE
            "notifications" -> if (android.os.Build.VERSION.SDK_INT >= 33) android.Manifest.permission.POST_NOTIFICATIONS else null
            else -> null
        }
    }

    private fun permissionStatus(name: String): String {
        val permission = permissionName(name) ?: return "granted"
        return if (checkSelfPermission(permission) == android.content.pm.PackageManager.PERMISSION_GRANTED) "granted" else "unknown"
    }

    override fun onPause() {
        super.onPause()
        nativeLifecycle("background")
    }

    override fun onResume() {
        super.onResume()
        nativeLifecycle("foreground")
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (nativeBack() != 0) {
            return
        }
        super.onBackPressed()
    }

    fun platformDark(): Boolean {
        val night = resources.configuration.uiMode and android.content.res.Configuration.UI_MODE_NIGHT_MASK
        return night == android.content.res.Configuration.UI_MODE_NIGHT_YES
    }

    fun onUiEnd(id: Long) {
        val next = pending.joinToString("\n")
        if (next == shown) {
            return
        }
        shown = next
        root.removeAllViews()
        for (item in pending) {
            val parts = item.split("\u0001")
            if (parts.size < 7) continue
            addNativeWidget(parts[0], parts[1].toInt(), parts[2].toInt(), parts[3].toInt(), parts[4].toInt(), parts[5], parts[6].toInt())
        }
    }

    private fun addNativeWidget(kind: String, x: Int, y: Int, w: Int, h: Int, text: String, value: Int) {
        val view = when (kind) {
            "label" -> TextView(this).also {
                it.text = text
                it.setTextColor(color(value))
                it.textSize = 18f
            }
            "button" -> Button(this).also {
                it.text = text
                it.isAllCaps = false
                it.setBackgroundColor(color(value))
                it.setTextColor(Color.WHITE)
                it.setOnClickListener { tap(x + w / 2, y + h / 2) }
            }
            "textfield" -> EditText(this).also {
                it.setText(text)
                it.setOnFocusChangeListener { _, focused ->
                    if (focused) tap(x + w / 2, y + h / 2)
                }
            }
            "checkbox" -> Switch(this).also {
                it.text = text
                it.isChecked = value != 0
                it.setOnClickListener { tap(x + w / 2, y + h / 2) }
            }
            "slider" -> SeekBar(this).also {
                it.max = 100
                it.progress = value
                it.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(bar: SeekBar?, progress: Int, fromUser: Boolean) {
                        if (!fromUser) return
                        val px = x + 6 + progress * Math.max(w - 12, 1) / 100
                        tap(px, y + h / 2)
                    }
                    override fun onStartTrackingTouch(bar: SeekBar?) {}
                    override fun onStopTrackingTouch(bar: SeekBar?) {}
                })
            }
            "image" -> ImageView(this).also {
                if (text.isNotEmpty() && !text.contains("://")) {
                    it.setImageBitmap(android.graphics.BitmapFactory.decodeFile(text))
                }
            }
            else -> return
        }
        val params = FrameLayout.LayoutParams(Math.max(w, 1), Math.max(h, 1))
        params.leftMargin = x
        params.topMargin = y + 24
        root.addView(view, params)
    }

    private fun tap(x: Int, y: Int) {
        nativeEvent(1, windowId, x, y)
        nativeEvent(2, windowId, x, y)
        nativeEvent(3, windowId, x, y)
        nativeTick()
        persist(nativeOutput())
    }

    private fun persist(printed: String) {
        var out = printed
        if (nativeAlive() != 0) {
            if (out.isNotEmpty() && !out.endsWith("\n")) out += "\n"
            out += "ui ready\n"
        }
        File(filesDir, "rosegold-output.txt").writeText(out)
    }

    private fun color(value: Int): Int {
        if (value == 0) return Color.BLACK
        return Color.rgb((value shr 16) and 255, (value shr 8) and 255, value and 255)
    }

    private fun ensureRuntime() {
        if (!runtimeLoaded) {
            System.loadLibrary("rosegold")
            System.loadLibrary("rosegold_jni")
            runtimeLoaded = true
        }
    }

    private fun runRoseGold(): String {
        val main = assets.open("rg/main.rg").bufferedReader().use { it.readText() }
        mountAssetTree("rg", "/app")
        return nativeRun(main, "main.rg")
    }

    private fun mountAssetTree(assetDir: String, virtDir: String) {
        val names = assets.list(assetDir) ?: return
        for (name in names) {
            val assetPath = "$assetDir/$name"
            val children = assets.list(assetPath)
            if (children != null && children.isNotEmpty()) {
                mountAssetTree(assetPath, "$virtDir/$name")
            } else if (name.endsWith(".rg")) {
                val source = assets.open(assetPath).bufferedReader().use { it.readText() }
                nativeAddFile("$virtDir/$name", source)
            }
        }
    }

    private external fun nativeAddFile(path: String, source: String)
    private external fun nativeRun(source: String, filename: String): String
    private external fun nativeSetHost()
    private external fun nativeTick(): Int
    private external fun nativeAlive(): Int
    private external fun nativeOutput(): String
    private external fun nativeEvent(kind: Int, id: Long, a: Int, b: Int)
    private external fun nativeLifecycle(state: String)
    private external fun nativeBack(): Int

    companion object {
        @JvmStatic
        private var runtimeLoaded = false
    }
}
"#;

const ANDROID_CMAKE: &str = r#"cmake_minimum_required(VERSION 3.22)
project(rosegold_jni C)

add_library(rosegold_jni SHARED rosegold_jni.c)
target_include_directories(rosegold_jni PRIVATE ${CMAKE_SOURCE_DIR})
find_library(log-lib log)
# Link by soname. A full IMPORTED path is recorded in DT_NEEDED and fails on device.
target_link_options(rosegold_jni PRIVATE "-L${CMAKE_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}")
target_link_libraries(rosegold_jni rosegold ${log-lib})
"#;

const ANDROID_JNI: &str = r#"#include "rosegold.h"

#include <jni.h>
#include <stdlib.h>
#include <string.h>

static char *g_log = NULL;
static size_t g_log_len = 0;
static JavaVM *g_vm = NULL;
static jobject g_activity = NULL;

static JNIEnv *jni_env(void) {
    JNIEnv *env = NULL;
    if (g_vm == NULL) {
        return NULL;
    }
    if ((*g_vm)->GetEnv(g_vm, (void **)&env, JNI_VERSION_1_6) != JNI_OK) {
        if ((*g_vm)->AttachCurrentThread(g_vm, &env, NULL) != JNI_OK) {
            return NULL;
        }
    }
    return env;
}

static void call_void(const char *name, const char *sig, jlong id) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, name, sig);
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    (*env)->CallVoidMethod(env, g_activity, method, id);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionClear(env);
    }
}

static char g_clip[4096];

static const char *ui_clip_get(void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring text;
    const char *chars;
    (void) user;
    g_clip[0] = '\0';
    if (env == NULL || g_activity == NULL) {
        return g_clip;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformClipGet", "()Ljava/lang/String;");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return g_clip;
    }
    text = (jstring) (*env)->CallObjectMethod(env, g_activity, method);
    if (text == NULL) {
        return g_clip;
    }
    chars = (*env)->GetStringUTFChars(env, text, NULL);
    if (chars != NULL) {
        strncpy(g_clip, chars, sizeof(g_clip) - 1);
        g_clip[sizeof(g_clip) - 1] = '\0';
        (*env)->ReleaseStringUTFChars(env, text, chars);
    }
    return g_clip;
}

static void ui_clip_set(const char *text, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring value;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformClipSet", "(Ljava/lang/String;)V");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    value = (*env)->NewStringUTF(env, text == NULL ? "" : text);
    (*env)->CallVoidMethod(env, g_activity, method, value);
    (*env)->DeleteLocalRef(env, value);
}

static void ui_notify(const char *title, const char *body, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring title_s;
    jstring body_s;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformNotify", "(Ljava/lang/String;Ljava/lang/String;)V");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    title_s = (*env)->NewStringUTF(env, title == NULL ? "" : title);
    body_s = (*env)->NewStringUTF(env, body == NULL ? "" : body);
    (*env)->CallVoidMethod(env, g_activity, method, title_s, body_s);
    (*env)->DeleteLocalRef(env, title_s);
    (*env)->DeleteLocalRef(env, body_s);
}

static void ui_haptic(const char *kind, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring text;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformHaptic", "(Ljava/lang/String;)V");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    text = (*env)->NewStringUTF(env, kind == NULL ? "" : kind);
    (*env)->CallVoidMethod(env, g_activity, method, text);
    (*env)->DeleteLocalRef(env, text);
}

static void ui_share(const char *text, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring value;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformShare", "(Ljava/lang/String;)V");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    value = (*env)->NewStringUTF(env, text == NULL ? "" : text);
    (*env)->CallVoidMethod(env, g_activity, method, value);
    (*env)->DeleteLocalRef(env, value);
}

static int32_t ui_safe(const char *edge, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring value;
    jint inset;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return 0;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformSafe", "(Ljava/lang/String;)I");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return 0;
    }
    value = (*env)->NewStringUTF(env, edge == NULL ? "" : edge);
    inset = (*env)->CallIntMethod(env, g_activity, method, value);
    (*env)->DeleteLocalRef(env, value);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionClear(env);
        return 0;
    }
    return inset;
}

static char g_perm[32];

static const char *ui_permission_call(const char *method_name, const char *name) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring arg;
    jstring text;
    const char *chars;
    strncpy(g_perm, "unknown", sizeof(g_perm) - 1);
    g_perm[sizeof(g_perm) - 1] = '\0';
    if (env == NULL || g_activity == NULL) {
        return g_perm;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, method_name, "(Ljava/lang/String;)Ljava/lang/String;");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return g_perm;
    }
    arg = (*env)->NewStringUTF(env, name == NULL ? "" : name);
    text = (jstring) (*env)->CallObjectMethod(env, g_activity, method, arg);
    (*env)->DeleteLocalRef(env, arg);
    if (text == NULL) {
        return g_perm;
    }
    chars = (*env)->GetStringUTFChars(env, text, NULL);
    if (chars != NULL) {
        strncpy(g_perm, chars, sizeof(g_perm) - 1);
        g_perm[sizeof(g_perm) - 1] = '\0';
        (*env)->ReleaseStringUTFChars(env, text, chars);
    }
    (*env)->DeleteLocalRef(env, text);
    return g_perm;
}

static const char *ui_permission(const char *name, void *user) {
    (void) user;
    return ui_permission_call("platformPermission", name);
}

static const char *ui_request_permission(const char *name, void *user) {
    (void) user;
    return ui_permission_call("platformRequestPermission", name);
}

static int32_t ui_appearance(void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    (void) user;
    if (env == NULL || g_activity == NULL) {
        return 0;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "platformDark", "()Z");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return 0;
    }
    return (*env)->CallBooleanMethod(env, g_activity, method) ? 1 : 0;
}

static void ui_open(int64_t id, const char *title, int32_t w, int32_t h, void *user) {
    (void)title;
    (void)w;
    (void)h;
    (void)user;
    call_void("onUiOpen", "(J)V", (jlong)id);
}

static void ui_close(int64_t id, void *user) {
    (void)user;
    call_void("onUiClose", "(J)V", (jlong)id);
}

static void ui_begin(int64_t id, void *user) {
    (void)user;
    call_void("onUiBegin", "(J)V", (jlong)id);
}

static void ui_end(int64_t id, void *user) {
    (void)user;
    call_void("onUiEnd", "(J)V", (jlong)id);
}

static void ui_widget(int64_t id, const char *kind, int32_t x, int32_t y, int32_t w, int32_t h, const char *text, int32_t value, void *user) {
    JNIEnv *env = jni_env();
    jclass cls;
    jmethodID method;
    jstring kind_s;
    jstring text_s;
    (void)id;
    (void)user;
    if (env == NULL || g_activity == NULL) {
        return;
    }
    cls = (*env)->GetObjectClass(env, g_activity);
    method = (*env)->GetMethodID(env, cls, "onUiWidget", "(Ljava/lang/String;IIIILjava/lang/String;I)V");
    if (method == NULL) {
        (*env)->ExceptionClear(env);
        return;
    }
    kind_s = (*env)->NewStringUTF(env, kind == NULL ? "" : kind);
    text_s = (*env)->NewStringUTF(env, text == NULL ? "" : text);
    (*env)->CallVoidMethod(env, g_activity, method, kind_s, x, y, w, h, text_s, value);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionClear(env);
    }
    (*env)->DeleteLocalRef(env, kind_s);
    (*env)->DeleteLocalRef(env, text_s);
}

static void append_log(const char *text, void *user) {
    size_t add;
    char *next;
    (void) user;
    if (text == NULL) {
        return;
    }
    add = strlen(text);
    next = (char *) realloc(g_log, g_log_len + add + 1);
    if (next == NULL) {
        return;
    }
    g_log = next;
    memcpy(g_log + g_log_len, text, add);
    g_log_len += add;
    g_log[g_log_len] = '\0';
}

JNIEXPORT void JNICALL
Java_{{JNI}}_MainActivity_nativeAddFile(JNIEnv *env, jobject thiz, jstring path, jstring source) {
    const char *path_c;
    const char *source_c;
    (void) thiz;
    path_c = (*env)->GetStringUTFChars(env, path, NULL);
    source_c = (*env)->GetStringUTFChars(env, source, NULL);
    rosegold_add_file(path_c, source_c);
    (*env)->ReleaseStringUTFChars(env, path, path_c);
    (*env)->ReleaseStringUTFChars(env, source, source_c);
}

JNIEXPORT jstring JNICALL
Java_{{JNI}}_MainActivity_nativeRun(JNIEnv *env, jobject thiz, jstring source, jstring filename) {
    const char *source_c;
    const char *filename_c;
    int32_t rc;
    const char *err;
    jstring result;
    (void) thiz;
    free(g_log);
    g_log = NULL;
    g_log_len = 0;
    rosegold_set_output_callback(append_log, NULL);
    source_c = (*env)->GetStringUTFChars(env, source, NULL);
    filename_c = (*env)->GetStringUTFChars(env, filename, NULL);
    rc = rosegold_run_source(source_c, filename_c);
    (*env)->ReleaseStringUTFChars(env, source, source_c);
    (*env)->ReleaseStringUTFChars(env, filename, filename_c);
    rosegold_set_output_callback(NULL, NULL);
    if (rc != 0) {
        err = rosegold_last_error();
        if (err != NULL && err[0] != '\0') {
            append_log(err, NULL);
        }
    }
    if (g_log == NULL) {
        result = (*env)->NewStringUTF(env, rosegold_last_output());
    } else {
        result = (*env)->NewStringUTF(env, g_log);
    }
    return result;
}

JNIEXPORT void JNICALL
Java_{{JNI}}_MainActivity_nativeSetHost(JNIEnv *env, jobject thiz) {
    (*env)->GetJavaVM(env, &g_vm);
    if (g_activity != NULL) {
        (*env)->DeleteGlobalRef(env, g_activity);
    }
    g_activity = (*env)->NewGlobalRef(env, thiz);
    rosegold_ui_set_host(ui_open, ui_close, ui_begin, ui_widget, ui_end, NULL);
    rosegold_ui_set_platform(ui_clip_get, ui_clip_set, ui_notify, ui_appearance, NULL);
    rosegold_ui_set_mobile(ui_haptic, ui_share, ui_safe, ui_permission, ui_request_permission, NULL);
}

JNIEXPORT void JNICALL
Java_{{JNI}}_MainActivity_nativeLifecycle(JNIEnv *env, jobject thiz, jstring state) {
    const char *text;
    (void) thiz;
    if (state == NULL) {
        return;
    }
    text = (*env)->GetStringUTFChars(env, state, NULL);
    rosegold_ui_lifecycle(text);
    (*env)->ReleaseStringUTFChars(env, state, text);
}

JNIEXPORT jint JNICALL
Java_{{JNI}}_MainActivity_nativeBack(JNIEnv *env, jobject thiz) {
    (void) env;
    (void) thiz;
    return rosegold_ui_back();
}

JNIEXPORT jint JNICALL
Java_{{JNI}}_MainActivity_nativeTick(JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    return rosegold_ui_tick();
}

JNIEXPORT jint JNICALL
Java_{{JNI}}_MainActivity_nativeAlive(JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    return rosegold_ui_alive();
}

JNIEXPORT jstring JNICALL
Java_{{JNI}}_MainActivity_nativeOutput(JNIEnv *env, jobject thiz) {
    (void)thiz;
    return (*env)->NewStringUTF(env, rosegold_last_output());
}

JNIEXPORT void JNICALL
Java_{{JNI}}_MainActivity_nativeEvent(JNIEnv *env, jobject thiz, jint kind, jlong id, jint a, jint b) {
    (void)env;
    (void)thiz;
    rosegold_ui_event(kind, id, a, b, NULL);
}
"#;
