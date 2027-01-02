# Mobile support

This page covers the embeddable iOS and Android runtime and the app templates from `rg mobile new`. A generated app draws `std.view` and visible `std.ui` windows with UIKit on iOS and Android Views on Android.

## What works

| Piece | iOS | Android |
| --- | --- | --- |
| Parser, checker, tree-walk interpreter, bytecode VM | yes | yes |
| Embeddable C ABI (`librosegold.a` / `.so`) | yes | yes |
| Embedded `builtin/std` and TerraLite | yes | yes |
| `print`, `std.io` on the embed virtual filesystem | yes | yes |
| `ui.platform()` / `os.platform()` | `ios` | `android` |
| `os.family()` | `unix` | `unix` |
| `os.arch()` | `aarch64` or `x86_64` | `aarch64`, `x86_64`, or `arm` |
| `ui.kind()` | `mobile` | `mobile` |
| Hidden `std.ui` software windows | yes | yes |
| `ui.backend()` | `uikit` when the host is registered, otherwise `none` | `android` when the host is registered, otherwise `none` |
| `ui.supports("visible")` | true when the host is registered | true when the host is registered |
| Visible windows | UIKit controls | Android views |
| `process.run` / `process.run_opts` | throws `process.run is not available on iOS` | throws `process.run is not available on Android` |
| `std.audio` playback | throws `std.audio is not available on ios` | throws `std.audio is not available on android` |
| `std.http` | Foundation | POSIX sockets |
| LLVM `rg llvm --target … --link` | needs Xcode on macOS | needs the Android NDK |

`os.platform()` and `ui.platform()` both return `"ios"` or `"android"` on those hosts. `os.family()` is `"unix"`. Host apps can also call the C ABI `rosegold_platform()`.

## Build the library

From a clone of this repository:

```bash
cargo build -p rosegold-embed --release
```

That produces a host static library and shared library under `target/release/` (`librosegold.a` and `librosegold.so`, `.dylib`, or `rosegold.dll`). The generated header is [`crates/rosegold-embed/include/rosegold.h`](../crates/rosegold-embed/include/rosegold.h). `build.rs` also copies it to the crate `OUT_DIR`.

### iOS

Needs macOS and Xcode.

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
cargo build -p rosegold-embed --release --target aarch64-apple-ios
cargo build -p rosegold-embed --release --target aarch64-apple-ios-sim
cargo build -p rosegold-embed --release --target x86_64-apple-ios
```

Link a host app against `librosegold.a` and add `-lc++ -liconv -framework Foundation`. Prefer the static library on iOS.

### Android

Needs the Android NDK. Set `ANDROID_NDK_HOME` (or `ANDROID_NDK_ROOT`). API 24 is the default.

```bash
rustup target add aarch64-linux-android x86_64-linux-android armv7-linux-androideabi
# Point CC_* / AR_* / CARGO_TARGET_*_LINKER at the NDK clang wrappers, then:
cargo build -p rosegold-embed --release --target aarch64-linux-android
cargo build -p rosegold-embed --release --target x86_64-linux-android
cargo build -p rosegold-embed --release --target armv7-linux-androideabi
```

CI sets those variables from the NDK prebuilt toolchain. A shared library `librosegold.so` is also produced for each Android target.

## C ABI

The ABI is C so Swift, Objective-C, Kotlin/JNI, and C hosts can call it. All strings are UTF-8 and NUL-terminated. Pointers returned by `rosegold_last_error`, `rosegold_last_output`, `rosegold_platform`, and `rosegold_version` stay valid until the next call on the same thread.

```c
#include "rosegold.h"
#include <stdio.h>

static void on_print(const char *text, void *user) {
    (void)user;
    fputs(text, stdout);
}

int main(void) {
    rosegold_set_output_callback(on_print, NULL);
    if (rosegold_run_source("fn main(): Int {\n    print(\"hello\");\n    return 0;\n}\n", "hello.rg") != 0) {
        fprintf(stderr, "%s\n", rosegold_last_error());
        return 1;
    }
    return rosegold_last_exit_code();
}
```

| Function | Role |
| --- | --- |
| `rosegold_run_source(source, filename)` | Parse, check, and run source. Returns `0` on success |
| `rosegold_run_file(path)` | Read a host file and run it. Sibling `.rg` files in the same directory are mounted |
| `rosegold_set_output_callback(cb, user)` | Live `print` chunks. Pass `NULL` to clear |
| `rosegold_last_error()` | Last failure message, or `""` |
| `rosegold_last_output()` | Captured `print` output of the last run |
| `rosegold_last_exit_code()` | `main`'s `Int`, or `1` after a failure |
| `rosegold_add_file(path, source)` | Mount an extra virtual file such as `/app/lib.rg` |
| `rosegold_reset()` | Drop host-added files |
| `rosegold_platform()` | `ios`, `android`, `linux`, `macos`, `windows`, or `web` |
| `rosegold_version()` | Crate version |
| `rosegold_ui_set_host(...)` | Register UIKit or Android View callbacks |
| `rosegold_ui_event(...)` | Queue a pointer or key event |
| `rosegold_ui_tick()` | Poll events and redraw. Returns 1 while a window stays open |
| `rosegold_ui_alive()` | 1 while a native window stays open |
| `rosegold_ui_set_mobile(...)` | Register mobile extras callbacks |
| `rosegold_ui_lifecycle(state)` | Queue `background` or `foreground` |
| `rosegold_ui_back()` | 1 when the back handler consumes the press |

The runtime embeds the standard library, so a mobile app does not need to ship `builtin/` next to the binary. Guest `std.io` stays on the virtual `/app` tree. `os.exit`, `os.chdir`, `os.set_env`, and `os.remove_env` throw while the C ABI is running a program. `os.env` is empty, and `os.get_env` / `os.has_env` (and `process.env` / `process.has_env`) do not read the host environment.

### Swift

```swift
rosegold_set_output_callback({ text, _ in
    if let text { print(String(cString: text), terminator: "") }
}, nil)
let rc = "fn main(): Int {\n    print(\"hello\");\n    return 0;\n}\n".withCString { src in
    "hello.rg".withCString { name in
        rosegold_run_source(src, name)
    }
}
```

### Kotlin / JNI

Load `librosegold.so` and declare `external` functions that match the header (`runSource`, `lastError`, and the rest). Keep the output callback on a JNI global ref for the duration of the run.

## LLVM triples

`rg llvm --target <triple> --link file.rg -o out` cross-links when the matching SDK or NDK clang is available. `--run` is refused for a foreign triple.

| Triple | Clang | Requirement |
| --- | --- | --- |
| `aarch64-apple-ios` | `arm64-apple-ios` | macOS, Xcode, iPhoneOS SDK |
| `aarch64-apple-ios-sim` | `arm64-apple-ios-simulator` | macOS, Xcode, iPhoneSimulator SDK |
| `x86_64-apple-ios` | `x86_64-apple-ios-simulator` | macOS, Xcode, iPhoneSimulator SDK |
| `aarch64-linux-android` | NDK `aarch64-linux-android24-clang` | `ANDROID_NDK_HOME` |
| `x86_64-linux-android` | NDK `x86_64-linux-android24-clang` | `ANDROID_NDK_HOME` |
| `armv7-linux-androideabi` | NDK `armv7a-linux-androideabi24-clang` | `ANDROID_NDK_HOME` |

Override the Android API level with `ROSEGOLD_ANDROID_API`. iOS links Foundation for HTTP and does not link AppKit. Android LLVM binaries use the software UI backend and refuse process spawn the same way the interpreter does.

This step does not produce an `.ipa` or `.apk`, and it does not run the LLVM binary on a device. Use `--link -o` and package the result with the platform tools.

## Host smoke

```bash
cargo build -p rosegold-embed
cc -std=c11 -I crates/rosegold-embed/include -o /tmp/rg-embed-smoke \
  crates/rosegold-embed/smoke/host_smoke.c target/debug/librosegold.a -lpthread -ldl -lm
/tmp/rg-embed-smoke
```

CI builds the iOS and Android libraries, runs this smoke on the host, and runs a simulator smoke on macOS when the iOS simulator is available.

## App templates

`rg mobile new <name>` writes a project with `main.rg`, an iOS Xcode app, and an Android Gradle app. Pass `--ios` or `--android` to scaffold only one host. The sample `main.rg` is a `std.view` counter. Both hosts call the C ABI, load the project's `.rg` sources from app resources, register the native UI host, and run `main` at startup. Labels become `UILabel` or `TextView`, buttons become `UIButton` or `Button`, and text fields, switches, and sliders use the matching native controls. The runtime library already embeds `builtin/`; the templates also copy that tree into the app resources.

```bash
rg mobile new Hello
cd Hello
rg mobile build
```

`rg mobile build` finds the RoseGold toolchain (`ROSEGOLD_HOME`, or a parent directory that contains `crates/rosegold-embed`), rebuilds the runtime libraries, and copies them into `ios/libs` and `android/app/src/main/jniLibs`. It also refreshes the bundled `.rg` sources from the project.

iOS needs macOS and Xcode:

```bash
rg mobile build --ios
xcodebuild -project ios/Hello.xcodeproj -scheme Hello -sdk iphonesimulator -configuration Debug CODE_SIGNING_ALLOWED=NO build
```

Android needs the SDK, NDK, and JDK 17 or newer:

```bash
rg mobile build --android
cd android && gradle assembleDebug
```

`view.run` mounts the tree and returns, the same way the web host does. The template then calls `rosegold_ui_tick` so taps redraw the native controls. A failed run shows `rosegold_last_error`. A host that does not register `rosegold_ui_set_host` still gets the earlier behavior: `ui.backend()` is `none` and a visible `ui.open` throws `std.ui mobile backend is not available`.

The sample app imports `ui.mobile`, prints the top safe-area inset, and registers lifecycle and back handlers. `import ui.mobile` is optional. Calls throw when the host has not registered the mobile callbacks. iOS asks for notification, camera, and photo permission only when the program calls `request_permission`. Android declares those permissions and `VIBRATE`, and posts notifications on the `rosegold` channel.

## Later steps

- Mobile audio (AVAudioSession, AAudio)
- Device packaging and store builds
- LLVM-native mobile binaries still use the software framebuffer. The app templates run the interpreter through the C ABI.
