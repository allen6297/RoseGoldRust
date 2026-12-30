#!/usr/bin/env python3
"""Package the RoseGold Godot Asset Library addon.

The zip layout is the Asset Library layout:

    addons/rosegold/plugin.cfg
    addons/rosegold/plugin.gd
    addons/rosegold/...

Host libraries are copied into addons/rosegold/bin when they are present.
`--build` compiles the current platform host with clang. `--smoke` checks
the zip contents after packaging.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
ADDON_SRC = REPO_ROOT / "godot" / "addons" / "rosegold"
HOST_SRC = REPO_ROOT / "godot" / "src" / "rosegold_language.c"
HOST_INCLUDE = REPO_ROOT / "godot" / "include"
REQUIRED = (
    "plugin.cfg",
    "plugin.gd",
    "dock.gd",
    "debugger_plugin.gd",
    "debugger_tab.gd",
    "rosegold.gdextension",
    "README.md",
)


def die(message: str, code: int = 1) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(code)


def host_library_name() -> str:
    if os.name == "nt":
        return "rosegold_godot.dll"
    if sys.platform == "darwin":
        return "rosegold_godot.dylib"
    return "rosegold_godot.so"


def plugin_fields(path: Path) -> dict[str, str]:
    fields: dict[str, str] = {}
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("[") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        fields[key.strip()] = value.strip().strip('"')
    return fields


def check_addon_tree(root: Path) -> None:
    for name in REQUIRED:
        path = root / name
        if not path.is_file():
            die(f"missing addon file {path}")
    fields = plugin_fields(root / "plugin.cfg")
    for key in ("name", "description", "author", "version", "script"):
        if not fields.get(key):
            die(f"plugin.cfg is missing {key}")
    if fields["script"] != "plugin.gd":
        die("plugin.cfg script must be plugin.gd")
    plugin = (root / "plugin.gd").read_text(encoding="utf-8")
    if "extends EditorPlugin" not in plugin:
        die("plugin.gd must extend EditorPlugin")
    debugger = (root / "debugger_plugin.gd").read_text(encoding="utf-8")
    if "extends EditorDebuggerPlugin" not in debugger:
        die("debugger_plugin.gd must extend EditorDebuggerPlugin")


def build_host(dest: Path) -> None:
    clang = shutil.which("clang")
    if clang is None:
        die("building the Godot host needs clang on PATH")
    dest.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        clang,
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-shared",
        "-I",
        str(HOST_INCLUDE),
        "-o",
        str(dest),
        str(HOST_SRC),
    ]
    if os.name != "nt":
        cmd.append("-fPIC")
        if sys.platform != "darwin":
            cmd.append("-ldl")
    built = subprocess.run(cmd, check=False, capture_output=True, text=True)
    if built.returncode != 0:
        die(built.stderr or built.stdout or "clang failed to build the Godot host")


def copy_host_libs(addon_dir: Path) -> list[str]:
    copied: list[str] = []
    dest_bin = addon_dir / "bin"
    dest_bin.mkdir(parents=True, exist_ok=True)
    candidates = [
        REPO_ROOT / "godot" / "demo" / "bin" / host_library_name(),
        REPO_ROOT / "godot" / "demo" / "addons" / "rosegold" / "bin" / host_library_name(),
        REPO_ROOT / "godot" / "addons" / "rosegold" / "bin" / host_library_name(),
    ]
    for src in candidates:
        if src.is_file():
            shutil.copy2(src, dest_bin / src.name)
            copied.append(src.name)
            break
    return copied


def package(out_dir: Path, build: bool) -> Path:
    check_addon_tree(ADDON_SRC)
    out_dir.mkdir(parents=True, exist_ok=True)
    zip_path = out_dir / "rosegold-godot-addon.zip"
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / "addons" / "rosegold"
        shutil.copytree(ADDON_SRC, stage, ignore=shutil.ignore_patterns("bin", "*.uid"))
        if build:
            build_host(stage / "bin" / host_library_name())
        else:
            copy_host_libs(stage)
        if zip_path.exists():
            zip_path.unlink()
        with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
            for path in sorted(stage.rglob("*")):
                if path.is_file():
                    zf.write(path, Path("addons") / "rosegold" / path.relative_to(stage))
    return zip_path


def discovered_module_files(builtin: Path) -> list[Path]:
    found: list[Path] = []
    if not builtin.is_dir():
        return found
    roots = [builtin / "std"]
    for child in sorted(builtin.iterdir()):
        if child.is_dir() and child.name not in {"std", "godot"} and not child.name.startswith("."):
            roots.append(child)
    for root in roots:
        if not root.is_dir():
            continue
        for entry in sorted(root.iterdir()):
            if entry.is_file() and entry.suffix == ".rg" and entry.stem != "lib":
                found.append(entry)
            elif entry.is_dir() and (entry / "lib.rg").is_file():
                found.append(entry / "lib.rg")
    return found


def smoke(zip_path: Path) -> None:
    with zipfile.ZipFile(zip_path) as zf:
        names = set(zf.namelist())
    for name in REQUIRED:
        member = f"addons/rosegold/{name}"
        if member not in names:
            die(f"zip is missing {member}")
    if "addons/rosegold/plugin.cfg" not in names:
        die("Asset Library zip must contain addons/rosegold/plugin.cfg")
    builtin = REPO_ROOT / "builtin"
    if builtin.is_dir() and not discovered_module_files(builtin):
        die("builtin tree has no discoverable modules")
    print(f"smoke ok {zip_path}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", default="dist", help="output directory")
    parser.add_argument("--build", action="store_true", help="compile the current platform host library")
    parser.add_argument("--smoke", action="store_true", help="check the packaged zip")
    args = parser.parse_args()
    zip_path = package(Path(args.out), args.build)
    print(zip_path)
    if args.smoke:
        smoke(zip_path)


if __name__ == "__main__":
    main()
