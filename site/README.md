# RoseGold documentation site

Static site for the language guide, standard library, CLI, and an in-browser playground.

The pages under `docs/` are generated from the repository `docs/` folder and the README, so the site stays in sync with those files. The playground loads `rosegold-wasm` and runs programs entirely in the browser.

## Build

From the repository root:

```bash
rustup target add wasm32-unknown-unknown
python3 site/build.py
```

`site/build.py` builds `crates/rosegold-wasm` for `wasm32-unknown-unknown` when the release `.wasm` is missing, then writes `site/dist/`.

## Preview

```bash
python3 site/serve.py --build
```

Open [http://127.0.0.1:8000/](http://127.0.0.1:8000/). Use `--port` to pick another port.

The playground needs HTTP (not `file://`) so the browser can fetch the `.wasm` runtime.

## Layout

| Path | Role |
| --- | --- |
| `site/build.py` | Static site generator |
| `site/serve.py` | Local preview server |
| `site/test_serve.py` | Preview-server smoke test, including aborted browser requests |
| `site/src/` | CSS, JavaScript, playground examples |
| `site/dist/` | Generated output (gitignored) |
