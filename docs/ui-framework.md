# Declarative UI framework

This document is the design for `std.view`. Phases 1 through 6 are implemented. Phase 4 lifecycle shipped with navigation. The goal is a SwiftUI-style layer on top of the unified `std.ui` backends: Win32, AppKit, X11, web, optional GPUI, UIKit, and Android Views.

Phase 1 ships `Node`, `Text`, `view.vstack`, `view.hstack`, `view.zstack`, `view.button`, `view.spacer`, the modifiers `padding`, `font`, `foreground`, `background`, and `frame`, and `view.run`. Phase 2 adds `view.text_field`, `view.toggle`, `view.slider`, `Image`, `List`, `ForEach`, `BindingString`, `BindingBool`, `BindingInt`, `view.bind_text`, `view.bind_toggle`, `view.bind_slider`, `view.set_int`, `view.set_string`, `view.set_bool`, and `view.observe`. A view is a struct with `body(self): Node`. Fields on that struct are the state. A button action assigns those fields. `view.run` calls `body` again. When the tree shape matches, it patches the existing `std.ui` widgets in place. When the shape changes, it rebuilds them. `import ui` already defines `Button`, `VStack`, `HStack`, `Spacer`, `TextField`, `Toggle`, and `Slider`, so those views are built with module functions. `Text { text: "Hi" }`, `Image { kind: "image", path: "dot.png" }`, `List {}`, and `ForEach { kind: "foreach", items: items, row: ... }` are class literals. No new language syntax was required.

`std.view` also exposes `view.appearance`, `view.dark`, `view.on_appearance`, `view.clipboard_get`, and `view.clipboard_set`. File dialogs and notifications stay on `std.ui`, because they are host services rather than views. A dialog returns the user-chosen host path. Reading or writing that path still goes through the sandbox.

`view.on_back` registers the Android back handler. `Node.safe_area` and `view.safe_area` add the largest safe-area inset as padding. Both are no-ops, or throw, on hosts without those mobile features. Haptics, share, and permission prompts stay on `ui.mobile`.

`view.bind_route(stack)` hooks a `NavigationStack` to browser history when `ui.supports("web_routing")` is true. Push and pop write `#/depth`. The browser back button pops the stack. Desktop tray, Dock, and storage APIs stay on `ui.windows`, `ui.macos`, `ui.linux`, and `ui.web`.

Existing `std.ui` programs stay valid. `std.view` builds those widgets. It does not replace `ui.open`, `Window`, `Label`, `Button`, or the current signals.

RoseGold has structs, classes, traits, signals, and `fn` lambdas. Phase 5 adds trailing closures, `@State`, `@Binding`, `$name`, and result-builder blocks. The method-and-`add` spelling still works. Struct literals and return types use the imported name: `Text { text: "Hi" }`, not `view.Text { text: "Hi" }`. A qualified name such as `view.Node` is not valid in a return type. Module functions such as `view.run` stay qualified after `import view`.

Examples below use current syntax unless a block is marked **proposed syntax**.

## Views

A view is a struct with a `body` method. The runtime calls `body`, then lays out and draws the returned tree. RoseGold cannot import a trait today (`from ui import Widget` is `no export`), and `impl view.View` does not parse, so the first API recognizes a view by that `body` method instead of a trait impl. A primitive view such as `Text` has no children. A composed view returns stacks and controls.

```rg
import view;
from view import Node;
from view import Text;

struct Greeting {
    name: String;

    fn body(self): Node {
        return Text { text: f"Hello {name}" };
    }
}

fn main(): Int {
    return 0;
}
```

`Node` is the erased tree node. Primitive views and stacks convert into it. A composed view is also a node, so views nest.

```rg
import view;
from view import Node;
from view import Text;
from view import VStack;

struct Greeting {
    name: String;
}

fn body(): Node {
    var col = VStack { spacing: 8 };
    col.add(Text { text: "Title" });
    col.add(Text { text: "Ada" });
    return col;
}

fn main(): Int {
    return 0;
}
```

A result builder lists children after a call. `import ui` already owns `VStack`, so the stack call is `view.vstack`. Semicolons match the rest of the language.

```rg
import view;
from view import Node;
from view import Text;

fn body(): Node {
    return view.vstack(8) {
        view.text("Hello");
        Text { text: "Ada" };
    };
}

fn main(): Int {
    return 0;
}
```

## Stacks and lists

| View | Role | Maps to `std.ui` |
| --- | --- | --- |
| `VStack` | Top to bottom | `VStack` / `ui.column` |
| `HStack` | Left to right | `HStack` / `ui.row` |
| `ZStack` | Overlay, later children on top | `Stack` / `ui.stack` |
| `Spacer` | Flexible empty space | a flex child with no paint |
| `List` | Scrolling column of rows | `ScrollView` around a `VStack` |
| `ForEach` | One child per item | repeated children inside the parent stack |

```rg
from view import Node;
from view import Text;
from view import VStack;
from view import HStack;
from view import Spacer;
from view import List;

fn body(name: String, items: Array[String]): Node {
    var row = HStack { spacing: 8 };
    row.add(Text { text: "Name" });
    row.add(Spacer {});
    row.add(Text { text: name });
    var list = List {};
    var i = 0;
    while (i < len(items)) {
        list.add(Text { text: items[i] });
        i = i + 1;
    }
    var col = VStack { spacing: 8 };
    col.add(row);
    col.add(list);
    return col;
}

fn main(): Int {
    return 0;
}
```

`ForEach` takes the array and a row builder. Current syntax passes the builder as a lambda:

```rg
from view import Node;
from view import Text;
from view import ForEach;

fn body(items: Array[String]): Node {
    return ForEach {
        items: items,
        row: fn (item: String): Node {
            return Text { text: item };
        }
    };
}

fn main(): Int {
    return 0;
}
```

A trailing closure writes the same row as `view.foreach(items) fn (item: String): Node { ... };`. The lambda is the last argument.

## Controls

| View | Role | Maps to `std.ui` |
| --- | --- | --- |
| `Text` | Read-only label | `Label` |
| `Button` | Tap action | `Button`, `clicked` |
| `TextField` | Editable text | `TextField`, `changed` and `submitted` |
| `Toggle` | On or off | `Toggle`, `changed` |
| `Slider` | Numeric range | `Slider`, `changed` |
| `Image` | Image from a path | `ImageView` |

The shipped spellings are `view.text_field`, `view.toggle`, `view.slider`, and `Image { kind: "image", path: "..." }`. The class-literal names `TextField`, `Toggle`, and `Slider` stay reserved by `std.ui`.

```rg
from view import Node;
from view import Text;
from view import Button;
from view import TextField;
from view import Toggle;
from view import Slider;
from view import Image;
from view import VStack;

fn body(name: String, notify: Bool, volume: Int): Node {
    var col = VStack { spacing: 8 };
    col.add(Text { text: "Profile" });
    col.add(TextField { text: name, placeholder: "Name" });
    col.add(Toggle { on: notify, label: "Notify" });
    col.add(Slider { value: volume, min_v: 0, max_v: 100 });
    col.add(Image { path: "avatar.png" });
    col.add(Button {
        text: "Save",
        action: fn () {
            print("save");
        }
    });
    return col;
}

fn main(): Int {
    return 0;
}
```

`view.button("Save") fn () { ... };` passes the action as a trailing closure. `Button.action` is still a `fn ()` value.

## Modifiers

Modifiers are methods that return a new node. They chain. Each modifier wraps the previous node.

| Modifier | Effect |
| --- | --- |
| `.padding(n)` | Inset on all sides |
| `.font(size)` | Text size |
| `.foreground(color)` | Text or control ink |
| `.background(color)` | Fill behind the view |
| `.frame(w, h)` | Fixed size. `0` means unspecified |
| `.onTap(action)` | Tap handler |
| `.onAppear(action)` | Called when the view enters the tree |
| `.onDisappear(action)` | Called when the view leaves the tree |

```rg
import view;
from view import Node;
from view import Text;

fn body(): Node {
    return Text { text: "Save" }
        .font(16)
        .foreground(view.rgb(32, 32, 32))
        .padding(8)
        .background(view.rgb(240, 240, 242))
        .frame(120, 36)
        .onTap(fn () {
            print("tap");
        });
}

fn main(): Int {
    return 0;
}
```

`std.ui` already has `padding(n)` and color fields on widgets. The view layer records modifiers and applies them when it creates or updates the widget.

## State and binding

Local state lives on the view struct. The host keeps that storage across redraws, keyed by the view's identity in the tree. Changing it schedules a new `body` call.

```rg
import view;
from view import Node;
from view import Text;
from view import Button;
from view import VStack;

struct CounterView {
    count: Int;

    fn body(self): Node {
        var col = VStack { spacing: 8 };
        col.add(Text { text: f"Count {count}" });
        col.add(Button {
            text: "Add",
            action: fn () {
                view.set_int(self, "count", count + 1);
            }
        });
        return col;
    }
}

fn main(): Int {
    return 0;
}
```

`view.set_int` is the current-syntax stand-in for writing state. The string names the field. The runtime writes the stored view and redraws.

A binding is a pair of closures, one reader and one writer. Controls that edit a value take a binding.

```rg
import view;
from view import BindingString;

fn name_binding(name: String): BindingString {
    return BindingString {
        get: fn (): String {
            return name;
        },
        set: fn (value: String) {
            print(value);
        }
    };
}

fn main(): Int {
    return 0;
}
```

Shared state is a class. Views hold the same object. The class exposes a `changed` signal. The host redraws every mounted view that read that object during the last `body`.

```rg
class Settings {
    signal changed();
    var notify: Bool = true;

    fn set_notify(self, on: Bool) {
        notify = on;
        changed.emit();
    }
}

fn main(): Int {
    var s = Settings {};
    s.set_notify(false);
    print(s.notify);
    return 0;
}
```

`@State` marks view storage. A write redraws the mounted view. `@Binding` marks a field that already holds a binding. `$name` passes that binding. For a `@State` field, `$name` builds a binding whose getter reads the field and whose setter writes it and redraws. `$name` stays a Godot node path when `name` is not a `@State` or `@Binding` field.

```rg
import view;
from view import Node;
from view import BindingString;

struct CounterView {
    @State count: Int = 0;
    @Binding name: BindingString;

    fn body(self): Node {
        return view.vstack(8) {
            view.text(f"Count {count}");
            view.text_field_bind($name, "Name");
            view.bind_slider(view.slider(count, 0, 10, fn (value: Int) {
            }), $count);
        };
    }
}

fn main(): Int {
    return 0;
}
```

## Navigation

`NavigationStack` owns a path of views. `push` adds a screen. `pop` removes the top screen. A sheet is a modal view. Tabs keep one selected root.

```rg
from view import NavigationStack;

struct DetailView {
    title: String;
}

struct EditorView {
}

fn open_detail(nav: NavigationStack, title: String) {
    nav.push(DetailView { title: title });
}

fn close_detail(nav: NavigationStack) {
    nav.pop();
}

fn show_editor(nav: NavigationStack) {
    nav.sheet(EditorView {});
}

fn main(): Int {
    return 0;
}
```

`TabView` takes titles and roots:

```rg
import view;
from view import Node;
from view import TabView;

struct HomeView {
}

struct SettingsView {
}

fn body(): Node {
    var tabs = view.tabs();
    tabs.add_tab("Home", HomeView {});
    tabs.add_tab("Settings", SettingsView {});
    return tabs;
}

fn main(): Int {
    return 0;
}
```

On desktop and web, the stack is drawn inside the existing `std.ui` window. Back is a toolbar button plus the platform back gesture when the backend has one.

## Lifecycle and app entry

`onAppear` runs after the view is mounted and before the first frame that shows it. `onDisappear` runs when the view leaves the tree, including when a navigation stack pops it.

```rg
import view;
from view import Node;
from view import Text;

fn body(status: String): Node {
    return Text { text: status }
        .onAppear(fn () {
            print("appear");
        })
        .onDisappear(fn () {
            print("left");
        });
}

fn main(): Int {
    return 0;
}
```

The app entry point stays `main`. `view.run` opens a window on the active `std.ui` backend and mounts the root view.

```rg
import view;
from view import Node;
from view import Text;

struct CounterView {
    count: Int;

    fn body(self): Node {
        return Text { text: f"Count {count}" };
    }
}

fn main(): Int {
    view.run("Counter", CounterView { count: 0 });
    return 0;
}
```

`view.run` uses the same backend selection as `std.ui`: `ui.use`, `--ui`, `RG_UI_BACKEND`, then the platform default. On iOS and Android, before native view backends exist, `view.run` throws the same visible-window error as `ui.open`.

## Diffing and backends

Each `body` produces a new tree. The runtime diffs it against the previous tree.

1. Match children by position, and by an explicit `.id(value)` when the list can reorder.
2. If the node kind and id match, update the existing `std.ui` widget in place: text, value, colors, frame.
3. If the kind changed, destroy the old widget and create the new one.
4. Insert and remove unmatched children.
5. Lay out with the backend's layout path. GPUI already lays out `column`, `row`, and `stack`. Other backends use the `std.ui` layout pass.

The widget map is the table in the controls section. `Spacer`, modifiers, navigation chrome, and tabs are view-layer nodes. They lower to stacks, labels, buttons, and scroll views that every current backend already draws.

Backend notes:

| Backend | How the tree is shown |
| --- | --- |
| Win32, AppKit, X11 | `std.ui` widgets and the software layout, presented by the native window |
| web | The same widgets. The web host already turns labels, buttons, checkboxes, and sliders into DOM elements |
| GPUI | The same widgets. The GPUI host already draws them with GPUI text and controls |
| UIKit | `Text` becomes `UILabel`, `Button` becomes `UIButton`, `TextField` becomes `UITextField`, `Toggle` becomes `UISwitch`, and `Slider` becomes `UISlider`. The host places those controls at the frames `std.ui` already computed |
| Android Views | `Text` becomes `TextView`, `Button` becomes `Button`, `TextField` becomes `EditText`, `Toggle` becomes `Switch`, and `Slider` becomes `SeekBar`, placed in a `FrameLayout` |

The diff talks to a small host trait: create, update, remove, and set frame. Desktop, web, and GPUI implement that trait with today's widgets. UIKit and Android implement the same trait with native views, so `body` does not change per platform.

## Compatibility

- `import ui` programs keep compiling and running.
- `std.view` is a separate import. A file can use both: `view.run` for the declarative tree, and `std.ui` for a canvas or an existing window.
- Backend selection, `ui.supports`, and `RG_UI_HEADLESS` keep their current meaning.
- Hidden-window tests stay on `std.ui`. View tests can mount a tree into `ui.open_hidden` and inspect the widgets it created.

## Language gaps

| Missing feature | Why the UI wants it | Current alternative | Proposed change |
| --- | --- | --- | --- |
| Property wrappers | `@State` and `@Binding` mark storage the runtime owns | Fields plus `view.set_int` / `view.set_string` | Shipped. `@State` writes redraw. `@Binding` fields hold a binding |
| Bindings | `$name` passes a two-way value | `BindingString { get: ..., set: ... }` | Shipped. `$name` is a binding when `name` is a `@State` or `@Binding` field |
| Trailing closures | A button or list row written as a following block | `action: fn () { ... }` and `row: fn (item: String): Node { ... }` | Shipped. A `fn` after `)` is the last argument |
| Result builders | A `body` that lists child views | `view.vstack` plus `add` | Shipped. A brace list after a call adds each child |
| Qualified type names | `view.Node` in a return type, and `impl view.View` | `from view import Node` | Optional. Current imports already name the type |
| Trait imports | `from view import View` so an app can write `impl View` | Recognize a view by its `body` method | Allow `from` to import a trait, and allow `impl view.View` |

Qualified type names and trait imports are still optional. Current imports already name the type, and a view is still recognized by its `body` method.

## Example: counter

```rg
import view;
from view import Node;
from view import Text;
from view import Button;
from view import VStack;
from view import HStack;

struct CounterView {
    count: Int;

    fn body(self): Node {
        var col = VStack { spacing: 8 };
        col.add(Text { text: f"Count {count}" }.font(20));
        var row = HStack { spacing: 8 };
        row.add(Button {
            text: "Add",
            action: fn () {
                view.set_int(self, "count", count + 1);
            }
        });
        row.add(Button {
            text: "Reset",
            action: fn () {
                view.set_int(self, "count", 0);
            }
        });
        col.add(row);
        return col.padding(12);
    }
}

fn main(): Int {
    view.run("Counter", CounterView { count: 0 });
    return 0;
}
```

## Example: todo list with navigation

The runnable form is `examples/view_todos.rg`. `import ui` already owns `Button` and `VStack`, so the list uses `view.button`, `view.vstack`, and `view.foreach`. `push_titled` sets the title beside Back. `nav.sheet` shows a modal, and `nav.dismiss` closes it.

```rg
import view;
from view import Node;
from view import Text;
from view import NavigationStack;

class TodoStore {
    var items: Array[String] = ["Inbox"];
    signal changed();

    fn add_item(self, title: String) {
        items.push(title);
        changed.emit();
    }
}

struct TodoDetailView {
    title: String;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { kind: "text", text: title }.font(20));
        col.add(Text { kind: "text", text: "Detail" });
        return col.padding(12)
            .onAppear(fn () {
                print(f"show {title}");
            })
            .onDisappear(fn () {
                print(f"hide {title}");
            });
    }
}

struct TodoListView {
    store: TodoStore;
    nav: NavigationStack;

    fn body(self): Node {
        view.observe(store);
        view.observe(nav);
        var col = view.vstack(8);
        col.add(Text { kind: "text", text: "Todos" }.font(20));
        col.add(view.foreach(store.items, fn (item: String): Node {
            return view.button(item, fn () {
                nav.push_titled(item, TodoDetailView { title: item });
            }).id(item);
        }));
        col.add(view.button("Add sample", fn () {
            store.add_item("New todo");
        }));
        return nav.root(col.padding(12));
    }
}

fn main(): Int {
    var store = TodoStore {};
    var nav = NavigationStack {};
    view.run("Todos", TodoListView { store: store, nav: nav });
    return 0;
}
```

`view.foreach` captures `nav`. Current lambdas capture locals by value at creation, and heap objects are shared. `nav` is a class instance, so `push_titled` from the row action reaches the same stack. The store is also a class, so `add_item` is visible on the next redraw after `changed`. A lifecycle callback may emit `changed`. The redraw already in progress finishes, and the next refresh shows the new state.

## Example: settings form

```rg
import view;
from view import Node;
from view import Text;
from view import TextField;
from view import Toggle;
from view import Slider;
from view import VStack;
from view import BindingString;

class SettingsModel {
    signal changed();
    var name: String = "Ada";
    var notify: Bool = true;
    var volume: Int = 40;

    fn set_name(self, value: String) {
        name = value;
        changed.emit();
    }

    fn set_notify(self, on: Bool) {
        notify = on;
        changed.emit();
    }

    fn set_volume(self, value: Int) {
        volume = value;
        changed.emit();
    }
}

struct SettingsView {
    model: SettingsModel;

    fn body(self): Node {
        var form = VStack { spacing: 8 };
        form.add(Text { text: "Settings" }.font(20));
        form.add(TextField {
            text: model.name,
            placeholder: "Name",
            binding: BindingString {
                get: fn (): String {
                    return model.name;
                },
                set: fn (value: String) {
                    model.set_name(value);
                }
            }
        });
        form.add(Toggle {
            on: model.notify,
            label: "Notify",
            action: fn () {
                model.set_notify(!model.notify);
            }
        });
        form.add(Slider {
            value: model.volume,
            min_v: 0,
            max_v: 100,
            action: fn (value: Int) {
                model.set_volume(value);
            }
        });
        form.add(Text { text: f"Volume {model.volume}" }.foreground(view.rgb(80, 80, 88)));
        return form.padding(12);
    }
}

fn main(): Int {
    view.run("Settings", SettingsView { model: SettingsModel {} });
    return 0;
}
```

## Implementation plan

1. **Tree and host.** Add `std.view` with `Node`, the primitive views, stacks, `Spacer`, and modifiers. Lower the tree to existing `std.ui` widgets. Ship `view.run` on Win32, AppKit, X11, web, and optional GPUI. Keep `std.ui` unchanged.
2. **State.** Store view fields across redraws. Redraw when `set_int`, `set_string`, or a model `changed` signal fires. Add bindings as closure pairs.
3. **Lists and navigation.** Add `List`, `ForEach`, `NavigationStack`, sheets, and `TabView`. Diff list rows by `.id` when present.
4. **Lifecycle.** Call `onAppear` and `onDisappear` from mount and unmount, including navigation.
5. **Language sugar.** Add trailing closures, then `@State` / `@Binding` / `$name`, then result-builder blocks. Each step keeps the method-and-`add` spelling working.
6. **Native mobile views.** The UIKit and Android View hosts draw the same `std.ui` widget stream the web panel uses. `rg mobile new` writes a `std.view` counter, and the generated app shows native controls.

Phases 1 through 5 are in the compiler and `builtin/std/view/lib.rg`. The counter in `examples/view_counter.rg` is the Phase 1 runnable form. The settings form in `examples/view_settings.rg` is the Phase 2 runnable form. The todo list in `examples/view_todos.rg` is the Phase 3 runnable form. `examples/view_sugar.rg` is the Phase 5 runnable form: `@State`, `$volume`, a trailing closure, and a result builder. Phase 6 is in the UIKit and Android hosts. The sample project from `rg mobile new` is the Phase 6 runnable form.

The implementation plan listed `List` and `ForEach` under Phase 3. Those shipped in Phase 2. The plan listed `onAppear` and `onDisappear` under Phase 4. They ship with Phase 3 because popping a page has to leave the tree. `NavigationStack` and `TabView` stay on the view struct so the path and the selected tab survive redraws. `TabView` uses `add_tab` because `Node.add` already takes one child. A backend with no back gesture still gets the Back button. A backend with no native sheet shows the sheet in the same window, with Close, in place of the page underneath.

```rg
import ui;
import view;
from view import Node;
from view import Text;

struct CounterView {
    count: Int;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { text: f"Count {count}" }.font(20));
        var row = view.hstack(8);
        row.add(view.button("Add", fn () {
            count = count + 1;
        }));
        row.add(view.button("Reset", fn () {
            count = 0;
        }));
        col.add(row);
        return col.padding(12);
    }
}

fn main(): Int {
    try view.run("Counter", CounterView { count: 0 });
    return 0;
}
```

`font` is stored on the node. The current `std.ui` label font is the backend font, so the size does not change the pixels yet. `frame` is stored for a later layout pass. Phases 2 through 4 stay on current RoseGold syntax. Phase 5 is optional sugar. Phase 6 is Unified UI step 5.
