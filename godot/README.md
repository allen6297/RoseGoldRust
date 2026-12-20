# Godot 4 GDExtension demo

This directory holds the RoseGold language host for Godot 4.4+ and a small runnable project in `demo/`.

The host is C11 (`src/rosegold_language.c`) and compiles against the in-tree `include/gdextension_interface.h`. `rg godot` builds that host as a shared library and lowers a `.rg` script to a second shared library the host loads at runtime.

## Build

From the repository root, with `clang` (LLVM 15+) on `PATH`:

```bash
cargo build -p rosegold-cli
./target/debug/rg godot godot/demo/player.rg
```

On Windows use `target\debug\rg.exe`. The command writes:

- `godot/demo/bin/rosegold_godot.so` (Linux), `.dll` (Windows), or `.dylib` (macOS)
- the script library and sidecar manifest printed by `rg godot`

`rg godot --run godot/demo/player.rg` builds the same artifacts and starts Godot on `godot/demo` when `godot` is on `PATH` or `GODOT` points at the editor binary.

## Open in Godot 4

1. Install Godot 4.4 or newer.
2. Build the demo with `rg godot godot/demo/player.rg`.
3. Open `godot/demo/project.godot` in the Godot editor, or run:

```bash
godot --path godot/demo
```

The main scene attaches `player.rg` to a `Node2D`. Play the scene to move the node along `x`. Reloading a script shells out to `rg` (`ROSEGOLD_RG`, or the compiler path baked in when the host was built).
