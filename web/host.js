import { bindUiMemory, driveUi, resetUi, uiImports } from "./ui.js";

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

const httpState = {
  status: 0,
  headers: new Uint8Array(),
  body: new Uint8Array(),
  error: new Uint8Array(),
};

function copyOut(memory, dest, src) {
  if (!dest || !src || src.length === 0) {
    return;
  }
  new Uint8Array(memory.buffer, dest, src.length).set(src);
}

function runSyncHttp(memory, methodPtr, methodLen, urlPtr, urlLen, headersPtr, headersLen, bodyPtr, bodyLen, timeoutMs) {
  httpState.status = 0;
  httpState.headers = new Uint8Array();
  httpState.body = new Uint8Array();
  httpState.error = new Uint8Array();
  try {
    const method = readUtf8(memory, methodPtr, methodLen);
    const url = readUtf8(memory, urlPtr, urlLen);
    const headerText = headersLen > 0 ? readUtf8(memory, headersPtr, headersLen) : "";
    const xhr = new XMLHttpRequest();
    xhr.open(method, url, false);
    xhr.responseType = "arraybuffer";
    if (timeoutMs > 0) {
      xhr.timeout = timeoutMs;
    }
    for (const line of headerText.split("\n")) {
      if (!line) {
        continue;
      }
      const colon = line.indexOf(":");
      if (colon <= 0) {
        continue;
      }
      xhr.setRequestHeader(line.slice(0, colon).trim(), line.slice(colon + 1).trim());
    }
    const payload = bodyLen > 0 ? new Uint8Array(memory.buffer, bodyPtr, bodyLen) : null;
    xhr.send(payload);
    httpState.status = xhr.status | 0;
    const rawHeaders = xhr.getAllResponseHeaders() || "";
    const packed = [];
    for (const line of rawHeaders.split(/\r?\n/)) {
      if (!line) {
        continue;
      }
      packed.push(line);
    }
    httpState.headers = utf8Bytes(packed.join("\n") + (packed.length ? "\n" : ""));
    httpState.body = xhr.response ? new Uint8Array(xhr.response) : new Uint8Array();
    if (httpState.status === 0) {
      httpState.error = utf8Bytes("http: request failed");
      return 0;
    }
    return 1;
  } catch (err) {
    const message = String(err && err.message ? err.message : err);
    httpState.error = utf8Bytes(message.indexOf("http:") === 0 ? message : "http: " + message);
    return 0;
  }
}

const audioHost = {
  ctx: null,
  master: 1,
  next: 1,
  voices: {},
  ensure() {
    if (this.ctx) {
      return this.ctx;
    }
    const AC = globalThis.AudioContext || globalThis.webkitAudioContext;
    if (!AC) {
      return null;
    }
    try {
      this.ctx = new AC();
    } catch (err) {
      this.ctx = null;
    }
    return this.ctx;
  },
};

export async function runRoseGold(wasmBytes, files, entry) {
  let wasmExports = null;
  let memory = null;
  const imports = {
    env: {
      rg_now_ms: () => Date.now(),
      rg_http_exec: (methodPtr, methodLen, urlPtr, urlLen, headersPtr, headersLen, bodyPtr, bodyLen, timeoutMs) =>
        runSyncHttp(memory, methodPtr, methodLen, urlPtr, urlLen, headersPtr, headersLen, bodyPtr, bodyLen, timeoutMs),
      rg_http_status: () => httpState.status,
      rg_http_headers_len: () => httpState.headers.length,
      rg_http_copy_headers: (ptr) => copyOut(memory, ptr, httpState.headers),
      rg_http_body_len: () => httpState.body.length,
      rg_http_copy_body: (ptr) => copyOut(memory, ptr, httpState.body),
      rg_http_error_len: () => httpState.error.length,
      rg_http_copy_error: (ptr) => copyOut(memory, ptr, httpState.error),
      rg_audio_webaudio: () => (audioHost.ensure() ? 1 : 0),
      rg_audio_web_play: (ptr, frames, volumeMilli) => {
        const ctx = audioHost.ensure();
        if (!ctx || !wasmExports || frames <= 0) {
          return 0;
        }
        if (ctx.state === "suspended") {
          ctx.resume();
        }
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
        audioHost.voices[id] = { src, gain, playing: true };
        src.onended = () => {
          if (audioHost.voices[id]) {
            audioHost.voices[id].playing = false;
          }
        };
        src.start();
        return id;
      },
      rg_audio_web_stop: (voice) => {
        const slot = audioHost.voices[voice];
        if (!slot) {
          return;
        }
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
      ...uiImports(),
    },
  };
  resetUi();
  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  const exports = instance.exports;
  wasmExports = exports;
  memory = exports.memory;
  bindUiMemory(memory);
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
  const result = JSON.parse(json);
  if (result.ui) {
    await driveUi(exports, (chunk) => {
      result.out = (result.out || "") + chunk;
    });
  }
  return result;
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
