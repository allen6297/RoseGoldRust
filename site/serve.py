#!/usr/bin/env python3
"""Serve site/dist locally. Builds first when dist is missing."""

from __future__ import annotations

import argparse
import http.server
import os
import socketserver
import subprocess
import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent
DIST = SITE / "dist"


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".json": "application/json",
    }

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


def main() -> None:
    parser = argparse.ArgumentParser(description="Preview the RoseGold documentation site")
    parser.add_argument("--port", type=int, default=8000)
    parser.add_argument("--build", action="store_true", help="rebuild before serving")
    args = parser.parse_args()
    if args.build or not (DIST / "index.html").is_file():
        subprocess.check_call([sys.executable, str(SITE / "build.py")])
    os.chdir(DIST)
    socketserver.TCPServer.allow_reuse_address = True
    with socketserver.TCPServer(("127.0.0.1", args.port), Handler) as httpd:
        print(f"serving http://127.0.0.1:{args.port}/")
        httpd.serve_forever()


if __name__ == "__main__":
    main()
