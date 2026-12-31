import { renderResult } from "./host.js";

const ENTRY = "/app/main.rg";

const NATIVE = [
  {
    test: /\bimport\s+(std\.)?ui\b|\bfrom\s+(std\.)?ui\b|\bui\.open\b/,
    message:
      "std.ui web backend is not available. The playground cannot open native windows. Hidden windows still run. Use rg on a desktop host for a visible window.",
  },
  {
    test: /\bimport\s+(std\.)?process\b|\bprocess\.(run|env|has_env)\b/,
    message:
      "process APIs need a native host. The playground cannot start programs or read environment variables.",
  },
  {
    test: /\bimport\s+(std\.)?http\b|\bhttp\.(get|request)\b/,
    message:
      "HTTP is not available in the playground. Run the program with rg, or use rg web --serve on a local machine.",
  },
  {
    test: /\bimport\s+(std\.)?io\b|\bio\.(read_text|write_text|read_line|exists|list_dir)\b/,
    message:
      "The playground has no access to your computer’s files. std.io uses an in-memory filesystem rooted at /app.",
    warnOnly: true,
  },
  {
    test: /\bextern\s+(c|lua|rust|cpp)\b/,
    message:
      "extern FFI, Lua, and native libraries are not available in the browser playground.",
  },
];

const editor = document.getElementById("editor");
const highlight = document.getElementById("highlight");
const stdoutEl = document.getElementById("stdout");
const diagsEl = document.getElementById("diags");
const filesEl = document.getElementById("files");
const statusEl = document.getElementById("status");
const exampleSelect = document.getElementById("example-select");
const runBtn = document.getElementById("run-btn");
const shareBtn = document.getElementById("share-btn");

let wasmBytes = null;
let examples = [];

function setStatus(text, kind) {
  statusEl.textContent = text;
  statusEl.className = "status" + (kind ? " " + kind : "");
}

function paint() {
  highlight.innerHTML = window.highlightRoseGold(editor.value) + "\n";
}

function encodeShare(code) {
  const bytes = new TextEncoder().encode(code);
  let bin = "";
  bytes.forEach((b) => {
    bin += String.fromCharCode(b);
  });
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

function decodeShare(hash) {
  const raw = hash.replace(/-/g, "+").replace(/_/g, "/");
  const pad = raw.length % 4 === 0 ? "" : "=".repeat(4 - (raw.length % 4));
  const bin = atob(raw + pad);
  const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
  return new TextDecoder().decode(bytes);
}

function readHash() {
  const hash = location.hash.replace(/^#/, "");
  const params = new URLSearchParams(hash);
  if (params.has("code")) {
    try {
      return decodeShare(params.get("code"));
    } catch (err) {
      return null;
    }
  }
  return null;
}

function writeHash(code) {
  const next = "#code=" + encodeShare(code);
  if (location.hash !== next) {
    history.replaceState(null, "", next);
  }
}

function nativeNotes(source) {
  return NATIVE.filter((item) => item.test.test(source));
}

function rewriteMessage(message) {
  if (!message) return message;
  if (message.includes("cannot create window")) {
    return message + "\nstd.ui windows need a desktop host. The playground cannot open native windows.";
  }
  if (message.includes("process.run is not available in the browser")) {
    return message + "\nThe playground cannot start other programs.";
  }
  if (message.includes("http:") || message.includes("XMLHttpRequest")) {
    return message + "\nHTTP is not available in the playground.";
  }
  if (
    message.includes("cannot read") ||
    message.includes("no such file") ||
    message.includes("path outside sandbox")
  ) {
    return message + "\nThe playground cannot read or write files on your computer.";
  }
  return message;
}

function parseLocated(message) {
  const m = /(?:in\s+\S+\s+)?at\s+(\d+):(\d+)/.exec(message || "");
  if (!m) return null;
  return { line: Number(m[1]), col: Number(m[2]) };
}

function showDiags(items) {
  diagsEl.innerHTML = "";
  for (const item of items) {
    const li = document.createElement("li");
    li.className = item.severity || "error";
    const line = item.line ? "line " + item.line : "runtime";
    const col = item.col ? ":" + item.col : "";
    li.textContent = line + col + " — " + (item.message || "");
    if (item.line) {
      li.tabIndex = 0;
      li.style.cursor = "pointer";
      li.addEventListener("click", () => jumpToLine(item.line));
    }
    diagsEl.appendChild(li);
  }
}

function jumpToLine(line) {
  const lines = editor.value.split("\n");
  let pos = 0;
  for (let i = 0; i < line - 1 && i < lines.length; i++) {
    pos += lines[i].length + 1;
  }
  editor.focus();
  editor.setSelectionRange(pos, pos + (lines[line - 1] || "").length);
}

function utf8Bytes(text) {
  return new TextEncoder().encode(text);
}

function readUtf8(memory, ptr, len) {
  return new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len));
}

function writeString(exports, text) {
  const bytes = utf8Bytes(text);
  const ptr = exports.rg_alloc(bytes.length);
  new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
  return { ptr, len: bytes.length };
}

async function instantiate() {
  const audioHost = { ctx: null, master: 1, next: 1, voices: {} };
  audioHost.ensure = function () {
    if (this.ctx) return this.ctx;
    const AC = globalThis.AudioContext || globalThis.webkitAudioContext;
    if (!AC) return null;
    try {
      this.ctx = new AC();
    } catch (err) {
      this.ctx = null;
    }
    return this.ctx;
  };
  let wasmExports = null;
  const imports = {
    env: {
      rg_now_ms: () => Date.now(),
      rg_http_exec: () => 0,
      rg_http_status: () => 0,
      rg_http_headers_len: () => 0,
      rg_http_copy_headers: () => {},
      rg_http_body_len: () => 0,
      rg_http_copy_body: () => {},
      rg_http_error_len: () => utf8Bytes("HTTP is not available in the playground").length,
      rg_http_copy_error: (ptr) => {
        if (!wasmExports) return;
        const bytes = utf8Bytes("HTTP is not available in the playground");
        new Uint8Array(wasmExports.memory.buffer, ptr, bytes.length).set(bytes);
      },
      rg_audio_webaudio: () => (audioHost.ensure() ? 1 : 0),
      rg_audio_web_play: (ptr, frames, volumeMilli) => {
        const ctx = audioHost.ensure();
        if (!ctx || !wasmExports || frames <= 0) return 0;
        if (ctx.state === "suspended") ctx.resume();
        const samples = new Int16Array(wasmExports.memory.buffer, ptr, frames * 2);
        const buffer = ctx.createBuffer(2, frames, 44100);
        const left = buffer.getChannelData(0);
        const right = buffer.getChannelData(1);
        for (let i = 0; i < frames; i++) {
          left[i] = samples[i * 2] / 32768;
          right[i] = samples[i * 2 + 1] / 32768;
        }
        const src = ctx.createBufferSource();
        const gain = ctx.createGain();
        gain.gain.value = audioHost.master * (volumeMilli / 1000);
        src.buffer = buffer;
        src.connect(gain);
        gain.connect(ctx.destination);
        const id = audioHost.next++;
        audioHost.voices[id] = { src, playing: true };
        src.onended = () => {
          if (audioHost.voices[id]) audioHost.voices[id].playing = false;
        };
        src.start();
        return id;
      },
      rg_audio_web_stop: (voice) => {
        const slot = audioHost.voices[voice];
        if (!slot) return;
        try {
          slot.src.stop();
        } catch (err) {}
        slot.playing = false;
      },
      rg_audio_web_playing: (voice) => {
        const slot = audioHost.voices[voice];
        return slot && slot.playing ? 1 : 0;
      },
      rg_audio_web_set_volume: (volumeMilli) => {
        audioHost.master = Math.max(0, Math.min(1, volumeMilli / 1000));
      },
    },
  };
  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  wasmExports = instance.exports;
  return instance.exports;
}

function mountAndCall(exports, source, fnName) {
  exports.rg_reset();
  const path = writeString(exports, ENTRY);
  const src = writeString(exports, source);
  exports.rg_add_file(path.ptr, path.len, src.ptr, src.len);
  exports.rg_dealloc(path.ptr, path.len);
  exports.rg_dealloc(src.ptr, src.len);
  const entryBuf = writeString(exports, ENTRY);
  const resultPtr = exports[fnName](entryBuf.ptr, entryBuf.len);
  const resultLen = exports.rg_result_len();
  const json = readUtf8(exports.memory, resultPtr, resultLen);
  exports.rg_dealloc(entryBuf.ptr, entryBuf.len);
  return JSON.parse(json);
}

async function runProgram() {
  if (!wasmBytes) {
    setStatus("Runtime is still loading", "bad");
    return;
  }
  const source = editor.value;
  writeHash(source);
  stdoutEl.textContent = "";
  filesEl.innerHTML = "";
  showDiags([]);
  const notes = nativeNotes(source);
  const blocking = notes.filter((n) => !n.warnOnly);
  if (blocking.length) {
    showDiags(blocking.map((n) => ({ severity: "error", message: n.message })));
    stdoutEl.textContent = blocking.map((n) => n.message).join("\n");
    setStatus("This program needs a native host", "bad");
    return;
  }
  setStatus("Running…");
  try {
    const exports = await instantiate();
    if (typeof exports.rg_check === "function") {
      const checked = mountAndCall(exports, source, "rg_check");
      const errors = (checked.diagnostics || []).filter((d) => d.severity === "error");
      if (errors.length) {
        showDiags(checked.diagnostics || []);
        stdoutEl.textContent = errors
          .map((d) => "line " + d.line + ":" + d.col + " — " + d.message)
          .join("\n");
        setStatus("Check failed", "bad");
        return;
      }
      if ((checked.diagnostics || []).length) {
        showDiags(checked.diagnostics);
      }
    }
    const result = mountAndCall(exports, source, "rg_run");
    result.message = rewriteMessage(result.message || "");
    renderResult(result, stdoutEl, filesEl);
    const diags = [];
    if (notes.length) {
      for (const note of notes) {
        diags.push({ severity: "warning", message: note.message });
      }
    }
    if (!result.ok && result.message) {
      const loc = parseLocated(result.message);
      diags.push({
        severity: "error",
        line: loc ? loc.line : 0,
        col: loc ? loc.col : 0,
        message: result.message,
      });
    }
    if (diags.length) showDiags(diags);
    if (result.ok) {
      setStatus("Finished with exit " + result.exit, "ok");
    } else {
      setStatus("Runtime error", "bad");
    }
  } catch (err) {
    stdoutEl.textContent = String(err);
    setStatus("Playground failed", "bad");
  }
}

async function loadExample(id) {
  const item = examples.find((ex) => ex.id === id) || examples[0];
  if (!item) return;
  const res = await fetch("../" + item.file);
  if (!res.ok) {
    throw new Error("cannot load example " + item.file);
  }
  editor.value = await res.text();
  paint();
  writeHash(editor.value);
}

async function boot() {
  paint();
  editor.addEventListener("input", () => {
    paint();
    writeHash(editor.value);
  });
  editor.addEventListener("scroll", () => {
    highlight.scrollTop = editor.scrollTop;
    highlight.scrollLeft = editor.scrollLeft;
  });
  editor.addEventListener("keydown", (event) => {
    if (event.key === "Tab") {
      event.preventDefault();
      const start = editor.selectionStart;
      const end = editor.selectionEnd;
      editor.value = editor.value.slice(0, start) + "    " + editor.value.slice(end);
      editor.selectionStart = editor.selectionEnd = start + 4;
      paint();
    }
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      runProgram();
    }
  });
  runBtn.addEventListener("click", runProgram);
  shareBtn.addEventListener("click", async () => {
    writeHash(editor.value);
    try {
      await navigator.clipboard.writeText(location.href);
      setStatus("Share link copied", "ok");
    } catch (err) {
      setStatus("Copy the URL from the address bar", "");
    }
  });

  const [wasmRes, exampleRes] = await Promise.all([
    fetch("../wasm/rosegold_wasm.wasm"),
    fetch("../examples/index.json"),
  ]);
  wasmBytes = await wasmRes.arrayBuffer();
  examples = await exampleRes.json();
  exampleSelect.innerHTML = "";
  for (const item of examples) {
    const opt = document.createElement("option");
    opt.value = item.id;
    opt.textContent = item.title;
    exampleSelect.appendChild(opt);
  }
  exampleSelect.addEventListener("change", () => loadExample(exampleSelect.value));

  const shared = readHash();
  if (shared != null) {
    editor.value = shared;
    paint();
  } else {
    await loadExample(examples[0] && examples[0].id);
  }
  setStatus("Ready", "ok");
}

boot().catch((err) => {
  setStatus(String(err), "bad");
});
