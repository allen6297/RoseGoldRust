const uiHost = {
  memory: null,
  root: null,
  windows: {},
  events: [],
  current: null,
  pending: {},
  clipboard: "",
  clipboardBytes: null,
  textBytes: null,
  routes: [],
};

function uiRoot() {
  if (uiHost.root && uiHost.root.isConnected) {
    return uiHost.root;
  }
  let root = document.getElementById("rg-ui-root");
  if (!root) {
    root = document.createElement("div");
    root.id = "rg-ui-root";
    document.body.appendChild(root);
  }
  uiHost.root = root;
  return root;
}

function uiTextBytes(text) {
  uiHost.textBytes = new TextEncoder().encode(text || "");
  return uiHost.textBytes.length;
}

function safeDomId(id) {
  return typeof id === "string" && /^[A-Za-z][A-Za-z0-9_-]{0,63}$/.test(id);
}

function safeDomTag(tag) {
  return ["div", "span", "p", "button", "ul", "li", "section", "header", "footer", "nav", "h1", "h2", "h3", "label"].includes(tag);
}

function safeDomAttr(name, value) {
  if (typeof name !== "string" || typeof value !== "string") {
    return false;
  }
  const lower = name.toLowerCase();
  if (lower.startsWith("on") || lower === "style" || lower === "srcdoc") {
    return false;
  }
  if (!(lower === "class" || lower === "title" || lower === "role" || lower === "hidden" || lower.startsWith("aria-") || lower.startsWith("data-"))) {
    return false;
  }
  if (/javascript:/i.test(value) || /data:/i.test(value)) {
    return false;
  }
  return true;
}

function escapeRoot() {
  let root = document.getElementById("rg-ui-escape");
  if (!root) {
    root = document.createElement("div");
    root.id = "rg-ui-escape";
    document.body.appendChild(root);
  }
  return root;
}

function currentPath() {
  if (typeof location === "undefined") {
    return "";
  }
  return (location.pathname || "") + (location.search || "") + (location.hash || "");
}

function readUiUtf8(ptr, len) {
  if (!uiHost.memory || !ptr || len <= 0) {
    return "";
  }
  return new TextDecoder().decode(new Uint8Array(uiHost.memory.buffer, ptr, len));
}

function queueEvent(kind, id, a, b, text) {
  uiHost.events.push({ kind, id, a: a | 0, b: b | 0, text: text || "" });
}

function localPoint(win, event) {
  const rect = win.canvas.getBoundingClientRect();
  const scaleX = win.canvas.width / Math.max(1, rect.width);
  const scaleY = win.canvas.height / Math.max(1, rect.height);
  return {
    x: Math.round((event.clientX - rect.left) * scaleX),
    y: Math.round((event.clientY - rect.top) * scaleY),
  };
}

function colorCss(value) {
  const n = value >>> 0;
  const r = (n >> 16) & 255;
  const g = (n >> 8) & 255;
  const b = n & 255;
  return "rgb(" + r + "," + g + "," + b + ")";
}

function bindCanvas(win) {
  const canvas = win.canvas;
  canvas.tabIndex = 0;
  canvas.addEventListener("pointerdown", (event) => {
    canvas.focus();
    const pt = localPoint(win, event);
    queueEvent(1, win.id, pt.x, pt.y, "");
    if (event.button === 0) {
      queueEvent(2, win.id, pt.x, pt.y, "");
    }
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", (event) => {
    const pt = localPoint(win, event);
    queueEvent(1, win.id, pt.x, pt.y, "");
  });
  canvas.addEventListener("pointerup", (event) => {
    const pt = localPoint(win, event);
    if (event.button === 2) {
      queueEvent(4, win.id, pt.x, pt.y, "");
    } else {
      queueEvent(3, win.id, pt.x, pt.y, "");
    }
  });
  canvas.addEventListener("wheel", (event) => {
    event.preventDefault();
    const pt = localPoint(win, event);
    const delta = event.deltaY > 0 ? -120 : 120;
    queueEvent(6, win.id, pt.x, delta, "");
  }, { passive: false });
  canvas.addEventListener("keydown", (event) => {
    const text = event.key.length === 1 ? event.key : "";
    let code = event.keyCode || 0;
    if (event.key === "Backspace") code = 8;
    if (event.key === "Tab") code = 9;
    if (event.key === "Enter") code = 13;
    if (event.key === "Escape") code = 27;
    queueEvent(5, win.id, code, 0, text);
    if (event.key === "Tab" || event.key === "Backspace") {
      event.preventDefault();
    }
  });
  canvas.addEventListener("contextmenu", (event) => event.preventDefault());
}

function widgetPoint(win, el, event) {
  const rect = win.canvas.getBoundingClientRect();
  const box = el.getBoundingClientRect();
  const scaleX = win.canvas.width / Math.max(1, rect.width);
  const scaleY = win.canvas.height / Math.max(1, rect.height);
  const hasPoint = event && Number.isFinite(event.clientX) && Number.isFinite(event.clientY) && (event.clientX !== 0 || event.clientY !== 0);
  const x = hasPoint ? event.clientX : box.left + box.width / 2;
  const y = hasPoint ? event.clientY : box.top + box.height / 2;
  return {
    x: Math.round((x - rect.left) * scaleX),
    y: Math.round((y - rect.top) * scaleY),
  };
}

function clickWidget(win, el, event) {
  const pt = widgetPoint(win, el, event);
  queueEvent(1, win.id, pt.x, pt.y, "");
  queueEvent(2, win.id, pt.x, pt.y, "");
  queueEvent(3, win.id, pt.x, pt.y, "");
}

export function bindUiMemory(memory) {
  uiHost.memory = memory;
}

export function resetUi() {
  uiHost.events = [];
  uiHost.current = null;
  uiHost.pending = {};
  for (const id of Object.keys(uiHost.windows)) {
    const win = uiHost.windows[id];
    if (win && win.panel && win.panel.parentNode) {
      win.panel.parentNode.removeChild(win.panel);
    }
  }
  uiHost.windows = {};
  if (uiHost.root) {
    uiHost.root.innerHTML = "";
  }
}

export function uiImports() {
  bindRouteEvents();
  return {
    rg_ui_web_available: () => (typeof document !== "undefined" ? 1 : 0),
    rg_ui_web_open: (id, titlePtr, titleLen, w, h) => {
      if (typeof document === "undefined") {
        return 0;
      }
      const title = readUiUtf8(titlePtr, titleLen) || "RoseGold";
      const root = uiRoot();
      const panel = document.createElement("section");
      panel.className = "rg-ui-window";
      panel.dataset.id = String(id);
      const bar = document.createElement("header");
      bar.className = "rg-ui-title";
      const caption = document.createElement("span");
      caption.textContent = title;
      const close = document.createElement("button");
      close.type = "button";
      close.className = "rg-ui-close";
      close.setAttribute("aria-label", "Close");
      close.textContent = "×";
      bar.appendChild(caption);
      bar.appendChild(close);
      const body = document.createElement("div");
      body.className = "rg-ui-body";
      body.style.width = w + "px";
      body.style.height = h + "px";
      const canvas = document.createElement("canvas");
      canvas.className = "rg-ui-canvas";
      canvas.width = w;
      canvas.height = h;
      const layer = document.createElement("div");
      layer.className = "rg-ui-widgets";
      body.appendChild(canvas);
      body.appendChild(layer);
      panel.appendChild(bar);
      panel.appendChild(body);
      root.appendChild(panel);
      const win = { id, panel, bar, caption, body, canvas, layer, w, h };
      uiHost.windows[id] = win;
      close.addEventListener("click", () => queueEvent(8, id, 0, 0, ""));
      bindCanvas(win);
      return 1;
    },
    rg_ui_web_destroy: (id) => {
      const win = uiHost.windows[id];
      if (win && win.panel && win.panel.parentNode) {
        win.panel.parentNode.removeChild(win.panel);
      }
      delete uiHost.windows[id];
    },
    rg_ui_web_show: (id, visible) => {
      const win = uiHost.windows[id];
      if (win) {
        win.panel.style.display = visible ? "" : "none";
      }
    },
    rg_ui_web_set_title: (id, titlePtr, titleLen) => {
      const win = uiHost.windows[id];
      if (win) {
        win.caption.textContent = readUiUtf8(titlePtr, titleLen) || "RoseGold";
      }
    },
    rg_ui_web_set_size: (id, w, h) => {
      const win = uiHost.windows[id];
      if (!win) {
        return;
      }
      win.w = w;
      win.h = h;
      win.body.style.width = w + "px";
      win.body.style.height = h + "px";
      win.canvas.width = w;
      win.canvas.height = h;
    },
    rg_ui_web_present: (id, fbPtr, w, h) => {
      const win = uiHost.windows[id];
      if (!win || !uiHost.memory || w <= 0 || h <= 0) {
        return;
      }
      if (win.canvas.width !== w || win.canvas.height !== h) {
        win.canvas.width = w;
        win.canvas.height = h;
      }
      const words = new Uint32Array(uiHost.memory.buffer, fbPtr, w * h);
      const image = win.canvas.getContext("2d").createImageData(w, h);
      for (let i = 0; i < w * h; i++) {
        const p = words[i] >>> 0;
        image.data[i * 4] = (p >> 16) & 255;
        image.data[i * 4 + 1] = (p >> 8) & 255;
        image.data[i * 4 + 2] = p & 255;
        image.data[i * 4 + 3] = 255;
      }
      win.canvas.getContext("2d").putImageData(image, 0, 0);
      for (const canvas of win.layer.querySelectorAll("canvas.rg-ui-draw")) {
        const x = Number(canvas.dataset.x || 0);
        const y = Number(canvas.dataset.y || 0);
        const cw = canvas.width;
        const ch = canvas.height;
        const ctx = canvas.getContext("2d");
        ctx.drawImage(win.canvas, x, y, cw, ch, 0, 0, cw, ch);
      }
    },
    rg_ui_web_set_cursor: (id, kind) => {
      const win = uiHost.windows[id];
      if (!win) {
        return;
      }
      win.body.style.cursor = kind === 1 ? "pointer" : kind === 2 ? "text" : "default";
    },
    rg_ui_web_next_event: () => {
      uiHost.current = uiHost.events.shift() || null;
      return uiHost.current ? uiHost.current.kind : 0;
    },
    rg_ui_web_event_id: () => (uiHost.current ? uiHost.current.id : 0),
    rg_ui_web_event_a: () => (uiHost.current ? uiHost.current.a : 0),
    rg_ui_web_event_b: () => (uiHost.current ? uiHost.current.b : 0),
    rg_ui_web_event_text_len: () => {
      if (!uiHost.current) {
        return 0;
      }
      uiHost.pending.text = new TextEncoder().encode(uiHost.current.text || "");
      return uiHost.pending.text.length;
    },
    rg_ui_web_event_copy_text: (ptr) => {
      if (!uiHost.memory || !uiHost.pending.text || uiHost.pending.text.length === 0) {
        return;
      }
      new Uint8Array(uiHost.memory.buffer, ptr, uiHost.pending.text.length).set(uiHost.pending.text);
    },
    rg_ui_web_dom_begin: (id) => {
      const win = uiHost.windows[id];
      if (win) {
        win.layer.innerHTML = "";
      }
    },
    rg_ui_web_dom_widget: (id, kindPtr, kindLen, x, y, w, h, textPtr, textLen, value) => {
      const win = uiHost.windows[id];
      if (!win) {
        return;
      }
      const kind = readUiUtf8(kindPtr, kindLen);
      const text = readUiUtf8(textPtr, textLen);
      let el;
      if (kind === "button") {
        el = document.createElement("button");
        el.type = "button";
        el.className = "rg-ui-button";
        el.textContent = text;
        el.style.background = colorCss(value);
        el.addEventListener("click", (event) => clickWidget(win, el, event));
      } else if (kind === "checkbox") {
        el = document.createElement("label");
        el.className = "rg-ui-check";
        const box = document.createElement("input");
        box.type = "checkbox";
        box.checked = value !== 0;
        el.appendChild(box);
        el.appendChild(document.createTextNode(text ? " " + text : ""));
        el.addEventListener("click", (event) => {
          event.preventDefault();
          clickWidget(win, el, event);
        });
      } else if (kind === "slider") {
        el = document.createElement("input");
        el.type = "range";
        el.className = "rg-ui-slider";
        el.min = "0";
        el.max = "100";
        el.value = String(value);
        el.addEventListener("input", (event) => {
          const rect = el.getBoundingClientRect();
          const canvas = win.canvas.getBoundingClientRect();
          const scaleX = win.canvas.width / Math.max(1, canvas.width);
          const scaleY = win.canvas.height / Math.max(1, canvas.height);
          const t = Number(el.value) / 100;
          const px = Math.round((rect.left - canvas.left + 6 + t * Math.max(1, rect.width - 12)) * scaleX);
          const py = Math.round((rect.top - canvas.top + rect.height / 2) * scaleY);
          queueEvent(1, win.id, px, py, "");
          queueEvent(2, win.id, px, py, "");
          queueEvent(3, win.id, px, py, "");
        });
      } else if (kind === "canvas") {
        el = document.createElement("canvas");
        el.className = "rg-ui-draw";
        el.width = Math.max(1, w);
        el.height = Math.max(1, h);
        el.dataset.x = String(x);
        el.dataset.y = String(y);
      } else {
        el = document.createElement("div");
        el.className = "rg-ui-label";
        el.textContent = text;
        el.style.color = colorCss(value);
      }
      el.style.left = x + "px";
      el.style.top = y + "px";
      el.style.width = w + "px";
      el.style.height = h + "px";
      win.layer.appendChild(el);
    },
    rg_ui_web_dom_end: () => {},
    rg_ui_web_appearance_dark: () => {
      if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
        return 0;
      }
      return window.matchMedia("(prefers-color-scheme: dark)").matches ? 1 : 0;
    },
    rg_ui_web_notify_supported: () => (typeof Notification === "undefined" ? 0 : 1),
    rg_ui_web_notify: (titlePtr, titleLen, bodyPtr, bodyLen) => {
      if (typeof Notification === "undefined") {
        return 0;
      }
      const title = readUiUtf8(titlePtr, titleLen);
      const body = readUiUtf8(bodyPtr, bodyLen);
      try {
        new Notification(title, { body });
        return 1;
      } catch (err) {
        return 0;
      }
    },
    rg_ui_web_clipboard_set: (ptr, len) => {
      const text = readUiUtf8(ptr, len);
      uiHost.clipboard = text;
      if (typeof navigator !== "undefined" && navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).catch(() => {});
      }
      return 1;
    },
    rg_ui_web_clipboard_len: () => {
      uiHost.clipboardBytes = new TextEncoder().encode(uiHost.clipboard || "");
      return uiHost.clipboardBytes.length;
    },
    rg_ui_web_clipboard_copy: (ptr) => {
      if (!uiHost.memory || !uiHost.clipboardBytes) {
        return;
      }
      new Uint8Array(uiHost.memory.buffer, ptr, uiHost.clipboardBytes.length).set(uiHost.clipboardBytes);
    },
    rg_ui_web_storage_supported: () => {
      try {
        return typeof localStorage !== "undefined" ? 1 : 0;
      } catch (err) {
        return 0;
      }
    },
    rg_ui_web_storage_get: (ptr, len) => {
      let value = "";
      try {
        value = localStorage.getItem(readUiUtf8(ptr, len)) || "";
      } catch (err) {
        value = "";
      }
      uiTextBytes(value);
    },
    rg_ui_web_storage_set: (keyPtr, keyLen, valPtr, valLen) => {
      try {
        localStorage.setItem(readUiUtf8(keyPtr, keyLen), readUiUtf8(valPtr, valLen));
        return 1;
      } catch (err) {
        return 0;
      }
    },
    rg_ui_web_storage_remove: (ptr, len) => {
      try {
        localStorage.removeItem(readUiUtf8(ptr, len));
        return 1;
      } catch (err) {
        return 0;
      }
    },
    rg_ui_web_text_len: () => (uiHost.textBytes ? uiHost.textBytes.length : 0),
    rg_ui_web_text_copy: (ptr) => {
      if (!uiHost.memory || !uiHost.textBytes) {
        return;
      }
      new Uint8Array(uiHost.memory.buffer, ptr, uiHost.textBytes.length).set(uiHost.textBytes);
    },
    rg_ui_web_route_supported: () => (typeof history !== "undefined" && typeof location !== "undefined" ? 1 : 0),
    rg_ui_web_path: () => {
      uiTextBytes(currentPath());
    },
    rg_ui_web_go: (ptr, len, replace) => {
      if (typeof history === "undefined") {
        return 0;
      }
      const path = readUiUtf8(ptr, len);
      try {
        if (replace) {
          history.replaceState(null, "", path);
        } else {
          history.pushState(null, "", path);
        }
        return 1;
      } catch (err) {
        return 0;
      }
    },
    rg_ui_web_take_route: () => {
      if (!uiHost.routes.length) {
        return 0;
      }
      uiTextBytes(uiHost.routes.shift());
      return 1;
    },
    rg_ui_web_dom_supported: () => (typeof document !== "undefined" ? 1 : 0),
    rg_ui_web_dom_create: (tagPtr, tagLen, idPtr, idLen) => {
      const tag = readUiUtf8(tagPtr, tagLen);
      const id = readUiUtf8(idPtr, idLen);
      if (!safeDomTag(tag) || !safeDomId(id) || typeof document === "undefined") {
        return 0;
      }
      let el = document.getElementById(id);
      if (!el) {
        el = document.createElement(tag);
        el.id = id;
        escapeRoot().appendChild(el);
      }
      return 1;
    },
    rg_ui_web_dom_text: (idPtr, idLen, textPtr, textLen) => {
      const id = readUiUtf8(idPtr, idLen);
      const el = safeDomId(id) ? document.getElementById(id) : null;
      if (!el || !el.closest("#rg-ui-escape")) {
        return 0;
      }
      el.textContent = readUiUtf8(textPtr, textLen);
      return 1;
    },
    rg_ui_web_dom_attr: (idPtr, idLen, namePtr, nameLen, valPtr, valLen) => {
      const id = readUiUtf8(idPtr, idLen);
      const name = readUiUtf8(namePtr, nameLen);
      const value = readUiUtf8(valPtr, valLen);
      const el = safeDomId(id) ? document.getElementById(id) : null;
      if (!el || !el.closest("#rg-ui-escape") || !safeDomAttr(name, value)) {
        return 0;
      }
      el.setAttribute(name, value);
      return 1;
    },
    rg_ui_web_dom_remove: (ptr, len) => {
      const id = readUiUtf8(ptr, len);
      const el = safeDomId(id) ? document.getElementById(id) : null;
      if (!el || !el.closest("#rg-ui-escape")) {
        return 0;
      }
      el.remove();
      return 1;
    },
  };
}

function bindRouteEvents() {
  if (typeof window === "undefined" || uiHost.routeBound) {
    return;
  }
  uiHost.routeBound = true;
  window.addEventListener("popstate", () => {
    uiHost.routes.push(currentPath());
  });
  window.addEventListener("hashchange", () => {
    uiHost.routes.push(currentPath());
  });
}

export function uiStubImports() {
  return {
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
  };
}

export async function driveUi(exports, onOut) {
  if (!exports || typeof exports.rg_ui_tick !== "function") {
    return;
  }
  while (typeof exports.rg_ui_alive === "function" && exports.rg_ui_alive()) {
    await new Promise((resolve) => setTimeout(resolve, 16));
    const ptr = exports.rg_ui_tick();
    const json = new TextDecoder().decode(new Uint8Array(exports.memory.buffer, ptr, exports.rg_result_len()));
    const tick = JSON.parse(json);
    if (tick.out && onOut) {
      onOut(tick.out);
    }
    if (!tick.ui) {
      break;
    }
  }
}
