import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(root, "dist");
const wasmBytes = fs.readFileSync(path.join(dist, "wasm", "rosegold_wasm.wasm"));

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

const imports = {
  env: {
    rg_now_ms: () => Date.now(),
    rg_http_exec: () => 0,
    rg_http_status: () => 0,
    rg_http_headers_len: () => 0,
    rg_http_copy_headers: () => {},
    rg_http_body_len: () => 0,
    rg_http_copy_body: () => {},
    rg_http_error_len: () => 0,
    rg_http_copy_error: () => {},
    rg_audio_webaudio: () => 0,
    rg_audio_web_play: () => 0,
    rg_audio_web_stop: () => {},
    rg_audio_web_playing: () => 0,
    rg_audio_web_set_volume: () => {},
    rg_ui_web_available: () => 1,
    rg_ui_web_open: () => 1,
    rg_ui_web_destroy: () => {},
    rg_ui_web_show: () => {},
    rg_ui_web_set_title: () => {},
    rg_ui_web_set_size: () => {},
    rg_ui_web_present: () => {},
    rg_ui_web_set_cursor: () => {},
    rg_ui_web_next_event: () => 0,
    rg_ui_web_event_id: () => 0,
    rg_ui_web_event_a: () => 0,
    rg_ui_web_event_b: () => 0,
    rg_ui_web_event_text_len: () => 0,
    rg_ui_web_event_copy_text: () => {},
    rg_ui_web_dom_begin: () => {},
    rg_ui_web_dom_widget: () => {},
    rg_ui_web_dom_end: () => {},
    rg_ui_web_appearance_dark: () => 0,
    rg_ui_web_notify_supported: () => 0,
    rg_ui_web_notify: () => 0,
    rg_ui_web_clipboard_set: () => 1,
    rg_ui_web_clipboard_len: () => 0,
    rg_ui_web_clipboard_copy: () => {},
    rg_ui_web_storage_supported: () => 0,
    rg_ui_web_storage_get: () => {},
    rg_ui_web_storage_set: () => 0,
    rg_ui_web_storage_remove: () => 0,
    rg_ui_web_text_len: () => 0,
    rg_ui_web_text_copy: () => {},
    rg_ui_web_route_supported: () => 0,
    rg_ui_web_path: () => {},
    rg_ui_web_go: () => 0,
    rg_ui_web_take_route: () => 0,
    rg_ui_web_dom_supported: () => 0,
    rg_ui_web_dom_create: () => 0,
    rg_ui_web_dom_text: () => 0,
    rg_ui_web_dom_attr: () => 0,
    rg_ui_web_dom_remove: () => 0,
  },
};

const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
const exports = instance.exports;
if (typeof exports.rg_check !== "function" || typeof exports.rg_run !== "function") {
  throw new Error("wasm runtime is missing rg_check or rg_run");
}

function run(source, fnName) {
  exports.rg_reset();
  const entry = "/app/main.rg";
  const p = writeString(exports, entry);
  const s = writeString(exports, source);
  exports.rg_add_file(p.ptr, p.len, s.ptr, s.len);
  exports.rg_dealloc(p.ptr, p.len);
  exports.rg_dealloc(s.ptr, s.len);
  const e = writeString(exports, entry);
  const ptr = exports[fnName](e.ptr, e.len);
  const json = readUtf8(exports.memory, ptr, exports.rg_result_len());
  exports.rg_dealloc(e.ptr, e.len);
  return JSON.parse(json);
}

const examples = JSON.parse(fs.readFileSync(path.join(dist, "examples", "index.json"), "utf8"));
const expectOk = new Set([
  "hello",
  "control",
  "collections",
  "match",
  "structs",
  "classes",
  "generics",
  "errors",
  "closures",
  "macros",
  "async",
  "stdlib",
  "html",
  "ui",
  "native-ui",
  "view-settings",
  "view-todos",
  "view-sugar",
]);

let failed = 0;
for (const item of examples) {
  const source = fs.readFileSync(path.join(dist, item.file), "utf8");
  if (item.id === "diagnostic") {
    const checked = run(source, "rg_check");
    if (checked.ok || !(checked.diagnostics || []).some((d) => d.line >= 1)) {
      console.error("diagnostic example should report a line-numbered error", checked);
      failed += 1;
    } else {
      console.log("ok diagnostic", checked.diagnostics[0]);
    }
    continue;
  }
  if (item.id.startsWith("native-") && item.id !== "native-ui") {
    console.log("skip native", item.id);
    continue;
  }
  if (!expectOk.has(item.id)) {
    console.error("unexpected example", item.id);
    failed += 1;
    continue;
  }
  const result = run(source, "rg_run");
  if (!result.ok) {
    console.error("FAIL", item.id, result.message);
    failed += 1;
  } else {
    console.log("ok", item.id, JSON.stringify(result.out));
  }
}

const hello = run('fn main(): Int {\n    print("hello from RoseGold");\n    return 0;\n}\n', "rg_run");
if (!hello.ok || !String(hello.out).includes("hello from RoseGold")) {
  console.error("hello smoke failed", hello);
  failed += 1;
}

if (failed) {
  process.exit(1);
}
console.log("playground smoke passed");
