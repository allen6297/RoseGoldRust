# `std.ui`

`std.ui` is the shared desktop UI crate. Programs keep using the same widgets, windows, and callbacks on every host. A backend layer under that API opens native windows. The default backend is Win32 on Windows, X11 on Linux, AppKit (`cocoa`) on macOS, and `web` in the browser. Hidden windows always use the software framebuffer.

`std.view` is the declarative layer on top of these widgets. See `docs/ui-framework.md`. Phase 1 is `examples/view_counter.rg`. Phase 2 is `examples/view_settings.rg`. Phase 3 is `examples/view_todos.rg`. Phase 5 is `examples/view_sugar.rg`.

The existing `std.ui` surface stays in place: `open`, `open_hidden`, `Window`, `Label`, `Button`, `TextField`, `Checkbox`, `Slider`, `Canvas`, `ImageView`, `VStack`, `HStack`, `ScrollView`, `LazyColumn`, signals, and the test helpers (`click_at`, `key_at`, and the rest).

## Backend selection

The active backend is chosen in this order:

1. `ui.use(name)` or `ui.use_backend(name)` in the program, before any window is open
2. CLI `--ui name` on `rg run`, `rg test`, and `rg llvm --run`
3. Environment variable `RG_UI_BACKEND`
4. The platform default

`none` and `headless` select the software backend. `RG_UI_HEADLESS=1` still refuses a visible window.

```rg
import ui;

fn main(): Int {
    print(ui.backend());
    print(ui.supports("visible"));
    var w = try ui.open_hidden("demo", 240, 160);
    w.close();
    return 0;
}
```

| Call | Role |
| --- | --- |
| `ui.backend()` | Window backend: `win32`, `x11`, `cocoa`, `web`, `gpui`, `uikit`, `android`, or `none`. This is not `sys.backend()` |
| `ui.platform()` | `windows`, `linux`, `macos`, `ios`, `android`, or `web`. Same OS as `os.platform()`, except the browser reports `web` while `os.platform()` reports `wasm` |
| `ui.kind()` | `desktop`, `mobile`, or `web` |
| `ui.supports(feature)` | Capability query for the active window backend |
| `ui.use(name)` | Select a backend. Throws when the name is unknown, the backend is not on this host, or a window is still open |
| `ui.backends()` | Names this host can select |

`ui.supports` accepts `hidden`, `visible`, `windows`, `widgets`, `canvas`, `images`, `layout`, `clipboard`, `cursor`, `web`, `events`, `keys`, `mouse`, `resize`, `close`, `list`, `appearance`, `file_dialog`, `notify`, `haptic`, `share`, `safe_area`, `permission`, `lifecycle`, `back`, `tray`, `taskbar`, `jump_list`, `toast_action`, `menu_bar`, `dock`, `vibrancy`, `window_style`, `web_storage`, `web_routing`, and `dom_escape`.

## Mobile extras

`import ui.mobile` loads the optional mobile module. Each call throws a clear error when `ui.supports` is false for that feature.

| Call | Role |
| --- | --- |
| `mobile.haptic(kind)` | Haptic. `kind` is `light`, `medium`, `heavy`, `success`, `warning`, or `error` |
| `mobile.share(text)` | System share sheet |
| `mobile.safe_area(edge)` / `safe_top` / `safe_bottom` / `safe_left` / `safe_right` | Safe-area inset in pixels |
| `mobile.permission(name)` | `granted`, `denied`, or `unknown`. `name` is `notifications`, `camera`, or `photos` |
| `mobile.request_permission(name)` | Shows the system prompt when the status is unknown. The prompt is asynchronous |
| `mobile.on_lifecycle(handler)` | Calls `handler` with `background` or `foreground` |
| `mobile.on_back(handler)` | Android back button. The handler returns true to consume the press |

Unavailable calls throw `haptics are not available`, `share is not available`, `safe area is not available`, `permissions are not available`, `lifecycle events are not available`, or `back button is not available`.

## Desktop and web modules

Optional modules follow the same pattern as `ui.mobile`. Import the module for the host, check `ui.supports`, and catch the unavailable error on every other platform. `Window.poll` delivers tray, menu, Dock, toast, and route events.

| Module | Calls | Available when |
| --- | --- | --- |
| `ui.windows` | `tray`, `tray_menu`, `on_tray`, `tray_clear`, `taskbar_progress`, `taskbar_state`, `taskbar_badge`, `toast`, `toast_actions`, `on_toast`, `jump_list` | Windows desktop. Taskbar progress needs a window |
| `ui.macos` | `menu_bar`, `menu_item`, `on_menu`, `menu_clear`, `dock_badge`, `dock_menu`, `on_dock`, `titlebar_transparent`, `vibrancy` | macOS desktop. Titlebar and vibrancy need a window |
| `ui.linux` | `tray`, `tray_menu`, `on_tray`, `tray_clear`, `notify` | Linux session bus. Tray needs `org.kde.StatusNotifierWatcher`. Notifications use `org.freedesktop.Notifications` |
| `ui.web` | `path`, `go`, `replace`, `on_route`, `storage_get`, `storage_set`, `storage_remove`, `dom_create`, `dom_text`, `dom_attr`, `dom_remove` | Browser wasm host |

Menu and jump-list labels are newline-separated strings. A jump-list item relaunches the program with no extra arguments, so a label is display text and is not passed on the command line. Windows toast actions are shown on the toast. A click is delivered only if the host can observe it. The DOM escape hatch creates elements under `#rg-ui-escape`, sets text with `textContent`, and accepts only a fixed tag list plus `class`, `title`, `role`, `hidden`, `aria-*`, and `data-*`. It rejects event-handler attributes and `javascript:` values.

`view.bind_route(stack)` writes `#/depth` when a `NavigationStack` pushes or pops, and pops the stack when the browser goes back. It does nothing when `ui.supports("web_routing")` is false.

The native Wayland window backend is still a remaining item. Linux windows continue to use X11, including XWayland.

## Clipboard, dialogs, notifications, and appearance

| Call | Role |
| --- | --- |
| `ui.clipboard_get()` / `ui.clipboard_set(text)` | Clipboard text. A desktop backend also reads and writes the system clipboard when that clipboard is available. Headless sessions keep the text in memory |
| `ui.open_file(title)` / `ui.save_file(title, suggested)` | Native file dialog. Returns the chosen host path, or `""` if the user cancels. Throws `file dialogs are not available` when `ui.supports("file_dialog")` is false |
| `ui.notify(title, body)` | System notification. Throws `notifications are not available` when `ui.supports("notify")` is false |
| `ui.appearance()` / `ui.dark()` | `light` or `dark`, and whether the appearance is dark |
| `ui.on_appearance(handler)` | Calls `handler` with the new appearance. `Window.poll` checks for a change |

A file dialog returns the path the user chose. It does not copy the file into the sandbox. `io.read_text` and `io.write_text` still reject a path outside the sandbox. `RG_UI_DIALOG_PATH` makes both dialogs return that path, which tests use instead of opening a window. `RG_UI_APPEARANCE=dark` or `light` overrides detection.

Win32 uses the Windows clipboard, a file dialog, a toast, and the AppsUseLightTheme setting. AppKit uses `pbcopy` / `pbpaste`, an `osascript` file dialog and notification, and `AppleInterfaceStyle`. X11 uses `xclip` or `wl-clipboard` when those tools are installed, `zenity` or `kdialog` for file dialogs, `notify-send` for notifications, and the GNOME color-scheme setting. The web backend reads `prefers-color-scheme`, keeps a clipboard cache and also calls `navigator.clipboard`, and posts a `Notification` when the page allows it. Web file dialogs are not available. UIKit and Android use the host pasteboard, appearance, and a notification or toast after the template registers the platform callbacks. Mobile file dialogs are not in this step. GPUI uses the same OS services as the desktop host.

`sys.backend()` reports the language runtime: `vm`, `interpreter`, `llvm`, or `wasm`. `os.platform()` reports the operating system: `windows`, `linux`, `macos`, or `wasm`. `ui.backend()` and `ui.supports` describe the window host. A program can print all three without mixing those names.

`gpui` is an optional backend. Build it with `cargo build -p rosegold-cli --features ui-gpui`. Then select it with `--ui gpui`, `RG_UI_BACKEND=gpui`, or `ui.use("gpui")`. A default `rg` build does not include GPUI. Selecting it throws `ui backend gpui is not available; build rg with --features ui-gpui`.

The GPUI backend uses GPUI 0.3, `gpui_platform` 0.3, and `gpui-component` 1.2.0, with Wayland and X11 on Linux. A visible window is drawn with GPUI text, themed `gpui-component` buttons and checkboxes, and GPUI flex layout for `column`, `row`, and `stack`. Canvas fills, strokes, lines, and text use GPUI paint primitives. The window follows the system light or dark appearance. Hit testing and `std.ui` events still use the shared widget tree, so `Button.clicked` and the other callbacks stay the same. `ui.backend()` is `gpui`. Set `GPUI_HEADLESS=1` to open GPUI windows without a display server. LLVM-native builds do not include this backend.

Later optional backends (UIKit, Android views) plug into the same selection path. They are not in this release.

## Layout

| Constructor | Type | Notes |
| --- | --- | --- |
| `ui.column(spacing)` | `VStack` | Top to bottom |
| `ui.row(spacing)` | `HStack` | Left to right |
| `ui.stack()` | `Stack` | Overlay. Later children paint on top |

`VStack`, `HStack`, and `Stack` have `spacing` (where it applies), `pad`, and `align`. `align` is `fill`, `leading`, `center`, or `trailing`. `padding(n)` still wraps any widget.

## Widgets and events

`Label`, `Button`, `TextField`, `Checkbox`, `Toggle`, `Slider`, `ImageView`, `Canvas`, `ScrollView`, and `LazyColumn` keep their current constructors and signals. `Button.clicked`, `TextField.changed` / `submitted`, `Checkbox.changed`, `Slider.changed`, and `Canvas.redraw` are the widget event hooks.

`Window` also emits `clicked(x, y)`, `keyed(code, text)`, `mouse(x, y)`, `resized(w, h)`, and `closed()`. These fire for hidden windows when tests call `click_at`, `key_at`, `hover_at`, and `set_size`, and for visible windows when the native backend delivers the same events.

`Canvas.redraw` receives the window id and the canvas box. Draw with `ui.fill`, `ui.stroke_rect`, `ui.line`, and `ui.draw_text`.

## Browser

The wasm build uses the `web` backend. A visible `ui.open` creates a panel in the page. The title bar and the common widgets (`Label`, `Button`, `Checkbox`, `Slider`) are DOM elements. `Canvas` drawing and the rest of the software widgets paint onto a `<canvas>` in that panel. Hidden windows still use the software framebuffer and do not create a panel.

`ui.backend()` is `web`. `ui.supports("visible")` and `ui.supports("web")` are true. `ui.use("canvas")` selects the same backend. The playground shows the panel in the Window output area. `rg web` bundles do the same. `Window.run` paints the panel and returns so the page can keep delivering clicks and keys.

## Mobile

On iOS the window backend is `uikit`. On Android it is `android`. The `rg mobile new` host registers native callbacks, and a visible window is drawn with `UILabel`, `UIButton`, `UITextField`, `UISwitch`, and `UISlider`, or the matching Android views. `ui.supports("visible")` is true after that host is registered. `view.run` mounts the tree and returns so the host can deliver taps through `rosegold_ui_tick`. A process that never registers the host keeps `ui.backend()` as `none`, and a visible `ui.open` throws `std.ui mobile backend is not available`.

After the host registers `rosegold_ui_set_mobile`, `ui.supports` reports `haptic`, `share`, `safe_area`, `permission`, and `lifecycle`. Android also reports `back`. iOS uses `UIImpactFeedbackGenerator`, `UIActivityViewController`, safe-area insets, and the notification, camera, and photo permission prompts. Android uses a vibration, `ACTION_SEND`, window insets, runtime permissions, a notification channel, and the back button. `ui.notify` posts a system notification on Android when notification permission is granted.

## Internals

The runtime backend trait creates a native window, presents the software framebuffer, and pumps events. The interpreter, bytecode VM, and LLVM-native builds all call that trait. Widget layout and drawing stay in `builtin/std/ui`.
