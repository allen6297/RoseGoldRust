# HTML, CSS, and the web

RoseGold can do two web jobs:

1. Build an HTML/CSS page from a RoseGold program.
2. Run a RoseGold program in a browser.

## Build a page

Import `html` and assemble a document. `html.page` returns a full HTML string with a doctype, charset, viewport, title, optional CSS, and body. `html.write` saves that string through the sandboxed `io` crate.

```rg
import html;

fn main(): Int {
    var css = html.rule("body", "font-family: Georgia, serif; margin: 2rem;");
    css = css + html.rule("h1", "color: #b76e79;");
    var body = html.tag("h1", {"class": "title"}, html.text("RoseGold"));
    body = body + html.tag("p", {}, html.text("Built in RoseGold."));
    var doc = html.page("RoseGold page", css, body);
    try html.write("page.html", doc);
    print(doc);
    return 0;
}
```

From the repository root:

```bash
cargo build -p rosegold-cli
./target/debug/rg run examples/web/page.rg
```

That writes `page.html` in the current directory and prints the same document. Open `page.html` in a browser.

| Name | Role |
| --- | --- |
| `escape(s)` | Escape `&`, `<`, `>`, `"`, and `'` |
| `text(s)` | Escaped text node |
| `attr(name, value)` | One escaped attribute |
| `tag(name, attrs, inner)` | Element with a raw HTML body |
| `void_tag(name, attrs)` | Element with no closing tag |
| `rule(selector, body)` | One CSS rule |
| `sheet(rules)` | Join CSS rules |
| `style_attr(decls)` | Inline `style` value from a map |
| `page(title, css, body)` | Full HTML document |
| `write(path, html)` | Write the document with `io.write_text` |
| `comment(s)` | HTML comment |

`tag` does not escape `inner`, so nested markup stays markup. Pass user text through `html.text` or `html.escape`. Attribute maps are `Map` values with string keys and string values.

The same `std.html` crate runs on `rg run`, `rg test`, and `rg llvm --run`.

## Run a program in a browser

`rg web` typechecks a program, bundles its `.rg` files with the WebAssembly interpreter, and writes one HTML file. Open that file in a browser. The page runs the program and shows `print` output. Files the program writes, including HTML pages, appear under the output. HTML previews run in a sandboxed iframe with scripts disabled.

```bash
rustup target add wasm32-unknown-unknown
cargo build -p rosegold-cli
cargo build -p rosegold-wasm --target wasm32-unknown-unknown --release
./target/debug/rg web examples/web/hello.rg -o hello.html
./target/debug/rg web examples/web/browser.rg -o browser.html
```

Open `hello.html` or `browser.html`. `examples/web/browser.rg` prints a line, uses `std.math`, and writes `from_browser.html` into the page.

`rg web --serve` writes the bundle and serves it at a local `http://127.0.0.1` URL.

The browser runtime is the same parser, checker, and bytecode VM as `rg run`. It embeds `builtin/std` and `builtin/TerraLite`. `extern` FFI, Lua, Godot, and visible desktop windows are not available in the browser. Hidden `std.ui` windows still use the software framebuffer. A visible `ui.open` throws `std.ui web backend is not available`. The playground reports that error and keeps running. `ui.platform()` is `web` and `ui.kind()` is `web`. `ui.backend()` is `canvas`. `ui.supports("visible")` is false. `time.sleep` busy-waits on the browser clock.

`std.audio` plays through the Web Audio API. `audio.backend()` is `webaudio` when the page can create an `AudioContext`, otherwise `none`. WAV load, tones, volume, stop, and wait use the same API as the desktop hosts. If the browser blocks autoplay, the first play still returns a voice and `wait` completes on the tone or file duration.

The browser cannot open the user's disk. `std.io` uses an in-memory virtual filesystem rooted at `/app`. Text and binary reads and writes, directory listing, `mkdir`, `copy`, and `rename` operate on that virtual filesystem. Files the program writes appear under the page output as text.

The browser has no process environment and no standard input. `process.env` returns `null`, `process.has_env` is false, `io.read_line` returns `null`, and `io.read_stdin` returns `""`.

The browser cannot start another program. `process.run` and `process.run_opts` throw `process.run is not available in the browser`.

`str` encodings, `str.sha256`, `collections` set helpers, `math.seed`, `compress`, and `parsing` (`json`, `csv`, `toml`, `yaml`) are pure computation and run in the browser the same way as on the interpreter. After `math.seed(n)`, `math.random` and `math.rand_int` repeat the same sequence as the other backends.

`time` date conversion and `url` are also pure computation on top of `time.now` and run in the browser. `log` writes to stderr on native hosts. The browser has no stderr, so log lines are appended to the page output with `print`.

`http.get` and `http.request` run in the browser through synchronous `XMLHttpRequest`. The wasm runtime cannot await `fetch`, so the call blocks until the response arrives. CORS applies, and `file://` pages usually cannot make these requests. Serve the bundle with `rg web --serve`. HTTP calls leave the `io` sandbox.

`rg web` looks for the runtime in this order: `ROSEGOLD_WASM`, `rosegold.wasm` next to `rg`, then `target/wasm32-unknown-unknown/release/rosegold_wasm.wasm`. If none of those exist and this repository is the working tree, it builds the wasm crate.
