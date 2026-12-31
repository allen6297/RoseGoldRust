#!/usr/bin/env python3
"""Package a standalone rg release archive and optionally smoke-test it.

The archive layout is:

    rosegold-rg-<version>-<target>/
        rg or rg.exe
        rosegold or rosegold.exe
        builtin/
        native/
        README.md

SHA256SUMS.txt is written next to the archive in --out.

`rg` finds `builtin/std` by walking from the script and the current directory,
then `ROSEGOLD_HOME`, then next to the `rg` executable. TerraLite crates load
from `builtin/TerraLite` next to that std tree. `rg llvm --run` finds
`native/runtime.c` the same way. Keep those directories next to the binary.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import platform
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SMOKE_SOURCE = """\
import std;
import math;

fn main(): Int {
    print(math.abs(-7));
    print(std.nil().to_string());
    return 0;
}
"""
SMOKE_EXPECT = "7\n00000000-0000-0000-0000-000000000000\n"

LINUX_TARGET = "x86_64-unknown-linux-gnu"
WINDOWS_TARGET = "x86_64-pc-windows-msvc"
MACOS_ARM_TARGET = "aarch64-apple-darwin"
MACOS_X86_TARGET = "x86_64-apple-darwin"
KNOWN_TARGETS = (
    LINUX_TARGET,
    WINDOWS_TARGET,
    MACOS_ARM_TARGET,
    MACOS_X86_TARGET,
)


def die(message: str, code: int = 1) -> None:
    print(message, file=sys.stderr)
    raise SystemExit(code)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def default_target() -> str:
    if os.name == "nt":
        return WINDOWS_TARGET
    if sys.platform == "darwin":
        machine = platform.machine().lower()
        if machine in {"arm64", "aarch64"}:
            return MACOS_ARM_TARGET
        return MACOS_X86_TARGET
    return LINUX_TARGET


def binary_name(target: str) -> str:
    return "rg.exe" if "windows" in target else "rg"


def alias_name(target: str) -> str:
    return "rosegold.exe" if "windows" in target else "rosegold"


def archive_suffix(target: str) -> str:
    return ".zip" if "windows" in target else ".tar.gz"


def infer_target_from_archive(archive: Path) -> str:
    name = archive.name
    for target in KNOWN_TARGETS:
        if target in name:
            return target
    if archive.suffix == ".zip" or name.endswith(".zip"):
        return WINDOWS_TARGET
    return LINUX_TARGET


def cargo_version() -> str:
    text = (REPO_ROOT / "crates" / "rosegold-cli" / "Cargo.toml").read_text(encoding="utf-8")
    for line in text.splitlines():
        if line.startswith("version"):
            return line.split("=", 1)[1].strip().strip('"')
    die("could not read rosegold-cli version from Cargo.toml")
    return ""


def find_built_binary(target: str, explicit: Path | None, name: str | None = None) -> Path:
    if explicit is not None:
        if not explicit.is_file():
            die(f"binary not found: {explicit}")
        return explicit
    filename = name or binary_name(target)
    candidates = [
        REPO_ROOT / "target" / "release" / filename,
        REPO_ROOT / "target" / target / "release" / filename,
    ]
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    die(
        f"release binary {filename} not found; run "
        "`cargo build --release -p rosegold-cli` or pass --binary"
    )
    return Path()


def copy_tree(src: Path, dst: Path) -> None:
    if not src.is_dir():
        die(f"required directory missing: {src}")
    shutil.copytree(src, dst)


def stage_layout(stage_root: Path, binary: Path, target: str, alias: Path | None = None) -> None:
    stage_root.mkdir(parents=True, exist_ok=True)
    dest_bin = stage_root / binary_name(target)
    shutil.copy2(binary, dest_bin)
    alias_src = alias if alias is not None else binary.with_name(alias_name(target))
    if not alias_src.is_file():
        die(f"release binary not found: {alias_src}")
    dest_alias = stage_root / alias_name(target)
    shutil.copy2(alias_src, dest_alias)
    if os.name != "nt":
        dest_bin.chmod(dest_bin.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        dest_alias.chmod(dest_alias.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    copy_tree(REPO_ROOT / "builtin", stage_root / "builtin")
    copy_tree(REPO_ROOT / "native", stage_root / "native")
    readme = REPO_ROOT / "README.md"
    if not readme.is_file():
        die("README.md is missing")
    shutil.copy2(readme, stage_root / "README.md")
    required = [
        stage_root / "builtin" / "std" / "lib.rg",
        stage_root / "native" / "runtime.c",
        stage_root / "native" / "host_ui.c",
        stage_root / "native" / "host_cocoa.m",
        stage_root / "native" / "host_cocoa.h",
        stage_root / "native" / "host_img.c",
        stage_root / "native" / "host_os.c",
        stage_root / "native" / "rg_value.h",
    ]
    for path in required:
        if not path.is_file():
            die(f"staged layout is missing {path.relative_to(stage_root)}")
    for module_path in discovered_module_files(stage_root / "builtin"):
        if not module_path.is_file():
            die(f"staged layout is missing {module_path.relative_to(stage_root)}")


def discovered_module_files(builtin: Path) -> list[Path]:
    """Return `name.rg` and `name/lib.rg` modules under builtin library roots."""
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


def write_tar_gz(stage_root: Path, archive: Path) -> None:
    with tarfile.open(archive, "w:gz") as tar:
        tar.add(stage_root, arcname=stage_root.name)


def write_zip(stage_root: Path, archive: Path) -> None:
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(stage_root.rglob("*")):
            if path.is_file():
                zf.write(path, arcname=str(Path(stage_root.name) / path.relative_to(stage_root)))


def write_checksums(out_dir: Path, archives: list[Path]) -> Path:
    lines = []
    for archive in archives:
        lines.append(f"{sha256_file(archive)}  {archive.name}")
    sums = out_dir / "SHA256SUMS.txt"
    existing = []
    if sums.is_file():
        existing = [
            line
            for line in sums.read_text(encoding="utf-8").splitlines()
            if line.strip() and not any(line.endswith(f"  {a.name}") for a in archives)
        ]
    sums.write_text("\n".join(existing + lines) + "\n", encoding="utf-8")
    return sums


def extract_archive(archive: Path, dest: Path) -> Path:
    if archive.name.endswith(".tar.gz"):
        with tarfile.open(archive, "r:gz") as tar:
            try:
                tar.extractall(dest, filter="data")
            except TypeError:
                tar.extractall(dest)
    elif archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as zf:
            zf.extractall(dest)
    else:
        die(f"unsupported archive type: {archive}")
    children = [p for p in dest.iterdir() if p.is_dir()]
    if len(children) != 1:
        die(f"expected one top-level directory in {archive.name}")
    return children[0]


def run_checked(args: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(
        args,
        cwd=cwd,
        text=True,
        capture_output=True,
        check=False,
    )
    if result.returncode != 0:
        die(
            f"command failed ({result.returncode}): {' '.join(args)}\n"
            f"stdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result


def smoke_extracted(root: Path, target: str) -> None:
    binary = root / binary_name(target)
    alias = root / alias_name(target)
    if not binary.is_file():
        die(f"extracted archive is missing {binary.name}")
    if not alias.is_file():
        die(f"extracted archive is missing {alias.name}")
    if os.name != "nt" and not os.access(binary, os.X_OK):
        die(f"extracted archive binary is not executable: {binary.name}")
    if os.name != "nt" and not os.access(alias, os.X_OK):
        die(f"extracted archive binary is not executable: {alias.name}")
    for rel in (
        Path("builtin") / "std" / "lib.rg",
        Path("native") / "runtime.c",
        Path("README.md"),
    ):
        if not (root / rel).is_file():
            die(f"extracted archive is missing {rel.as_posix()}")
    for module_path in discovered_module_files(root / "builtin"):
        if not module_path.is_file():
            die(f"extracted archive is missing {module_path.relative_to(root).as_posix()}")

    version = run_checked([str(binary), "version"], cwd=root)
    if "version" not in version.stdout:
        die(f"rg version did not print a version string:\n{version.stdout}")

    smoke = root / "smoke_hello.rg"
    smoke.write_text(SMOKE_SOURCE, encoding="utf-8")
    ran = run_checked([str(binary), "run", str(smoke.name)], cwd=root)
    if ran.stdout.replace("\r\n", "\n") != SMOKE_EXPECT:
        die(
            "packaged rg run produced unexpected output:\n"
            f"{ran.stdout!r}\nexpected:\n{SMOKE_EXPECT!r}"
        )
    alias_version = run_checked([str(alias), "version"], cwd=root)
    if "version" not in alias_version.stdout:
        die(f"rosegold version did not print a version string:\n{alias_version.stdout}")
    alias_ran = run_checked([str(alias), "run", str(smoke.name)], cwd=root)
    if alias_ran.stdout.replace("\r\n", "\n") != SMOKE_EXPECT:
        die(
            "packaged rosegold run produced unexpected output:\n"
            f"{alias_ran.stdout!r}\nexpected:\n{SMOKE_EXPECT!r}"
        )

    with tempfile.TemporaryDirectory(prefix="rg-release-cwd-") as outside:
        cwd = Path(outside)
        if root.resolve() in cwd.resolve().parents or cwd.resolve() == root.resolve():
            die(f"smoke cwd {cwd} is inside the extracted release folder {root}")
        foreign = cwd / "smoke_hello.rg"
        foreign.write_text(SMOKE_SOURCE, encoding="utf-8")
        checked = run_checked([str(binary), "check", str(foreign)], cwd=cwd)
        ran = run_checked([str(binary), "run", str(foreign)], cwd=cwd)
        if ran.stdout.replace("\r\n", "\n") != SMOKE_EXPECT:
            die(
                "packaged rg run from an unrelated cwd produced unexpected output:\n"
                f"{ran.stdout!r}\nexpected:\n{SMOKE_EXPECT!r}\n"
                f"check stdout:\n{checked.stdout}\ncheck stderr:\n{checked.stderr}"
            )
    print(
        f"smoke ok: {binary.name} version + import std/math from packaged layout "
        "and from an unrelated working directory"
    )


def smoke_archive(archive: Path, target: str | None = None) -> None:
    if target is None:
        target = infer_target_from_archive(archive)
    with tempfile.TemporaryDirectory(prefix="rg-release-smoke-") as tmp:
        root = extract_archive(archive, Path(tmp))
        smoke_extracted(root, target)


def package(args: argparse.Namespace) -> Path:
    target = args.target or default_target()
    version = (args.version or cargo_version()).lstrip("v")
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    binary = find_built_binary(target, Path(args.binary).resolve() if args.binary else None)
    folder = f"rosegold-rg-{version}-{target}"
    archive = out_dir / f"{folder}{archive_suffix(target)}"

    with tempfile.TemporaryDirectory(prefix="rg-release-stage-") as tmp:
        stage_root = Path(tmp) / folder
        alias = None
        if args.binary:
            alias = Path(args.binary).resolve().with_name(alias_name(target))
            if not alias.is_file():
                alias = find_built_binary(target, None, alias_name(target))
        stage_layout(stage_root, binary, target, alias)
        if archive.exists():
            archive.unlink()
        if archive.suffix == ".zip":
            write_zip(stage_root, archive)
        else:
            write_tar_gz(stage_root, archive)

    sums = write_checksums(out_dir, [archive])
    print(f"wrote {archive}")
    print(f"wrote {sums}")
    if args.smoke:
        smoke_archive(archive, target)
    return archive


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--target",
        help="Rust target triple (default: host Linux, Windows, or macOS)",
    )
    parser.add_argument("--version", help="Archive version (default: crates/rosegold-cli version)")
    parser.add_argument("--binary", help="Path to the built rg / rg.exe")
    parser.add_argument("--out", default="dist", help="Output directory (default: dist)")
    parser.add_argument(
        "--smoke",
        action="store_true",
        help="Extract the archive and run rg version plus a small .rg program from the release folder and an unrelated cwd",
    )
    parser.add_argument(
        "--smoke-archive",
        help="Smoke-test an existing archive and exit",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.smoke_archive:
        smoke_archive(Path(args.smoke_archive).resolve(), args.target)
        return 0
    package(args)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
