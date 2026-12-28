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

## Editor plugin, debugger, and Asset Library addon

The installable addon is `godot/addons/rosegold`. The demo project already vendors a copy at `godot/demo/addons/rosegold` and enables it in `project.godot`.

1. Build the host and demo script with `rg godot godot/demo/player.rg`. That command also copies the host library into `godot/demo/addons/rosegold/bin`.
2. Open `godot/demo/project.godot` in Godot 4.4+.
3. Enable **RoseGold** under Project Settings → Plugins if it is not already enabled.
4. Use the RoseGold dock to check, build, and format `.rg` scripts. Set `ROSEGOLD_RG` when `rg` is not on `PATH`.
5. Play the scene from the editor. The Debugger panel gets a **RoseGold** tab. Breakpoints fire when a script method starts. The tab shows the call stack, script members, and the last script error.

Package an Asset Library zip:

```bash
python scripts/package_godot_addon.py --build --smoke
```

The archive root contains `addons/rosegold/plugin.cfg`. Copy that `addons/` folder into another Godot project, drop the host library into `addons/rosegold/bin`, and enable the plugin.
