#!/usr/bin/env python3
"""Parse RoseGold sources with the tree-sitter grammar and reject ERROR nodes."""

from __future__ import annotations

import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DIRS = ["builtin", "tests/pass", "examples", "godot/demo"]


def main() -> int:
    grammar = os.path.join(ROOT, "tree-sitter-rosegold")
    files: list[str] = []
    for rel in DIRS:
        base = os.path.join(ROOT, rel)
        for dirpath, _, names in os.walk(base):
            for name in names:
                if name.endswith(".rg"):
                    files.append(os.path.join(dirpath, name))
    files.sort()
    failed: list[str] = []
    for path in files:
        out = subprocess.run(
            ["tree-sitter", "parse", path],
            cwd=grammar,
            capture_output=True,
            text=True,
        )
        text = out.stdout + out.stderr
        if "ERROR" in text or "MISSING" in text:
            failed.append(path)
    print(f"parsed {len(files)} files, {len(failed)} with ERROR/MISSING")
    for path in failed:
        print(path)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
