# tree-sitter-rosegold

Tree-sitter grammar for RoseGold (`.rg`).

```bash
tree-sitter generate
tree-sitter test
python3 scripts/parse_rg.py
```

`scripts/parse_rg.py` parses every `.rg` file under `builtin/`, `tests/pass/`, `examples/`, and `godot/demo/` and fails if any tree contains an `ERROR` or `MISSING` node.

The grammar follows the hand-written parser in `crates/rosegold-syntax`: declarations, Godot forms (`class_name`, `export`, `$Node`, `%Unique`), macros, f-strings, and `///` doc comments.
