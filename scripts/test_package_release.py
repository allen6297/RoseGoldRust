#!/usr/bin/env python3
"""Unit tests for scripts/package_release.py target naming and archive layout."""

from __future__ import annotations

import importlib.util
import os
import stat
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parent / "package_release.py"
SPEC = importlib.util.spec_from_file_location("package_release", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
pkg = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(pkg)


class TargetNamingTests(unittest.TestCase):
    def test_macos_targets_use_rg_and_tar_gz(self) -> None:
        for target in (pkg.MACOS_ARM_TARGET, pkg.MACOS_X86_TARGET):
            self.assertEqual(pkg.binary_name(target), "rg")
            self.assertEqual(pkg.archive_suffix(target), ".tar.gz")
            self.assertNotIn("windows", target)

    def test_windows_and_linux_keep_existing_names(self) -> None:
        self.assertEqual(pkg.binary_name(pkg.WINDOWS_TARGET), "rg.exe")
        self.assertEqual(pkg.archive_suffix(pkg.WINDOWS_TARGET), ".zip")
        self.assertEqual(pkg.binary_name(pkg.LINUX_TARGET), "rg")
        self.assertEqual(pkg.archive_suffix(pkg.LINUX_TARGET), ".tar.gz")

    def test_infer_target_from_archive_name(self) -> None:
        self.assertEqual(
            pkg.infer_target_from_archive(
                Path("rosegold-rg-0.1.0-aarch64-apple-darwin.tar.gz")
            ),
            pkg.MACOS_ARM_TARGET,
        )
        self.assertEqual(
            pkg.infer_target_from_archive(
                Path("rosegold-rg-0.1.0-x86_64-apple-darwin.tar.gz")
            ),
            pkg.MACOS_X86_TARGET,
        )
        self.assertEqual(
            pkg.infer_target_from_archive(
                Path("rosegold-rg-0.1.0-x86_64-unknown-linux-gnu.tar.gz")
            ),
            pkg.LINUX_TARGET,
        )
        self.assertEqual(
            pkg.infer_target_from_archive(
                Path("rosegold-rg-0.1.0-x86_64-pc-windows-msvc.zip")
            ),
            pkg.WINDOWS_TARGET,
        )

    def test_default_target_on_darwin_arm_and_intel(self) -> None:
        with mock.patch.object(pkg.os, "name", "posix"), mock.patch.object(
            pkg.sys, "platform", "darwin"
        ), mock.patch.object(pkg.platform, "machine", return_value="arm64"):
            self.assertEqual(pkg.default_target(), pkg.MACOS_ARM_TARGET)
        with mock.patch.object(pkg.os, "name", "posix"), mock.patch.object(
            pkg.sys, "platform", "darwin"
        ), mock.patch.object(pkg.platform, "machine", return_value="x86_64"):
            self.assertEqual(pkg.default_target(), pkg.MACOS_X86_TARGET)


class ArchiveLayoutTests(unittest.TestCase):
    def test_macos_stage_layout_keeps_builtin_and_native_beside_rg(self) -> None:
        with tempfile.TemporaryDirectory(prefix="rg-release-layout-") as tmp:
            dummy = Path(tmp) / "rg-dummy"
            dummy.write_bytes(b"#!/bin/sh\n")
            dummy.chmod(dummy.stat().st_mode | stat.S_IXUSR)
            stage = Path(tmp) / "rosegold-rg-0.1.0-aarch64-apple-darwin"
            alias = Path(tmp) / "rosegold-dummy"
            alias.write_bytes(b"#!/bin/sh\n")
            alias.chmod(alias.stat().st_mode | stat.S_IXUSR)
            pkg.stage_layout(stage, dummy, pkg.MACOS_ARM_TARGET, alias)
            self.assertTrue((stage / "rg").is_file())
            self.assertTrue((stage / "rosegold").is_file())
            self.assertFalse((stage / "rg.exe").exists())
            self.assertTrue((stage / "builtin" / "std" / "lib.rg").is_file())
            discovered = pkg.discovered_module_files(stage / "builtin")
            self.assertTrue(discovered)
            for module_path in discovered:
                self.assertTrue(module_path.is_file(), module_path)
            self.assertTrue((stage / "native" / "runtime.c").is_file())
            self.assertTrue((stage / "native" / "host_ui.c").is_file())
            self.assertTrue((stage / "native" / "host_cocoa.m").is_file())
            self.assertTrue((stage / "native" / "host_cocoa.h").is_file())
            self.assertTrue((stage / "README.md").is_file())
            if os.name != "nt":
                mode = (stage / "rg").stat().st_mode
                self.assertTrue(mode & stat.S_IXUSR)

            archive = Path(tmp) / f"{stage.name}.tar.gz"
            pkg.write_tar_gz(stage, archive)
            with tarfile.open(archive, "r:gz") as tar:
                names = set(tar.getnames())
            prefix = stage.name
            self.assertIn(f"{prefix}/rg", names)
            self.assertIn(f"{prefix}/rosegold", names)
            self.assertIn(f"{prefix}/builtin/std/lib.rg", names)
            for module_path in pkg.discovered_module_files(stage / "builtin"):
                rel = module_path.relative_to(stage).as_posix()
                self.assertIn(f"{prefix}/{rel}", names)
            self.assertIn(f"{prefix}/native/runtime.c", names)
            self.assertIn(f"{prefix}/README.md", names)


if __name__ == "__main__":
    unittest.main()
