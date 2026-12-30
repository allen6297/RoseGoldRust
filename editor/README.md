# RoseGold desktop editor

A first desktop editor for `.rg` files, written in RoseGold with `std.ui`.

## Run

From the repository root, after `cargo build -p rosegold-cli`:

```bash
./target/debug/rg run editor/main.rg
./target/debug/rg run editor/main.rg editor/sample.rg
./target/debug/rg run editor/main.rg path/to/folder
```

On Windows:

```bat
target\debug\rg.exe run editor\main.rg
target\debug\rg.exe run editor\main.rg editor\sample.rg
```

The editor uses the `rg` that launched it. Override with `RG_EDITOR_RG` or `ROSEGOLD_RG`.

`io` starts sandboxed to the process working directory. Opening a folder or file calls `io.set_root` so reads and writes stay inside the folder you chose.

## Features

- Open and save `.rg` files, folder tree, tabs, dirty `*`
- Cursor movement, selection, typing, delete, undo/redo, copy/cut/paste
- Auto-indent, scrolling, line numbers, find
- RoseGold syntax highlighting
- Run the current file and show output
- `rg check` errors in the output pane; click a row to jump to the line

Shortcuts: Ctrl+S save, Ctrl+Z undo, Ctrl+Y or Ctrl+Shift+Z redo, Ctrl+F find, Ctrl+R run, Ctrl+C/X/V clipboard, Tab indent.

`process.run` waits for `rg` to finish, so the window pauses during Run and Check.

## Tests

```bash
./target/debug/rg test editor
```

Headless smoke run:

```bash
RG_UI_HEADLESS=1 ./target/debug/rg run editor/main.rg --hidden --frames 2 editor/sample.rg
```
