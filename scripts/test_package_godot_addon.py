#!/usr/bin/env python3
"""Unit tests for the RoseGold Godot Asset Library packager."""

from __future__ import annotations

import importlib.util
import tempfile
import unittest
import zipfile
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "package_godot_addon.py"
SPEC = importlib.util.spec_from_file_location("package_godot_addon", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
pkg = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(pkg)


class AddonPackageTests(unittest.TestCase):
    def test_plugin_cfg_has_required_fields(self) -> None:
        fields = pkg.plugin_fields(pkg.ADDON_SRC / "plugin.cfg")
        for key in ("name", "description", "author", "version", "script"):
            self.assertTrue(fields.get(key), key)
        self.assertEqual(fields["name"], "RoseGold")
        self.assertEqual(fields["script"], "plugin.gd")

    def test_package_zip_uses_asset_library_layout(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            zip_path = pkg.package(Path(tmp), build=False)
            pkg.smoke(zip_path)
            with zipfile.ZipFile(zip_path) as zf:
                names = zf.namelist()
            self.assertIn("addons/rosegold/plugin.cfg", names)
            self.assertTrue(all(name.startswith("addons/rosegold/") for name in names))


if __name__ == "__main__":
    unittest.main()
