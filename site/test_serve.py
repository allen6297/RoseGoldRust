#!/usr/bin/env python3
"""Smoke-test the local preview server, including aborted client connections."""

from __future__ import annotations

import io
import socket
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

SITE = Path(__file__).resolve().parent
sys.path.insert(0, str(SITE))

import serve  # noqa: E402


def free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def fetch(url: str) -> tuple[int, str, bytes]:
    with urllib.request.urlopen(url, timeout=5) as response:
        return response.status, response.headers.get("Content-Type", ""), response.read()


def abort_get(port: int, path: str, reset: bool = False) -> None:
    sock = socket.create_connection(("127.0.0.1", port), timeout=5)
    try:
        if reset:
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, b"\x01\x00\x00\x00\x00\x00\x00\x00")
        sock.sendall(f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n".encode("ascii"))
        sock.recv(64)
    finally:
        sock.close()


def main() -> None:
    with tempfile.TemporaryDirectory() as raw:
        root = Path(raw)
        (root / "index.html").write_text("<!DOCTYPE html><title>ok</title>", encoding="utf-8")
        (root / "app.js").write_text("console.log('ok');\n", encoding="utf-8")
        (root / "mod.mjs").write_text("export const n = 1;\n", encoding="utf-8")
        (root / "runtime.wasm").write_bytes(b"\x00asm" + b"\x00" * 256_000)

        port = free_port()
        httpd = serve.make_server("127.0.0.1", port, root)
        thread = threading.Thread(target=httpd.serve_forever, daemon=True)
        stderr = io.StringIO()
        old_stderr = sys.stderr
        sys.stderr = stderr
        thread.start()
        try:
            deadline = time.time() + 5
            while True:
                try:
                    status, ctype, body = fetch(f"http://127.0.0.1:{port}/")
                    break
                except OSError:
                    if time.time() > deadline:
                        raise
                    time.sleep(0.05)
            if status != 200 or b"ok" not in body:
                raise SystemExit(f"index failed: {status} {body!r}")

            _, js_type, _ = fetch(f"http://127.0.0.1:{port}/app.js")
            _, mjs_type, _ = fetch(f"http://127.0.0.1:{port}/mod.mjs")
            _, wasm_type, wasm = fetch(f"http://127.0.0.1:{port}/runtime.wasm")
            if "javascript" not in js_type:
                raise SystemExit(f".js MIME was {js_type!r}")
            if "javascript" not in mjs_type:
                raise SystemExit(f".mjs MIME was {mjs_type!r}")
            if wasm_type.split(";")[0].strip() != "application/wasm":
                raise SystemExit(f".wasm MIME was {wasm_type!r}")
            if not wasm.startswith(b"\x00asm"):
                raise SystemExit("wasm body mismatch")

            req = urllib.request.Request(f"http://127.0.0.1:{port}/")
            with urllib.request.urlopen(req, timeout=5) as response:
                cache = response.headers.get("Cache-Control", "")
            if "no-store" not in cache and "no-cache" not in cache:
                raise SystemExit(f"missing no-cache header: {cache!r}")

            for i in range(20):
                abort_get(port, "/runtime.wasm", reset=i % 2 == 0)
            time.sleep(0.2)
            status, _, body = fetch(f"http://127.0.0.1:{port}/")
            if status != 200 or b"ok" not in body:
                raise SystemExit("server died after aborted requests")
        finally:
            httpd.shutdown()
            httpd.server_close()
            thread.join(timeout=5)
            sys.stderr = old_stderr

        noise = stderr.getvalue()
        if "Traceback" in noise or "ConnectionAbortedError" in noise or "WinError 10053" in noise:
            raise SystemExit(f"disconnect errors were not quiet:\n{noise}")

        httpd = serve.PreviewServer(("127.0.0.1", 0), serve.Handler)
        buf = io.StringIO()
        old_stderr = sys.stderr
        sys.stderr = buf
        try:
            try:
                raise RuntimeError("visible boom")
            except RuntimeError:
                httpd.handle_error(None, ("127.0.0.1", 1))
        finally:
            sys.stderr = old_stderr
            httpd.server_close()
        text = buf.getvalue()
        if "Traceback" not in text or "visible boom" not in text:
            raise SystemExit(f"real server errors were hidden:\n{text}")
        print("serve smoke passed")


if __name__ == "__main__":
    main()
