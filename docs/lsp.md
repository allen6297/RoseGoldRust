# Language Server Protocol

`rg lsp` and `rosegold lsp` speak LSP on stdin/stdout with `Content-Length` framing.

## Capabilities

`initialize` returns:

| Capability | Value |
| --- | --- |
| `textDocumentSync` | open/close, full change (`change: 1`), save with text |
| `hoverProvider` | `true` |
| `definitionProvider` | `true` |
| `completionProvider` | trigger characters `.` and `@` |
| `documentSymbolProvider` | `true` |
| `documentFormattingProvider` | `true` |
| `signatureHelpProvider` | trigger characters `(`, `,`, `[`, `{` |
| `referencesProvider` | `true` |
| `renameProvider` | `{ "prepareProvider": true }` |
| `codeActionProvider` | `true` |
| `inlayHintProvider` | `true` |
| `diagnosticProvider` | `{ "interFileDependencies": true, "workspaceDiagnostics": true }` |

## Navigation

`textDocument/definition`, `textDocument/references`, `textDocument/prepareRename`, and `textDocument/rename` follow functions, variables, parameters, types, and module names across files. Folder modules (`util/lib.rg`) and `import` / `from` imports are included.

`references` honors `context.includeDeclaration`.

`prepareRename` returns `{ "range": ..., "placeholder": "name" }` or `null`.

A normal rename returns `changes`, a map of file URI to text edits. Renaming a file module also returns `documentChanges`: the same text edits, plus a `rename` of the module file or folder. `mod util;` in `util/lib.rg` moves the `util` folder.

## Code actions

`textDocument/codeAction` returns quick fixes, including:

- insert a missing `;`
- remove an unused import
- add `import module;` or `from module import name;` when the name exists in another module
- replace a missing module path with a close workspace module name
- replace a misspelled name with a close in-scope name

## Diagnostics

Opening, changing, or saving a file publishes `textDocument/publishDiagnostics` for that file. After `initialized`, and on save, the server also publishes diagnostics for every other `.rg` file under `rootUri` or `workspaceFolders`.

`workspace/diagnostic` is the pull form. It returns `{ "items": [ { "uri", "kind": "full", "items": [diagnostics] } ] }` for every `.rg` file in the workspace, including files that are not open. `textDocument/diagnostic` returns the same full report for one open file.

`rg check --json [file|dir]` prints the same diagnostics as a JSON array. A directory checks every `.rg` file in that tree.

## Windows paths

## Markdown

An open `.md` file is analyzed as the RoseGold blocks tagged `rg` or `rosegold`. Hover, definition, references, rename, completion, symbols, and diagnostics use the Markdown buffer's line and column. `rosegold/markdownBlocks` returns the same block objects as `rg md-blocks --json`. See [`markdown.md`](markdown.md).

`file:` URIs are decoded to paths and encoded back with `path_to_uri`. Percent-encoding is decoded, including `%3A` in a drive letter. Drive-letter case is preserved. A Windows verbatim prefix (`\\?\`, `//?/`, or `/?/`) is stripped, and a drive path such as `file:///C:/src/main.rg` becomes `C:\src\main.rg`. `path_to_uri` of that path returns a `file:` URI that `uri_to_path` maps back to the same path.
