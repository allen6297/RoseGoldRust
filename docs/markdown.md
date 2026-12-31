# Markdown programs

`rg run`, `rg check`, `rg llvm --run`, and `rg lsp` treat a `.md` file as a RoseGold program made of fenced code blocks tagged `rg` or `rosegold`. Prose and fences in other languages are ignored.

The blocks are concatenated in document order and checked as one module. A later block can call a function defined in an earlier block. Lines outside those blocks are blank in the compiler's view of the file, so diagnostics, runtime errors, and LSP positions use the 1-based line and column of the `.md` file.

````markdown
# Add

```rg
fn main(): Int {
    print(2 + 3);
    return 0;
}
```
````

`rg run examples/markdown.md` prints `5`. The second block calls `show` from the first.

## Single block

`--block n` keeps only block `n`. Indexes are 0-based and match `md-blocks`. Other blocks are omitted, so the selected block must stand on its own.

```text
rg run --block 1 examples/markdown.md
rg check --block 0 file.md
rg llvm --run --block 0 file.md
```

`--block` may appear before or after the file. It is not passed through to the program.

## Block list

`rg md-blocks file.md` prints one line per block:

```text
0 rg 3-8
1 rosegold 14-18
```

`rg md-blocks --json file.md` prints a JSON array:

```json
[{"index":0,"tag":"rg","start_line":3,"end_line":8,"code_start_line":4,"code_end_line":7}]
```

| Field | Meaning |
| --- | --- |
| `index` | 0-based block index |
| `tag` | `rg` or `rosegold` |
| `start_line` | opening fence, 1-based |
| `end_line` | closing fence, 1-based, or the last line if the fence is unclosed |
| `code_start_line` | first content line |
| `code_end_line` | last content line |

An editor can put a Run button on `start_line`..`end_line` and launch `rg run --block <index> file.md`.

The language server answers `rosegold/markdownBlocks` for an open document with the same objects.

## Imports

Imports resolve relative to the Markdown file. `import markdown_math;` in `examples/markdown.md` loads `examples/markdown_math.rg`.

A `.rg` file can import a Markdown module the same way. `import notes;` loads `notes.md` when `notes.rg` and the folder `notes/` are both absent. If `notes.rg` exists, it wins.

## Language server

Open a `.md` file and the server analyzes the RoseGold blocks. Hover, definition, references, rename, completion, symbols, and diagnostics use positions in the Markdown buffer. A request outside a RoseGold block returns no symbol.

`rg fmt file.md` formats the RoseGold blocks and leaves the surrounding Markdown unchanged.
