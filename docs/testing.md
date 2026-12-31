# Tests

Mark a unit test with `@test` on a function:

```rg
@test
fn add() {
    assert(1 + 1 == 2);
}
```

The function takes no arguments. A failed `assert`, a thrown value, or a runtime error fails that test and the runner continues with the next one.

## `rg test`

```text
rg test [--native] [--json] [--filter name] [file|dir]
```

With no path, `rg test` uses `project.json` when the current directory has one. Otherwise it runs the language suite.

`--filter name` keeps `@test` functions whose name contains `name`.

`--native` runs a file through LLVM when it lowers fully.

Without `--json`, each `@test` prints `ok name` or `FAIL name: message`, then `passed/total tests passed`.

`--json` prints:

```json
{
  "ok": false,
  "passed": 1,
  "failed": 1,
  "tests": [
    {
      "name": "add",
      "file": "/proj/tests.rg",
      "line": 2,
      "ok": true,
      "message": ""
    },
    {
      "name": "broken",
      "file": "/proj/tests.rg",
      "line": 6,
      "ok": false,
      "message": "assertion failed"
    }
  ]
}
```

`line` is the `fn` declaration line. `message` is empty when the test passed. The process exits 0 only when every selected test passed.

## `rg check --json`

```text
rg check --json [file|dir]
```

Prints a JSON array. Each item has `file`, `line`, `col`, `severity`, and `message`. A directory checks every `.rg` file under it.

## `rg repl`

```text
rg repl
```

The session keeps bindings between lines, continues when brackets are unclosed, and prints expression values. It reads stdin when stdin is a pipe, and it does not print `rg>` prompts in that mode. Meta-commands are `:help`, `:reset`, `:type <expr>`, `:quit`, and `:exit`.
