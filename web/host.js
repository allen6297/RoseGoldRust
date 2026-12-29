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
  const imports = {
    env: {
      rg_now_ms: () => Date.now(),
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
    },
  };
  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  const exports = instance.exports;
  wasmExports = exports;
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
