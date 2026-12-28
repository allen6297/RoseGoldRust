# RoseGold Godot addon

Asset Library layout for the RoseGold language host, editor plugin, and debugger.

## Install

1. Build the GDExtension host (`rg godot` on a project script, or `clang` on `godot/src/rosegold_language.c`).
2. Copy this folder to `addons/rosegold` in a Godot 4.4+ project.
3. Copy the host library into `addons/rosegold/bin/` (`rosegold_godot.so`, `.dll`, or `.dylib`).
4. Enable **RoseGold** in Project Settings → Plugins.
5. Set `ROSEGOLD_RG` to the `rg` compiler if it is not on `PATH`.

The plugin dock checks, builds, and formats `.rg` scripts. Play the project from the editor to use the RoseGold debugger tab: method-entry breakpoints, the current call stack, script members, and the last script error.

Pack a zip with `python scripts/package_godot_addon.py`. The archive root contains `addons/rosegold/plugin.cfg`, which is the Asset Library layout.
