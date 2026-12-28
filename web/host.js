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

export async function runRoseGold(wasmBytes, files, entry) {
  const imports = {
    env: {
      rg_now_ms: () => Date.now(),
    },
  };
  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  const exports = instance.exports;
  exports.rg_reset();
  for (const file of files) {
    const path = writeString(exports, file.path);
    const source = writeString(exports, file.source);
    exports.rg_add_file(path.ptr, path.len, source.ptr, source.len);
    exports.rg_dealloc(path.ptr, path.len);
    exports.rg_dealloc(source.ptr, source.len);
  }
  const entryBuf = writeString(exports, entry);
  const resultPtr = exports.rg_run(entryBuf.ptr, entryBuf.len);
  const resultLen = exports.rg_result_len();
  const json = readUtf8(exports.memory, resultPtr, resultLen);
  exports.rg_dealloc(entryBuf.ptr, entryBuf.len);
  return JSON.parse(json);
}

export function renderResult(result, stdoutEl, filesEl) {
  stdoutEl.textContent = result.out || "";
  if (!result.ok && result.message) {
    stdoutEl.textContent += (stdoutEl.textContent ? "\n" : "") + result.message;
  }
  filesEl.innerHTML = "";
  for (const file of result.files || []) {
    const item = document.createElement("article");
    const title = document.createElement("h2");
    title.textContent = file.path;
    item.appendChild(title);
    if (file.path.endsWith(".html") || file.path.endsWith(".htm")) {
      const frame = document.createElement("iframe");
      frame.setAttribute("sandbox", "");
      frame.srcdoc = file.content;
      frame.title = file.path;
      item.appendChild(frame);
    }
    const pre = document.createElement("pre");
    pre.textContent = file.content;
    item.appendChild(pre);
    filesEl.appendChild(item);
  }
}
