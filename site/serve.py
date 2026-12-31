#!/usr/bin/env python3
"""Serve site/dist locally. Builds first when dist is missing."""

from __future__ import annotations

import argparse
import functools
import http.server
import os
import subprocess
import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent
DIST = SITE / "dist"

# Browsers abort in-flight requests (navigation, cancelled wasm fetches).
# Windows reports that as WinError 10053 / ConnectionAbortedError.
CLIENT_DISCONNECT = (ConnectionAbortedError, ConnectionResetError, BrokenPipeError)


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".json": "application/json",
    }

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def copyfile(self, source, outputfile):
        try:
            super().copyfile(source, outputfile)
        except CLIENT_DISCONNECT:
            return

    def handle(self):
        try:
            super().handle()
        except CLIENT_DISCONNECT:
            return


class PreviewServer(http.server.ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True

    def handle_error(self, request, client_address):
        err = sys.exc_info()[1]
        if isinstance(err, CLIENT_DISCONNECT):
            return
        super().handle_error(request, client_address)


def make_server(host: str, port: int, directory: Path) -> PreviewServer:
    handler = functools.partial(Handler, directory=str(directory))
    return PreviewServer((host, port), handler)


def main() -> None:
    parser = argparse.ArgumentParser(description="Preview the RoseGold documentation site")
    parser.add_argument("--port", type=int, default=8000)
    parser.add_argument("--build", action="store_true", help="rebuild before serving")
    args = parser.parse_args()
    if args.build or not (DIST / "index.html").is_file():
        subprocess.check_call([sys.executable, str(SITE / "build.py")])
    os.chdir(DIST)
    with make_server("127.0.0.1", args.port, DIST) as httpd:
        print(f"serving http://127.0.0.1:{args.port}/")
        httpd.serve_forever()


if __name__ == "__main__":
    main()
