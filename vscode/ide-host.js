const fs = require("fs");
const os = require("os");
const path = require("path");

function stampOf(bin) {
  try {
    return fs.statSync(bin).mtimeMs;
  } catch (err) {
    return 0;
  }
}

function isStale(launched, bin) {
  if (!launched || !bin) {
    return false;
  }
  if (launched.bin !== bin) {
    return true;
  }
  if (!launched.stamp) {
    return false;
  }
  return stampOf(bin) > launched.stamp;
}

// Run a copy so the compiler can replace target/debug/rg.exe while ide is up.
// Windows locks the image a process was started from.
function findCompiler(roots) {
  const names = process.platform === "win32" ? ["rg.exe"] : ["rg"];
  for (const root of roots) {
    if (!root) {
      continue;
    }
    for (const rel of ["target/debug", "target/release"]) {
      for (const name of names) {
        const candidate = path.join(root, rel, name);
        if (fs.existsSync(candidate)) {
          return candidate;
        }
      }
    }
  }
  return "";
}

function untitledPath(root, fileName) {
  if (!root) {
    return "";
  }
  const base = fileName || "Untitled";
  const name = base.toLowerCase().endsWith(".rg") ? base : base + ".rg";
  return path.join(root, ".rosegold", name);
}

function runtimePath(bin, ownerPid) {
  if (!bin || !path.isAbsolute(bin) || !fs.existsSync(bin)) {
    return bin;
  }
  const dir = path.join(os.tmpdir(), "rosegold-ide");
  fs.mkdirSync(dir, { recursive: true });
  const ext = process.platform === "win32" ? ".exe" : "";
  const dest = path.join(dir, "rg-" + String(ownerPid) + ext);
  fs.copyFileSync(bin, dest);
  return dest;
}

module.exports = { stampOf, isStale, runtimePath, findCompiler, untitledPath };
