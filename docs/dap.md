# Debug Adapter Protocol

`rg dap` and `rosegold dap` start a Debug Adapter Protocol server on stdin/stdout. Editors, including RGIDE, spawn that command and speak DAP with `Content-Length` framing, the same envelope as `rg lsp`.

The adapter debugs the tree-walk interpreter and the bytecode VM. LLVM native binaries and `rg web` / wasm are out of scope. Normal `rg run` does not install debug hooks.

## Command

```text
rg dap
rosegold dap
```

The process reads DAP requests from stdin and writes responses and events to stdout. Do not use the adapter's stdin for the debuggee. Program `print` output is delivered immediately as DAP `output` events, including while stopped at a breakpoint and before `io.read_line`.

## Launch

Typical client sequence:

1. `initialize`
2. wait for the `initialized` event
3. `launch`
4. `setBreakpoints` for each source file, optionally with `condition`
5. `setExceptionBreakpoints` (optional)
6. `configurationDone`

### `launch` arguments

| Field | Type | Meaning |
| --- | --- | --- |
| `program` | string | `.rg` file, `project.json`, or `file:` URI. Windows paths and `file:///C:/...` URIs are accepted. |
| `file` | string | Alias for `program`. |
| `cwd` | string | Working directory. Defaults to the adapter process directory. |
| `args` | string[] | Program arguments after `argv[0]`. |
| `stopOnEntry` | bool | Stop on the first statement. Default `false`. |
| `noDebug` | bool | Run without breakpoints or stops. Output still arrives as `output` events. |
| `treeWalk` | bool | Force the tree-walk interpreter. Default is the bytecode VM. |
| `engine` | string | `"tree"` is the same as `treeWalk: true`. |
| `fn` | string | Call this function instead of `main`. |
| `stdin` | string | Text supplied to `io.read_line` / `io.read_stdin`. Lines are split on `\n`. |

If `program` is omitted, the adapter loads `project.json` from `cwd`.

Example:

```json
{
  "program": "C:\\src\\game\\main.rg",
  "cwd": "C:\\src\\game",
  "args": ["--fast"],
  "stopOnEntry": true,
  "stdin": "Ada\n"
}
```

## Program input

DAP already owns stdin. When the debuggee calls `try io.read_line()` or `try io.read_stdin()`:

1. Pending `print` output is flushed as `output` events.
2. If launch `stdin` still has lines, the next line is consumed.
3. Otherwise the adapter sends an `rg/readLine` event and waits for an `rg/input` request.

`rg/input` arguments:

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | string | One or more lines. A trailing newline is optional. |
| `eof` | bool | After this text, further reads return end of input. |

## Supported requests

| Request | Notes |
| --- | --- |
| `initialize` | Reports configuration-done, pause, terminate, conditional breakpoints, evaluate-for-hovers, and a `runtime` exception filter. |
| `launch` | Starts the interpreter/VM after `configurationDone`. |
| `setBreakpoints` | Line breakpoints. Replaces the previous set for that source. Paths match across `/` and `\`, and Windows compares case-insensitively. A breakpoint may include `condition`, a RoseGold expression evaluated in the current frame. The debugger stops only when the condition is truthy. A condition that fails to evaluate still stops. |
| `evaluate` | Evaluates `expression` in `frameId`. `context` is `watch`, `hover`, or `repl`. Watch and hover accept an expression. Repl accepts an expression or statements, including assignment to a local. The response includes `result`, `type`, and `variablesReference` when the value expands. |
| `setExceptionBreakpoints` | Accepted. Uncaught runtime errors always stop. |
| `configurationDone` | Required before the program starts. |
| `threads` | One thread, id `1`, name `main`. |
| `stackTrace` | Innermost frame first. `source.path` is the RoseGold file. |
| `scopes` | `Locals` and `Globals` for a frame. |
| `variables` | Arrays, maps, structs, enum payloads, ranges, and futures expand through `variablesReference`. Each variable includes `type` and `evaluateName` so hover and watch can name the value. |
| `continue` | Resume until the next breakpoint, pause, or end. |
| `next` | Step over. |
| `stepIn` | Step into. |
| `stepOut` | Step out. |
| `pause` | Stop at the next statement. |
| `terminate` / `disconnect` | Stop the debuggee. |
| `rg/input` | Supply a line while the debuggee is blocked on stdin. |

## Events

| Event | Meaning |
| --- | --- |
| `initialized` | Client may send breakpoints and `configurationDone`. |
| `stopped` | `reason` is `entry`, `breakpoint`, `step`, `pause`, or `exception`. |
| `continued` | Sent after `continue`. |
| `output` | `category` is `stdout` or `stderr`. `print` is live; it is not buffered until exit. |
| `rg/readLine` | Debuggee is waiting for `rg/input`. |
| `exited` | `exitCode` from `main`, or `1` after a runtime error. |
| `terminated` | Session ended. |

## Limitations

- Interpreter and bytecode VM only. `rg llvm --run` and wasm are not debug targets.
- One thread. Async tasks share that thread.
- No logpoints, hit counts, or `setVariable`. Repl assignment updates the stopped frame and is written back before resume.
- Pause and terminate are observed at the next statement. A long host call such as `time.sleep` delays them until it returns.
- Caught `try` / `catch` errors do not stop. Uncaught runtime errors do.
- Variable values are snapshots of the stopped state. The adapter does not write variables.
- Godot's method-entry debugger is separate and is not this DAP server.
