(function (global) {
  const KEYWORDS = new Set([
    "fn", "import", "from", "as", "is", "pub", "abstract", "final", "static",
    "private", "protected", "mod", "class", "trait", "extends", "for", "in",
    "super", "enum", "match", "switch", "var", "const", "export", "struct",
    "data", "impl", "signal", "return", "pass", "break", "continue", "if",
    "elif", "else", "while", "try", "do", "throws", "throw", "catch", "async",
    "await", "macro", "extern", "class_name", "singleton", "new",
  ]);
  const LITERALS = new Set(["true", "false", "null"]);
  const TYPES = new Set([
    "Int", "Float", "String", "Str", "Bool", "Void", "Ptr", "Array", "Map",
    "Range", "Future",
  ]);

  function escapeHtml(text) {
    return text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function highlightRoseGold(source) {
    let out = "";
    let i = 0;
    const n = source.length;
    while (i < n) {
      const ch = source[i];
      const nxt = source[i + 1] || "";
      if (ch === "/" && nxt === "#") {
        let j = source.indexOf("#/", i + 2);
        j = j < 0 ? n : j + 2;
        out += '<span class="tok-comment">' + escapeHtml(source.slice(i, j)) + "</span>";
        i = j;
        continue;
      }
      if ((ch === "/" && nxt === "/") || ch === "#") {
        let j = source.indexOf("\n", i);
        j = j < 0 ? n : j;
        out += '<span class="tok-comment">' + escapeHtml(source.slice(i, j)) + "</span>";
        i = j;
        continue;
      }
      if ((ch === "f" && nxt === '"') || ch === '"') {
        let j = ch === "f" ? i + 2 : i + 1;
        while (j < n) {
          if (source[j] === "\\" && j + 1 < n) {
            j += 2;
            continue;
          }
          if (source[j] === '"') {
            j += 1;
            break;
          }
          j += 1;
        }
        out += '<span class="tok-string">' + escapeHtml(source.slice(i, j)) + "</span>";
        i = j;
        continue;
      }
      if (/[0-9]/.test(ch)) {
        let j = i + 1;
        let seenDot = false;
        while (j < n && (/[0-9]/.test(source[j]) || (source[j] === "." && !seenDot))) {
          if (source[j] === ".") seenDot = true;
          j += 1;
        }
        out += '<span class="tok-number">' + escapeHtml(source.slice(i, j)) + "</span>";
        i = j;
        continue;
      }
      if (/[A-Za-z_]/.test(ch)) {
        let j = i + 1;
        while (j < n && /[A-Za-z0-9_]/.test(source[j])) j += 1;
        const word = source.slice(i, j);
        if (KEYWORDS.has(word)) {
          out += '<span class="tok-keyword">' + escapeHtml(word) + "</span>";
        } else if (LITERALS.has(word)) {
          out += '<span class="tok-literal">' + escapeHtml(word) + "</span>";
        } else if (TYPES.has(word)) {
          out += '<span class="tok-type">' + escapeHtml(word) + "</span>";
        } else if (source[j] === "(") {
          out += '<span class="tok-fn">' + escapeHtml(word) + "</span>";
        } else {
          out += escapeHtml(word);
        }
        i = j;
        continue;
      }
      if (ch === "@" && /[A-Za-z_]/.test(nxt)) {
        let j = i + 2;
        while (j < n && /[A-Za-z0-9_]/.test(source[j])) j += 1;
        out += '<span class="tok-attr">' + escapeHtml(source.slice(i, j)) + "</span>";
        i = j;
        continue;
      }
      out += escapeHtml(ch);
      i += 1;
    }
    return out;
  }

  global.highlightRoseGold = highlightRoseGold;
})(window);
