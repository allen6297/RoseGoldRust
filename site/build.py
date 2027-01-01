#!/usr/bin/env python3
"""Build the RoseGold documentation site from docs/, README, and the wasm runtime."""

from __future__ import annotations

import html
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = Path(__file__).resolve().parent
SRC = SITE / "src"
DIST = SITE / "dist"
DOCS = ROOT / "docs"
VERSION = "0.1.0"
RELEASE = f"https://github.com/allen6297/RoseGoldRust/releases/tag/v{VERSION}"
DOWNLOAD = f"https://github.com/allen6297/RoseGoldRust/releases/download/v{VERSION}"
GITHUB = "https://github.com/allen6297/RoseGoldRust"
RGIDE = "https://github.com/allen6297/RGIDE"

NAV = [
    ("/", "Home"),
    ("/docs/", "Docs"),
    ("/playground/", "Playground"),
]

DOC_NAV = [
    ("Guide", [
        ("/docs/getting-started/", "Getting started"),
        ("/docs/syntax/", "Syntax basics"),
        ("/docs/types/", "Types"),
        ("/docs/data-types/", "Structs, classes, enums, traits"),
        ("/docs/generics/", "Generics"),
        ("/docs/match/", "Match"),
        ("/docs/errors/", "Errors"),
        ("/docs/closures/", "Closures"),
        ("/docs/macros/", "Macros"),
        ("/docs/async/", "Async"),
        ("/docs/modules/", "Modules and imports"),
        ("/docs/ffi/", "FFI"),
    ]),
    ("Reference", [
        ("/docs/language/", "Language reference"),
        ("/docs/stdlib/", "Standard library"),
        ("/docs/os/", "OS and runtime"),
        ("/docs/ui/", "UI"),
        ("/docs/cli/", "CLI"),
        ("/docs/markdown/", "Markdown scripts"),
        ("/docs/web/", "Web"),
        ("/docs/mobile/", "Mobile"),
        ("/docs/testing/", "Tests"),
        ("/docs/lsp/", "LSP"),
        ("/docs/dap/", "DAP"),
        ("/docs/godot/", "Godot"),
        ("/docs/terralite/", "TerraLite"),
    ]),
]

KEYWORDS = {
    "fn", "import", "from", "as", "is", "pub", "abstract", "final", "static",
    "private", "protected", "mod", "class", "trait", "extends", "for", "in",
    "super", "enum", "match", "switch", "var", "const", "export", "struct",
    "data", "impl", "signal", "return", "pass", "break", "continue", "if",
    "elif", "else", "while", "try", "do", "throws", "throw", "catch", "async",
    "await", "true", "false", "null", "macro", "extern", "class_name",
    "singleton", "new",
}
TYPES = {
    "Int", "Float", "String", "Str", "Bool", "Void", "Ptr", "Array", "Map",
    "Range", "Future",
}


def slugify(text: str) -> str:
    text = re.sub(r"<[^>]+>", "", text)
    text = html.unescape(text).strip().lower()
    text = re.sub(r"[^\w\s-]", "", text, flags=re.UNICODE)
    text = re.sub(r"[-\s]+", "-", text).strip("-")
    return text or "section"


def highlight_rg(source: str) -> str:
    out = []
    i = 0
    n = len(source)

    def peek(k=0):
        j = i + k
        return source[j] if j < n else ""

    while i < n:
        ch = source[i]
        nxt = peek(1)
        if ch == "/" and nxt == "#":
            j = source.find("#/", i + 2)
            j = n if j < 0 else j + 2
            out.append(f'<span class="tok-comment">{html.escape(source[i:j])}</span>')
            i = j
            continue
        if (ch == "/" and nxt == "/") or ch == "#":
            j = source.find("\n", i)
            j = n if j < 0 else j
            out.append(f'<span class="tok-comment">{html.escape(source[i:j])}</span>')
            i = j
            continue
        if ch == "f" and nxt == '"':
            j = i + 2
            while j < n:
                if source[j] == "\\" and j + 1 < n:
                    j += 2
                    continue
                if source[j] == '"':
                    j += 1
                    break
                j += 1
            out.append(f'<span class="tok-string">{html.escape(source[i:j])}</span>')
            i = j
            continue
        if ch == '"':
            j = i + 1
            while j < n:
                if source[j] == "\\" and j + 1 < n:
                    j += 2
                    continue
                if source[j] == '"':
                    j += 1
                    break
                j += 1
            out.append(f'<span class="tok-string">{html.escape(source[i:j])}</span>')
            i = j
            continue
        if ch.isdigit() or (ch == "." and nxt.isdigit()):
            j = i + 1
            seen_dot = ch == "."
            while j < n and (source[j].isdigit() or (source[j] == "." and not seen_dot)):
                if source[j] == ".":
                    seen_dot = True
                j += 1
            out.append(f'<span class="tok-number">{html.escape(source[i:j])}</span>')
            i = j
            continue
        if ch.isalpha() or ch == "_":
            j = i + 1
            while j < n and (source[j].isalnum() or source[j] == "_"):
                j += 1
            word = source[i:j]
            if word in KEYWORDS or word in {"true", "false", "null"}:
                cls = "tok-keyword" if word not in {"true", "false", "null"} else "tok-literal"
                out.append(f'<span class="{cls}">{html.escape(word)}</span>')
            elif word in TYPES:
                out.append(f'<span class="tok-type">{html.escape(word)}</span>')
            elif j < n and source[j] == "(":
                out.append(f'<span class="tok-fn">{html.escape(word)}</span>')
            else:
                out.append(html.escape(word))
            i = j
            continue
        if ch == "@" and (nxt.isalpha() or nxt == "_"):
            j = i + 2
            while j < n and (source[j].isalnum() or source[j] == "_"):
                j += 1
            out.append(f'<span class="tok-attr">{html.escape(source[i:j])}</span>')
            i = j
            continue
        out.append(html.escape(ch))
        i += 1
    return "".join(out)


def inline(text: str, link_map: dict[str, str], page_url: str) -> str:
    parts: list[str] = []
    plain: list[str] = []
    i = 0
    n = len(text)

    def flush_plain() -> None:
        if not plain:
            return
        chunk = html.escape("".join(plain))
        chunk = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", chunk)
        chunk = re.sub(r"(?<!\*)\*(?!\*)(.+?)(?<!\*)\*(?!\*)", r"<em>\1</em>", chunk)
        parts.append(chunk)
        plain.clear()

    while i < n:
        if text[i] == "`":
            flush_plain()
            j = text.find("`", i + 1)
            if j < 0:
                plain.append(text[i:])
                break
            parts.append(f"<code>{html.escape(text[i + 1:j])}</code>")
            i = j + 1
            continue
        if text[i] == "[":
            m = re.match(r"\[([^\]]+)\]\(([^)]+)\)", text[i:])
            if m:
                flush_plain()
                label, href = m.group(1), m.group(2)
                href = rewrite_href(href, link_map, page_url)
                extra = ' target="_blank" rel="noopener"' if href.startswith("http") else ""
                parts.append(
                    f'<a href="{html.escape(href, quote=True)}"{extra}>{inline(label, link_map, page_url)}</a>'
                )
                i += m.end()
                continue
        plain.append(text[i])
        i += 1
    flush_plain()
    return "".join(parts)


def rewrite_href(href: str, link_map: dict[str, str], page_url: str) -> str:
    if href.startswith(("http://", "https://", "mailto:", "#")):
        return href
    if href.startswith("/"):
        path, frag = (href.split("#", 1) + [""])[:2]
        mapped = path if path.endswith("/") or path == "/" else path
        return rel_url(page_url, mapped) + (("#" + frag) if frag else "")
    path, frag = (href.split("#", 1) + [""])[:2]
    path = path.replace("\\", "/")
    name = Path(path).name
    mapped = link_map.get(path) or link_map.get(name) or link_map.get(path.lstrip("./"))
    if mapped:
        href = mapped
        if frag:
            href += "#" + frag
        return rel_url(page_url, href)
    if path.endswith(".md"):
        stem = Path(path).stem
        mapped = link_map.get(stem + ".md") or f"/docs/{stem}/"
        href = mapped + (("#" + frag) if frag else "")
        return rel_url(page_url, href)
    return href


def rel_url(from_url: str, to_url: str) -> str:
    if to_url.startswith(("http://", "https://", "#")):
        return to_url
    from_parts = [p for p in from_url.split("/") if p]
    to_parts = [p for p in to_url.split("/") if p]
    # from_url like /docs/syntax/ -> directory
    if from_url.endswith("/") or from_url == "/":
        pass
    else:
        from_parts = from_parts[:-1]
    i = 0
    while i < len(from_parts) and i < len(to_parts) and from_parts[i] == to_parts[i]:
        i += 1
    up = [".."] * (len(from_parts) - i)
    down = to_parts[i:]
    rel = "/".join(up + down)
    if not rel:
        rel = "./"
    elif to_url.endswith("/") and not rel.endswith("/"):
        rel += "/"
    return rel


def parse_table(lines: list[str]) -> str:
    rows = []
    for line in lines:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        rows.append(cells)
    if len(rows) < 2:
        return "<p>" + html.escape("\n".join(lines)) + "</p>"
    header, body = rows[0], rows[2:] if re.match(r"^[\s|:-]+$", lines[1]) else rows[1:]
    out = ["<table><thead><tr>"]
    for cell in header:
        out.append(f"<th>{cell}</th>")
    out.append("</tr></thead><tbody>")
    for row in body:
        out.append("<tr>")
        for cell in row:
            out.append(f"<td>{cell}</td>")
        out.append("</tr>")
    out.append("</tbody></table>")
    return "".join(out)


def md_to_html(source: str, link_map: dict[str, str], page_url: str) -> tuple[str, list[tuple[int, str, str]]]:
    lines = source.replace("\r\n", "\n").split("\n")
    out: list[str] = []
    toc: list[tuple[int, str, str]] = []
    i = 0
    n = len(lines)

    def flush_para(buf: list[str]) -> None:
        if buf:
            text = " ".join(x.strip() for x in buf)
            out.append(f"<p>{inline(text, link_map, page_url)}</p>")
            buf.clear()

    para: list[str] = []
    while i < n:
        line = lines[i]
        if line.startswith("```"):
            flush_para(para)
            lang = line[3:].strip()
            i += 1
            block = []
            while i < n and not lines[i].startswith("```"):
                block.append(lines[i])
                i += 1
            code = "\n".join(block)
            if lang in {"rg", "rosegold"}:
                rendered = highlight_rg(code)
            else:
                rendered = html.escape(code)
            cls = f' class="language-{html.escape(lang)}"' if lang else ""
            out.append(f"<pre><code{cls}>{rendered}</code></pre>")
            i += 1
            continue
        if re.match(r"^#{1,6} ", line):
            flush_para(para)
            level = len(line) - len(line.lstrip("#"))
            title = line[level:].strip()
            hid = slugify(title)
            toc.append((level, title, hid))
            out.append(f'<h{level} id="{hid}">{inline(title, link_map, page_url)}</h{level}>')
            i += 1
            continue
        if line.strip() == "---":
            flush_para(para)
            out.append("<hr>")
            i += 1
            continue
        if "|" in line and i + 1 < n and re.match(r"^\s*\|?[\s:-]+\|", lines[i + 1]):
            flush_para(para)
            table_lines = [line]
            i += 1
            while i < n and "|" in lines[i]:
                table_lines.append(lines[i])
                i += 1
            rendered_rows = []
            for tl in table_lines:
                cells = [inline(c.strip(), link_map, page_url) for c in tl.strip().strip("|").split("|")]
                rendered_rows.append("| " + " | ".join(cells) + " |")
            out.append(parse_table(rendered_rows))
            continue
        if re.match(r"^\s*[-*] ", line) or re.match(r"^\s*\d+\. ", line):
            flush_para(para)
            ordered = bool(re.match(r"^\s*\d+\. ", line))
            tag = "ol" if ordered else "ul"
            out.append(f"<{tag}>")
            while i < n and (re.match(r"^\s*[-*] ", lines[i]) or re.match(r"^\s*\d+\. ", lines[i])):
                item = re.sub(r"^\s*(?:[-*] |\d+\. )", "", lines[i])
                out.append(f"<li>{inline(item, link_map, page_url)}</li>")
                i += 1
            out.append(f"</{tag}>")
            continue
        if line.startswith("> "):
            flush_para(para)
            quote = []
            while i < n and lines[i].startswith("> "):
                quote.append(lines[i][2:])
                i += 1
            out.append(f"<blockquote><p>{inline(' '.join(quote), link_map, page_url)}</p></blockquote>")
            continue
        if not line.strip():
            flush_para(para)
            i += 1
            continue
        para.append(line)
        i += 1
    flush_para(para)
    return "\n".join(out), toc


def split_headings(source: str) -> list[tuple[int, str, str]]:
    """Return (level, title, markdown including heading) for each heading."""
    lines = source.replace("\r\n", "\n").split("\n")
    sections: list[tuple[int, str, list[str]]] = []
    preamble: list[str] = []
    current = None
    in_fence = False
    for line in lines:
        if line.startswith("```"):
            in_fence = not in_fence
        if not in_fence and re.match(r"^#{1,6} ", line):
            if current is not None:
                sections.append(current)
            elif preamble:
                sections.append((0, "", preamble))
                preamble = []
            level = len(line) - len(line.lstrip("#"))
            title = line[level:].strip()
            current = (level, title, [line])
            continue
        if current is None:
            preamble.append(line)
        else:
            current[2].append(line)
    if current is not None:
        sections.append(current)
    elif preamble:
        sections.append((0, "", preamble))
    return [(lvl, title, "\n".join(body).strip() + "\n") for lvl, title, body in sections]


def heading_key(title: str) -> str:
    return re.sub(r"[`]", "", title).strip().lower()


def extract_sections(source: str, titles: list[str], drop_child: list[str] | None = None) -> str:
    wanted = {heading_key(t) for t in titles}
    drop = {heading_key(t) for t in (drop_child or [])}
    sections = split_headings(source)
    out = []
    include_until = 0
    skipping_child = False
    skip_level = 0
    for level, title, body in sections:
        key = heading_key(title)
        if skipping_child:
            if level > skip_level:
                continue
            skipping_child = False
        if include_until:
            if level > include_until:
                if key in drop:
                    skipping_child = True
                    skip_level = level
                    continue
                out.append(body)
                continue
            include_until = 0
        if key in wanted:
            out.append(body)
            include_until = level
    return "\n".join(out).strip() + "\n"


def with_title(title: str, markdown: str) -> str:
    text = markdown.lstrip()
    if text.startswith("# "):
        return markdown
    return f"# {title}\n\n{markdown}"


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def link_map() -> dict[str, str]:
    return {
        "language.md": "/docs/language/",
        "docs/language.md": "/docs/language/",
        "stdlib.md": "/docs/stdlib/",
        "docs/stdlib.md": "/docs/stdlib/",
        "os.md": "/docs/os/",
        "docs/os.md": "/docs/os/",
        "ui.md": "/docs/ui/",
        "docs/ui.md": "/docs/ui/",
        "web.md": "/docs/web/",
        "docs/web.md": "/docs/web/",
        "mobile.md": "/docs/mobile/",
        "docs/mobile.md": "/docs/mobile/",
        "markdown.md": "/docs/markdown/",
        "docs/markdown.md": "/docs/markdown/",
        "testing.md": "/docs/testing/",
        "docs/testing.md": "/docs/testing/",
        "lsp.md": "/docs/lsp/",
        "docs/lsp.md": "/docs/lsp/",
        "dap.md": "/docs/dap/",
        "docs/dap.md": "/docs/dap/",
        "guiapi.md": "/docs/terralite/",
        "settingsapi.md": "/docs/terralite/",
        "terralite-builtins.md": "/docs/terralite/",
        "docs/guiapi.md": "/docs/terralite/",
        "docs/settingsapi.md": "/docs/terralite/",
        "docs/terralite-builtins.md": "/docs/terralite/",
        "README.md": "/docs/getting-started/",
        "../README.md": "/docs/getting-started/",
        "godot/README.md": "/docs/godot/",
        "../godot/README.md": "/docs/godot/",
        "../godot/addons/rosegold": GITHUB + "/tree/master/godot/addons/rosegold",
        "vscode/README.md": GITHUB + "/blob/master/vscode/README.md",
        "zed/README.md": GITHUB + "/blob/master/zed/README.md",
        "editor/README.md": GITHUB + "/blob/master/editor/README.md",
        ".github/workflows/ci.yml": GITHUB + "/blob/master/.github/workflows/ci.yml",
        ".github/workflows/release.yml": GITHUB + "/blob/master/.github/workflows/release.yml",
    }


def layout(page_url: str, title: str, body: str, *, docs: bool = False, playground: bool = False) -> str:
    css = rel_url(page_url, "/css/site.css")
    js = rel_url(page_url, "/js/site.js")
    home = rel_url(page_url, "/")
    nav = []
    for href, label in NAV:
        current = ' aria-current="page"' if (href == page_url or (href != "/" and page_url.startswith(href))) else ""
        nav.append(f'<a href="{rel_url(page_url, href)}"{current}>{label}</a>')
    sidebar = ""
    if docs:
        blocks = []
        for group, items in DOC_NAV:
            links = []
            for href, label in items:
                current = ' aria-current="page"' if page_url.rstrip("/") + "/" == href or page_url == href else ""
                links.append(f'<a href="{rel_url(page_url, href)}"{current}>{html.escape(label)}</a>')
            blocks.append(f'<p class="side-label">{html.escape(group)}</p>' + "".join(links))
        sidebar = '<aside class="sidebar" id="sidebar">' + "".join(blocks) + "</aside>"
    extra_js = ""
    if playground:
        extra_js = (
            f'<script src="{rel_url(page_url, "/js/highlight.js")}"></script>\n'
            f'<script type="module" src="{rel_url(page_url, "/js/playground.js")}"></script>'
        )
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(title if title == "RoseGold" else title + " · RoseGold")}</title>
<meta name="description" content="RoseGold is a small statically checked language. Documentation, downloads, and an in-browser playground.">
<link rel="stylesheet" href="{css}">
<script>
try {{
  const stored = localStorage.getItem("rg-theme");
  const dark = stored ? stored === "dark" : window.matchMedia("(prefers-color-scheme: dark)").matches;
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}} catch (e) {{}}
</script>
</head>
<body class="{'docs-body' if docs else ''}{' playground-body' if playground else ''}">
<header class="top">
  <a class="brand" href="{home}"><span class="mark"></span> RoseGold</a>
  <button class="nav-toggle" type="button" aria-expanded="false" aria-controls="site-nav">Menu</button>
  <nav id="site-nav">{''.join(nav)}
    <a href="{GITHUB}" target="_blank" rel="noopener">GitHub</a>
    <button class="theme-toggle" type="button" id="theme-toggle">Theme</button>
  </nav>
</header>
<div class="shell">
{sidebar}
<main class="content">
{body}
</main>
</div>
<footer class="foot">
  <p>RoseGold v{VERSION} · <a href="{GITHUB}">Source</a> · <a href="{RGIDE}">RGIDE</a> · <a href="{RELEASE}">Release</a></p>
</footer>
<script src="{js}"></script>
{extra_js}
</body>
</html>
"""


def write_page(url: str, title: str, body: str, **kwargs) -> None:
    if url == "/":
        path = DIST / "index.html"
    else:
        path = DIST / url.strip("/") / "index.html"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(layout(url if url.endswith("/") or url == "/" else url + "/", title, body, **kwargs), encoding="utf-8")


def landing_html() -> str:
    sample = highlight_rg(
        'fn main(): Int {\n    print("hello");\n    return 0;\n}\n'
    )
    linux = f"{DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-unknown-linux-gnu.tar.gz"
    windows = f"{DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-pc-windows-msvc.zip"
    mac_arm = f"{DOWNLOAD}/rosegold-rg-{VERSION}-aarch64-apple-darwin.tar.gz"
    mac_intel = f"{DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-apple-darwin.tar.gz"
    sums = f"{DOWNLOAD}/SHA256SUMS.txt"
    return f"""
<section class="hero">
  <p class="eyebrow">v{VERSION}</p>
  <h1>RoseGold</h1>
  <p class="lede">A small statically checked language in <code>.rg</code> files. The same parser, checker, and bytecode VM run as the <code>rg</code> CLI and in this site’s playground.</p>
  <div class="hero-actions">
    <a class="btn primary" href="playground/">Open the playground</a>
    <a class="btn" href="docs/getting-started/">Get started</a>
    <a class="btn" href="{GITHUB}">GitHub</a>
    <a class="btn" href="{RGIDE}">RGIDE</a>
  </div>
</section>
<section class="sample">
  <h2>Hello</h2>
  <pre><code class="language-rg">{sample}</code></pre>
  <p>Statements end with <code>;</code>. <code>fn main(): Int</code> is the program entry, and the returned <code>Int</code> is the process exit code.</p>
</section>
<section class="install">
  <h2>Install v{VERSION}</h2>
  <p>Download a release archive. Each archive contains <code>rg</code> (or <code>rg.exe</code>), <code>builtin/</code>, <code>native/</code>, and the README. Keep <code>builtin/</code> and <code>native/</code> next to the binary. Checksums: <a href="{sums}">SHA256SUMS.txt</a>.</p>
  <div class="downloads">
    <a class="card" href="{windows}"><strong>Windows</strong><span>x86_64-pc-windows-msvc.zip</span></a>
    <a class="card" href="{linux}"><strong>Linux</strong><span>x86_64-unknown-linux-gnu.tar.gz</span></a>
    <a class="card" href="{mac_arm}"><strong>macOS Apple Silicon</strong><span>aarch64-apple-darwin.tar.gz</span></a>
    <a class="card" href="{mac_intel}"><strong>macOS Intel</strong><span>x86_64-apple-darwin.tar.gz</span></a>
  </div>
  <h3>Linux</h3>
  <pre><code>tar -xzf rosegold-rg-{VERSION}-x86_64-unknown-linux-gnu.tar.gz
cd rosegold-rg-{VERSION}-x86_64-unknown-linux-gnu
./rg version
./rg run path/to/program.rg</code></pre>
  <h3>Windows</h3>
  <p>Unzip <code>rosegold-rg-{VERSION}-x86_64-pc-windows-msvc.zip</code>, then run <code>rg.exe version</code> from the extracted folder.</p>
  <h3>macOS</h3>
  <pre><code>tar -xzf rosegold-rg-{VERSION}-aarch64-apple-darwin.tar.gz
cd rosegold-rg-{VERSION}-aarch64-apple-darwin
./rg version
./rg run path/to/program.rg</code></pre>
  <p>Intel Macs use the <code>x86_64-apple-darwin</code> archive. Full notes: <a href="{RELEASE}">GitHub release v{VERSION}</a>.</p>
</section>
<section class="features">
  <h2>What you get</h2>
  <ul class="feature-grid">
    <li><strong>Checked language</strong><span>Types, structs, classes, enums, traits, generics, match, errors, closures, macros, async, and modules.</span></li>
    <li><strong>Standard library</strong><span>math, str, collections, io, json, http, regex, time, ui, audio, and more.</span></li>
    <li><strong>Tooling</strong><span>CLI, REPL, tests, LSP, DAP, Markdown scripts, and RGIDE.</span></li>
    <li><strong>Playground</strong><span>Compile and run in the browser with the WebAssembly build of the toolchain.</span></li>
  </ul>
</section>
"""


def getting_started_md() -> str:
    readme = read(ROOT / "README.md")
    language = extract_sections(readme, ["Language"])
    quickstart = extract_sections(readme, ["Quickstart"])
    quickstart = quickstart.replace("<version>", VERSION)
    return f"""# Getting started

RoseGold is a small statically checked language in `.rg` files. This repository is the Rust toolchain: parser, checker, tree-walk interpreter, bytecode VM, LLVM backend, language service, Godot 4 host, and the `rg` CLI.

Try a program in the [playground](/playground/) without installing anything.

{language}

## Install v{VERSION}

Download a release archive from [{RELEASE}]({RELEASE}).

| Target | Archive |
| --- | --- |
| Linux `x86_64-unknown-linux-gnu` | [rosegold-rg-{VERSION}-x86_64-unknown-linux-gnu.tar.gz]({DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-unknown-linux-gnu.tar.gz) |
| Windows `x86_64-pc-windows-msvc` | [rosegold-rg-{VERSION}-x86_64-pc-windows-msvc.zip]({DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-pc-windows-msvc.zip) |
| macOS Apple Silicon `aarch64-apple-darwin` | [rosegold-rg-{VERSION}-aarch64-apple-darwin.tar.gz]({DOWNLOAD}/rosegold-rg-{VERSION}-aarch64-apple-darwin.tar.gz) |
| macOS Intel `x86_64-apple-darwin` | [rosegold-rg-{VERSION}-x86_64-apple-darwin.tar.gz]({DOWNLOAD}/rosegold-rg-{VERSION}-x86_64-apple-darwin.tar.gz) |

{quickstart}

## Next

- [Syntax basics](/docs/syntax/)
- [Standard library](/docs/stdlib/)
- [CLI](/docs/cli/)
- [Playground](/playground/)
"""


def docs_index_html(page_url: str) -> str:
    parts = ["<h1>Documentation</h1>",
             "<p>These pages are generated from <code>docs/</code> and the README so they stay in sync with the repository.</p>"]
    for group, items in DOC_NAV:
        parts.append(f"<h2>{html.escape(group)}</h2><ul>")
        for href, label in items:
            parts.append(f'<li><a href="{rel_url(page_url, href)}">{html.escape(label)}</a></li>')
        parts.append("</ul>")
    return "\n".join(parts)


def playground_html() -> str:
    return """
<section class="playground">
  <div class="pg-toolbar">
    <label>Example
      <select id="example-select"></select>
    </label>
    <button type="button" class="btn primary" id="run-btn">Run</button>
    <button type="button" class="btn" id="share-btn">Copy share link</button>
    <span id="status" class="status">Loading runtime…</span>
  </div>
  <p class="pg-note">The playground runs the WebAssembly build of the parser, checker, and bytecode VM. <code>std.ui</code> opens a window as a panel in the output area. The host filesystem, processes, and HTTP are not available here.</p>
  <div class="pg-grid">
    <div class="editor-wrap">
      <pre class="highlight" id="highlight" aria-hidden="true"></pre>
      <textarea id="editor" spellcheck="false" autocomplete="off" autocapitalize="off"></textarea>
    </div>
    <div class="pg-out">
      <h2>Output</h2>
      <pre id="stdout" class="out"></pre>
      <h2>Window</h2>
      <div id="rg-ui-root" class="rg-ui-root"></div>
      <h2>Diagnostics</h2>
      <ol id="diags" class="diags"></ol>
      <div id="files"></div>
    </div>
  </div>
</section>
"""


def ensure_wasm() -> Path:
    env = os.environ.copy()
    candidates = [
        Path(env["ROSEGOLD_WASM"]) if env.get("ROSEGOLD_WASM") else None,
        ROOT / "target" / "wasm32-unknown-unknown" / "release" / "rosegold_wasm.wasm",
        ROOT / "target" / "wasm32-unknown-unknown" / "debug" / "rosegold_wasm.wasm",
    ]
    for path in candidates:
        if path and path.is_file():
            return path
    print("building rosegold-wasm…", file=sys.stderr)
    subprocess.check_call(
        ["rustup", "target", "add", "wasm32-unknown-unknown"],
        cwd=ROOT,
    )
    subprocess.check_call(
        ["cargo", "build", "-p", "rosegold-wasm", "--target", "wasm32-unknown-unknown", "--release"],
        cwd=ROOT,
    )
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "rosegold_wasm.wasm"
    if not wasm.is_file():
        raise SystemExit("wasm runtime build produced no rosegold_wasm.wasm")
    return wasm


def copy_static() -> None:
    for folder in ("css", "js"):
        src = SRC / folder
        dst = DIST / folder
        if dst.exists():
            shutil.rmtree(dst)
        shutil.copytree(src, dst)
    host = ROOT / "web" / "host.js"
    shutil.copy2(host, DIST / "js" / "host.js")
    shutil.copy2(ROOT / "web" / "ui.js", DIST / "js" / "ui.js")


def write_examples() -> None:
    examples = []
    folder = SRC / "examples"
    out_dir = DIST / "examples"
    out_dir.mkdir(parents=True, exist_ok=True)
    paths = sorted(folder.glob("*.rg"), key=lambda p: (p.stem != "hello", p.stem))
    for path in paths:
        shutil.copy2(path, out_dir / path.name)
        title = path.stem.replace("-", " ").replace("_", " ")
        examples.append({"id": path.stem, "title": title[:1].upper() + title[1:], "file": f"examples/{path.name}"})
    (DIST / "examples" / "index.json").write_text(json.dumps(examples, indent=2), encoding="utf-8")


def build_docs() -> None:
    maps = link_map()
    language = read(DOCS / "language.md")
    pages = {
        "/docs/": ("Documentation", docs_index_html("/docs/"), True),
        "/docs/getting-started/": ("Getting started", getting_started_md(), False),
        "/docs/syntax/": ("Syntax basics", with_title("Syntax basics", extract_sections(
            language,
            ["Lexical structure", "Variables", "Operators", "Functions", "Control flow", "Built-in functions", "Program structure summary"],
            drop_child=["Closures", "UFCS and method calls", "match and switch"],
        )), False),
        "/docs/types/": ("Types", with_title("Types", extract_sections(language, ["Types"])), False),
        "/docs/data-types/": ("Structs, classes, enums, traits", with_title("Structs, classes, enums, and traits", extract_sections(
            language, ["Data types"], drop_child=["Generics"]
        )), False),
        "/docs/generics/": ("Generics", with_title("Generics", extract_sections(language, ["Generics"])), False),
        "/docs/match/": ("Match", with_title("Match", extract_sections(language, ["match and switch"])), False),
        "/docs/errors/": ("Errors", with_title("Errors", extract_sections(language, ["Error handling"])), False),
        "/docs/closures/": ("Closures", with_title("Closures", extract_sections(language, ["Closures", "UFCS and method calls"])), False),
        "/docs/macros/": ("Macros", with_title("Macros", extract_sections(language, ["Macros and attributes"])), False),
        "/docs/async/": ("Async", with_title("Async", extract_sections(language, ["Async"])), False),
        "/docs/modules/": ("Modules and imports", with_title("Modules and imports", extract_sections(language, ["Modules and imports"])), False),
        "/docs/ffi/": ("FFI", with_title("FFI", extract_sections(language, ["extern FFI"])), False),
        "/docs/language/": ("Language reference", language, False),
        "/docs/stdlib/": ("Standard library", read(DOCS / "stdlib.md"), False),
        "/docs/os/": ("OS and runtime", read(DOCS / "os.md"), False),
        "/docs/ui/": ("UI", read(DOCS / "ui.md"), False),
        "/docs/cli/": ("CLI", "# CLI\n\n" + extract_sections(language, ["Execution modes and CLI"]) + "\n\n" + extract_sections(read(ROOT / "README.md"), ["CLI"]) + "\n\n## Markdown blocks\n\n" + extract_sections(read(DOCS / "markdown.md"), ["Block list", "Single block"]) + "\n\nSee also [Markdown scripts](/docs/markdown/), [Tests](/docs/testing/), [LSP](/docs/lsp/), [DAP](/docs/dap/), and [Web](/docs/web/).\n", False),
        "/docs/markdown/": ("Markdown scripts", read(DOCS / "markdown.md"), False),
        "/docs/web/": ("Web", read(DOCS / "web.md"), False),
        "/docs/mobile/": ("Mobile", read(DOCS / "mobile.md"), False),
        "/docs/testing/": ("Tests", read(DOCS / "testing.md"), False),
        "/docs/lsp/": ("LSP", read(DOCS / "lsp.md"), False),
        "/docs/dap/": ("DAP", read(DOCS / "dap.md"), False),
        "/docs/godot/": ("Godot", read(ROOT / "godot" / "README.md"), False),
        "/docs/terralite/": ("TerraLite", read(DOCS / "terralite-builtins.md") + "\n\n" + read(DOCS / "guiapi.md") + "\n\n" + read(DOCS / "settingsapi.md"), False),
    }
    for url, (title, source, raw) in pages.items():
        if url == "/docs/":
            write_page(url, title, source, docs=True)
            continue
        html_body, toc = md_to_html(source, maps, url)
        if toc:
            items = "".join(
                f'<li class="toc-{level}"><a href="#{hid}">{html.escape(t)}</a></li>'
                for level, t, hid in toc if level <= 3
            )
            html_body = f'<nav class="toc"><p>On this page</p><ol>{items}</ol></nav>\n' + html_body
        write_page(url, title, html_body, docs=True)


def main() -> None:
    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir(parents=True)
    wasm = ensure_wasm()
    (DIST / "wasm").mkdir()
    shutil.copy2(wasm, DIST / "wasm" / "rosegold_wasm.wasm")
    copy_static()
    write_examples()
    write_page("/", "RoseGold", landing_html())
    write_page("/playground/", "Playground", playground_html(), playground=True)
    build_docs()
    not_found = "<h1>Page not found</h1><p><a href=\"./\">Back to RoseGold</a></p>"
    (DIST / "404.html").write_text(layout("/", "Not found", not_found), encoding="utf-8")
    print(f"wrote {DIST}")


if __name__ == "__main__":
    main()
