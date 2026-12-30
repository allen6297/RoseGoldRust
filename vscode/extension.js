const vscode = require("vscode");
const cp = require("child_process");
const fs = require("fs");
const path = require("path");
const ideHost = require("./ide-host");

/** @type {vscode.ExtensionContext | undefined} */
let context;
/** @type {vscode.DiagnosticCollection | undefined} */
let diagnostics;
/** @type {vscode.OutputChannel | undefined} */
let output;
/** @type {vscode.StatusBarItem | undefined} */
let status;
/** @type {cp.ChildProcessWithoutNullStreams | null} */
let proc = null;
/** @type {Promise<void> | null} */
let starting = null;
let buffer = "";
let seq = 1;
let lastError = null;
let failedAt = 0;
/** @type {{ bin: string, stamp: number } | null} */
let launched = null;
/** @type {Map<string, string[]>} */
const published = new Map();
/** @type {Map<number, {resolve: Function, reject: Function}>} */
const pending = new Map();
const timers = new Map();

function activate(ctx) {
  context = ctx;
  diagnostics = vscode.languages.createDiagnosticCollection("rosegold");
  output = vscode.window.createOutputChannel("RoseGold");
  status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
  status.name = "RoseGold";
  status.text = "RoseGold";
  status.show();

  const selector = [
    { language: "rosegold", scheme: "file" },
    { language: "rosegold", scheme: "untitled" },
  ];
  ctx.subscriptions.push(
    diagnostics,
    output,
    status,
    vscode.languages.registerHoverProvider(selector, { provideHover }),
    vscode.languages.registerCompletionItemProvider(selector, { provideCompletionItems }, ".", "@"),
    vscode.languages.registerDefinitionProvider(selector, { provideDefinition }),
    vscode.languages.registerReferenceProvider(selector, { provideReferences }),
    vscode.languages.registerRenameProvider(selector, { provideRenameEdits }),
    vscode.languages.registerSignatureHelpProvider(selector, { provideSignatureHelp }, "(", ",", "[", "{"),
    vscode.languages.registerDocumentFormattingEditProvider(selector, { provideDocumentFormattingEdits }),
    vscode.languages.registerCodeActionProvider(selector, { provideCodeActions }, { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] }),
    vscode.workspace.onDidOpenTextDocument(refresh),
    vscode.workspace.onDidChangeTextDocument((e) => schedule(e.document)),
    vscode.workspace.onDidSaveTextDocument(refresh),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      diagnostics.delete(doc.uri);
      clearPublished(doc.uri.toString());
    }),
    vscode.languages.registerCodeLensProvider(selector, { provideCodeLenses }),
    vscode.languages.registerInlayHintsProvider(selector, { provideInlayHints }),
    vscode.commands.registerCommand("rosegold.restart", restart),
    vscode.commands.registerCommand("rosegold.runFile", (file) => runCli("run", file)),
    vscode.commands.registerCommand("rosegold.runFunction", runFunction),
    vscode.commands.registerCommand("rosegold.runProject", runProject),
    vscode.commands.registerCommand("rosegold.testFile", runTest),
    vscode.commands.registerCommand("rosegold.checkFile", (file) => runCli("check", file)),
    vscode.commands.registerCommand("rosegold.webFile", runWeb)
  );

  for (const doc of vscode.workspace.textDocuments) {
    refresh(doc);
  }
}

function deactivate() {
  stop();
}

function cfg() {
  return vscode.workspace.getConfiguration("rosegold");
}

function rgBin() {
  const custom = String(cfg().get("rg") || "").trim();
  if (custom) {
    return custom;
  }
  const roots = [];
  for (const folder of vscode.workspace.workspaceFolders || []) {
    roots.push(folder.uri.fsPath);
  }
  if (context) {
    roots.push(path.resolve(context.extensionPath, ".."));
  }
  return ideHost.findCompiler(roots) || "rg";
}

function workspaceRoot() {
  const folders = vscode.workspace.workspaceFolders || [];
  if (folders.length) {
    return folders[0].uri.fsPath;
  }
  return "";
}

function log(line) {
  try {
    output.appendLine(line);
  } catch (err) {
    // The output channel is already closed when the extension host shuts down.
  }
}

function setStatus(text, tip) {
  status.text = text;
  status.tooltip = tip || text;
}

async function ensureServer() {
  if (proc && proc.exitCode == null && !proc.killed && ideHost.isStale(launched, rgBin())) {
    setStatus("RoseGold (restarting)", "rg.exe changed on disk");
    lastError = null;
    failedAt = 0;
    await stopWait();
  }
  if (proc && proc.exitCode == null && !proc.killed) {
    return;
  }
  if (starting) {
    return starting;
  }
  starting = launch().finally(() => {
    starting = null;
  });
  return starting;
}

function launch() {
  const bin = rgBin();
  const args = ["ide"];
  let run = bin;
  let stamp = 0;
  try {
    if (path.isAbsolute(bin) && fs.existsSync(bin)) {
      stamp = ideHost.stampOf(bin);
      run = ideHost.runtimePath(bin, process.pid);
    }
  } catch (err) {
    setStatus("RoseGold (failed)", String(err.message || err));
    return Promise.reject(err);
  }
  log([run, ...args].join(" ") + (run === bin ? "" : "  <= " + bin));
  return new Promise((resolve, reject) => {
    let child;
    try {
      child = cp.spawn(run, args, { cwd: workspaceRoot() || context.extensionPath, windowsHide: true });
    } catch (err) {
      setStatus("RoseGold (failed)", String(err));
      reject(err);
      return;
    }
    proc = child;
    launched = { bin, stamp };
    buffer = "";
    let settled = false;
    const fail = (err) => {
      lastError = err;
      failedAt = Date.now();
      if (child.exitCode == null) {
        child.kill();
      }
      if (settled) {
        return;
      }
      settled = true;
      setStatus("RoseGold (failed)", String(err.message || err));
      reject(err);
    };
    child.on("error", fail);
    child.on("exit", (code) => {
      const err = new Error("RoseGold language service exited (" + code + ")");
      log(err.message);
      for (const [, waiter] of pending) {
        waiter.reject(err);
      }
      pending.clear();
      if (proc === child) {
        proc = null;
        lastError = err;
        failedAt = Date.now();
        setStatus("RoseGold (stopped)", err.message);
      }
      if (!settled) {
        fail(err);
      }
    });
    child.stderr.on("data", (chunk) => log(String(chunk).trimEnd()));
    child.stdout.on("data", (chunk) => {
      buffer += chunk.toString("utf8");
      let nl;
      while ((nl = buffer.indexOf("\n")) >= 0) {
        const line = buffer.slice(0, nl).replace(/\r$/, "");
        buffer = buffer.slice(nl + 1);
        if (!line.trim()) {
          continue;
        }
        let msg;
        try {
          msg = JSON.parse(line);
        } catch (err) {
          log("bad response: " + line);
          continue;
        }
        const waiter = pending.get(msg.id);
        if (waiter) {
          pending.delete(msg.id);
          waiter.resolve(msg);
        }
      }
    });
    const ping = requestRaw({ method: "ping" });
    const timer = setTimeout(() => fail(new Error("RoseGold language service did not start")), 15000);
    ping.then(
      () => {
        clearTimeout(timer);
        if (!settled) {
          settled = true;
          lastError = null;
          setStatus("RoseGold", "Language service is running");
          resolve();
        }
      },
      (err) => {
        clearTimeout(timer);
        fail(err);
      }
    );
  });
}

function stop() {
  const child = proc;
  proc = null;
  launched = null;
  if (child && child.exitCode == null) {
    child.kill();
  }
  for (const [, waiter] of pending) {
    waiter.reject(new Error("RoseGold language service stopped"));
  }
  pending.clear();
  return child;
}

function stopWait() {
  const child = stop();
  if (!child || child.exitCode != null) {
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, 3000);
    child.once("exit", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

async function restart() {
  lastError = null;
  failedAt = 0;
  setStatus("RoseGold (restarting)", "Restarting the language service");
  await stopWait();
  try {
    await ensureServer();
    for (const doc of vscode.workspace.textDocuments) {
      refresh(doc);
    }
    vscode.window.showInformationMessage("RoseGold language service restarted");
  } catch (err) {
    vscode.window.showErrorMessage(String(err.message || err));
  }
}

function requestRaw(body) {
  if (!proc || proc.exitCode != null) {
    return Promise.reject(new Error("RoseGold language service is not running"));
  }
  const id = seq++;
  body.id = id;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error("RoseGold language service timed out"));
    }, 20000);
    pending.set(id, {
      resolve: (msg) => {
        clearTimeout(timer);
        resolve(msg);
      },
      reject: (err) => {
        clearTimeout(timer);
        reject(err);
      },
    });
    proc.stdin.write(JSON.stringify(body) + "\n", (err) => {
      if (err) {
        clearTimeout(timer);
        pending.delete(id);
        reject(err);
      }
    });
  });
}

async function request(body) {
  await ensureServer();
  const msg = await requestRaw(body);
  if (!msg.ok) {
    throw new Error(msg.error || "RoseGold request failed");
  }
  return msg;
}

function isRose(doc) {
  return doc && doc.languageId === "rosegold";
}

function filePath(doc) {
  if (doc.uri.scheme === "file") {
    return doc.uri.fsPath;
  }
  const root = workspaceRoot();
  const untitled = ideHost.untitledPath(root, doc.fileName);
  if (untitled) {
    return untitled;
  }
  return doc.uri.toString();
}

function payload(doc, position) {
  const body = { path: filePath(doc), source: doc.getText(), files: openSources() };
  if (position) {
    body.offset = doc.offsetAt(position);
  }
  return body;
}

function schedule(doc) {
  if (!isRose(doc)) {
    return;
  }
  const key = doc.uri.toString();
  const prev = timers.get(key);
  if (prev) {
    clearTimeout(prev);
  }
  timers.set(
    key,
    setTimeout(() => {
      timers.delete(key);
      refresh(doc);
    }, 400)
  );
}

async function refresh(doc) {
  if (!isRose(doc)) {
    return;
  }
  try {
    const msg = await request({ method: "check", ...payload(doc) });
    if (doc.isClosed) {
      return;
    }
    const mine = [];
    const extras = new Map();
    for (const d of msg.diagnostics || []) {
      if (sameDiagFile(doc, d.file)) {
        mine.push(toDiagnostic(doc, d));
        continue;
      }
      const uri = uriForFile(d.file);
      const open = vscode.workspace.textDocuments.find((item) => item.uri.toString() === uri.toString());
      if (open) {
        continue;
      }
      const key = uri.toString();
      if (!extras.has(key)) {
        extras.set(key, { uri, items: [] });
      }
      extras.get(key).items.push(toDiagnostic(null, d));
    }
    diagnostics.set(doc.uri, mine);
    const owner = doc.uri.toString();
    const prev = published.get(owner) || [];
    const next = [];
    for (const [key, group] of extras) {
      diagnostics.set(group.uri, group.items);
      next.push(key);
    }
    for (const old of prev) {
      if (next.includes(old)) {
        continue;
      }
      const stillOpen = vscode.workspace.textDocuments.some((item) => item.uri.toString() === old);
      if (stillOpen) {
        continue;
      }
      diagnostics.delete(vscode.Uri.parse(old));
    }
    published.set(owner, next);
    setStatus("RoseGold", "Language service is running");
  } catch (err) {
    log(String(err.message || err));
    setStatus("RoseGold (stopped)", String(err.message || err));
  }
}

function toDiagnostic(doc, d) {
  const line = Math.max(0, (d.line || 1) - 1);
  const col = Math.max(0, (d.col || 1) - 1);
  const text = doc && line < doc.lineCount ? doc.lineAt(line).text : "";
  let endLine = line;
  let endCol = col + 1;
  if (d.endLine && d.endCol) {
    endLine = Math.max(0, d.endLine - 1);
    endCol = Math.max(0, d.endCol - 1);
  } else if (doc && col < text.length) {
    const rest = text.slice(col);
    const word = rest.match(/^[A-Za-z0-9_]+|^./);
    endCol = col + (word ? word[0].length : 1);
  }
  if (doc && endLine === line) {
    endCol = Math.min(text.length, Math.max(col, endCol));
  }
  const startCol = doc ? Math.min(col, text.length) : col;
  const range = new vscode.Range(line, startCol, endLine, endCol);
  const sev = String(d.severity || "error").toLowerCase();
  let severity = vscode.DiagnosticSeverity.Error;
  if (sev === "warning" || sev === "warn") {
    severity = vscode.DiagnosticSeverity.Warning;
  } else if (sev === "info" || sev === "information") {
    severity = vscode.DiagnosticSeverity.Information;
  } else if (sev === "hint") {
    severity = vscode.DiagnosticSeverity.Hint;
  }
  let message = d.message || "error";
  if (d.hint) {
    message = message + "\n" + d.hint;
  }
  const item = new vscode.Diagnostic(range, message, severity);
  item.source = "rosegold";
  if (d.kind) {
    item.code = d.kind;
  }
  if (d.kind === "unused" && vscode.DiagnosticTag) {
    item.tags = [vscode.DiagnosticTag.Unnecessary];
  } else if (d.kind === "deprecated" && vscode.DiagnosticTag) {
    item.tags = [vscode.DiagnosticTag.Deprecated];
  }
  return item;
}

async function provideInlayHints(doc, range, token) {
  if (!isRose(doc) || (token && token.isCancellationRequested)) {
    return [];
  }
  let msg;
  try {
    msg = await request({ method: "inlays", path: filePath(doc), source: doc.getText(), files: openSources() });
  } catch (err) {
    log(String(err.message || err));
    return [];
  }
  if (token && token.isCancellationRequested) {
    return [];
  }
  const hints = [];
  for (const item of msg.hints || []) {
    const line = Math.max(0, (item.line || 1) - 1);
    if (line >= doc.lineCount) {
      continue;
    }
    const text = doc.lineAt(line).text;
    const col = Math.min(text.length, Math.max(0, (item.col || 1) - 1));
    const pos = new vscode.Position(line, col);
    if (range && !range.contains(pos)) {
      continue;
    }
    const typeHint = item.kind === "type";
    const hint = new vscode.InlayHint(
      pos,
      item.label || "",
      typeHint ? vscode.InlayHintKind.Type : vscode.InlayHintKind.Parameter
    );
    if (typeHint) {
      hint.paddingLeft = true;
    } else {
      hint.paddingRight = true;
    }
    hints.push(hint);
  }
  return hints;
}

async function provideHover(doc, position) {
  let msg;
  try {
    msg = await request({ method: "hover", ...payload(doc, position) });
  } catch (err) {
    log(String(err.message || err));
    return null;
  }
  const info = msg.hover;
  if (!info) {
    return null;
  }
  const md = new vscode.MarkdownString();
  md.appendCodeblock(info.signature || info.name || "", "rosegold");
  const bits = [];
  if (info.kind) {
    bits.push(info.kind);
  }
  if (info.crate) {
    bits.push(info.crate);
  }
  if (info.deprecated) {
    bits.push("~~deprecated~~");
  }
  if (bits.length) {
    md.appendMarkdown("\n\n" + bits.join(" · "));
  }
  if (info.doc) {
    md.appendMarkdown("\n\n" + info.doc);
  }
  const start = offsetPos(doc, info.start);
  const end = offsetPos(doc, info.end);
  return new vscode.Hover(md, new vscode.Range(start, end));
}

const COMPLETION_KIND = {
  keyword: vscode.CompletionItemKind.Keyword,
  type: vscode.CompletionItemKind.Type || vscode.CompletionItemKind.Class,
  function: vscode.CompletionItemKind.Function,
  method: vscode.CompletionItemKind.Method,
  field: vscode.CompletionItemKind.Field,
  variable: vscode.CompletionItemKind.Variable,
  class: vscode.CompletionItemKind.Class,
  struct: vscode.CompletionItemKind.Struct,
  module: vscode.CompletionItemKind.Module,
  signal: vscode.CompletionItemKind.Event,
  macro: vscode.CompletionItemKind.Function,
};

async function provideCompletionItems(doc, position) {
  let remote = [];
  try {
    const msg = await request({ method: "complete", ...payload(doc, position) });
    remote = msg.items || [];
  } catch (err) {
    log(String(err.message || err));
  }
  return remote.map((item) => {
    const done = new vscode.CompletionItem(item.label, COMPLETION_KIND[item.kind] || vscode.CompletionItemKind.Text);
    done.detail = item.detail || item.kind;
    if (item.detail) {
      done.documentation = item.detail;
    }
    return done;
  });
}

async function provideDefinition(doc, position) {
  let msg;
  try {
    msg = await request({ method: "goto", ...payload(doc, position) });
  } catch (err) {
    log(String(err.message || err));
    return null;
  }
  return msg.loc ? locToLocation(doc, msg.loc) : null;
}

async function provideReferences(doc, position) {
  let msg;
  try {
    msg = await request({ method: "usages", ...payload(doc, position) });
  } catch (err) {
    log(String(err.message || err));
    return [];
  }
  return (msg.hits || []).map((hit) => locToLocation(doc, hit)).filter(Boolean);
}

async function provideRenameEdits(doc, position, newName) {
  const msg = await request({ method: "rename", newName, ...payload(doc, position) });
  const hits = msg.hits || [];
  if (!hits.length) {
    throw new Error("No RoseGold symbol at this position");
  }
  const edit = new vscode.WorkspaceEdit();
  for (const hit of hits) {
    const loc = locToLocation(doc, hit);
    if (loc) {
      edit.replace(loc.uri, loc.range, newName);
    }
  }
  return edit;
}

async function provideSignatureHelp(doc, position) {
  let msg;
  try {
    msg = await request({ method: "signature", ...payload(doc, position) });
  } catch (err) {
    log(String(err.message || err));
    return null;
  }
  const info = msg.signature;
  if (!info) {
    return null;
  }
  const sig = new vscode.SignatureInformation(info.label || "");
  const params = info.params || [];
  for (let i = 0; i < params.length; i++) {
    const start = info.paramStarts ? info.paramStarts[i] : undefined;
    const end = info.paramEnds ? info.paramEnds[i] : undefined;
    const label = start != null && end != null ? [start, end] : params[i];
    sig.parameters.push(new vscode.ParameterInformation(label, params[i]));
  }
  const help = new vscode.SignatureHelp();
  help.signatures = [sig];
  help.activeSignature = 0;
  help.activeParameter = info.activeParam || 0;
  return help;
}

async function provideCodeActions(doc, range, context) {
  if (!isRose(doc) || (context && context.only && !context.only.contains(vscode.CodeActionKind.QuickFix))) {
    return [];
  }
  let msg;
  try {
    msg = await request({
      method: "code_actions",
      offset: doc.offsetAt(range.start),
      endOffset: doc.offsetAt(range.end),
      ...payload(doc),
    });
  } catch (err) {
    log(String(err.message || err));
    return [];
  }
  const actions = [];
  for (const item of msg.actions || []) {
    const action = new vscode.CodeAction(item.title || "Quick fix", vscode.CodeActionKind.QuickFix);
    const edit = new vscode.WorkspaceEdit();
    for (const change of item.edits || []) {
      const uri = !change.path || pathEquals(change.path, filePath(doc)) ? doc.uri : vscode.Uri.file(change.path);
      const start = new vscode.Position(Math.max(0, (change.line || 1) - 1), Math.max(0, (change.col || 1) - 1));
      const end = new vscode.Position(Math.max(0, (change.endLine || change.line || 1) - 1), Math.max(0, (change.endCol || change.col || 1) - 1));
      edit.replace(uri, new vscode.Range(start, end), change.newText ?? "");
    }
    action.edit = edit;
    if (context && context.diagnostics && context.diagnostics.length) {
      action.diagnostics = context.diagnostics;
    }
    actions.push(action);
  }
  return actions;
}

async function provideDocumentFormattingEdits(doc) {
  let msg;
  try {
    msg = await request({
      method: "format",
      compact: cfg().get("format.compact") === true,
      comments: cfg().get("format.comments") !== false,
      ...payload(doc),
    });
  } catch (err) {
    const message = String(err.message || err);
    log(message);
    vscode.window.showErrorMessage(message);
    return [];
  }
  const full = new vscode.Range(doc.positionAt(0), doc.positionAt(doc.getText().length));
  return [vscode.TextEdit.replace(full, msg.text ?? "")];
}

function offsetPos(doc, offset) {
  const n = Math.max(0, Math.min(doc.getText().length, offset || 0));
  return doc.positionAt(n);
}

function locToLocation(doc, loc) {
  if (!loc) {
    return null;
  }
  const same = !loc.path || pathEquals(loc.path, filePath(doc));
  const uri = same ? doc.uri : vscode.Uri.file(loc.path);
  const line = Math.max(0, (loc.line || 1) - 1);
  const col = Math.max(0, (loc.col || 1) - 1);
  const width = Math.max(1, (loc.end || 0) - (loc.start || 0));
  return new vscode.Location(uri, new vscode.Range(line, col, line, col + width));
}

function sameDiagFile(doc, file) {
  if (!file) {
    return true;
  }
  if (file === doc.uri.toString() || pathEquals(file, filePath(doc))) {
    return true;
  }
  return doc.uri.scheme === "file" && pathEquals(file, doc.uri.fsPath);
}

function openSources() {
  const files = {};
  for (const doc of vscode.workspace.textDocuments) {
    if (!isRose(doc) || doc.isClosed) {
      continue;
    }
    files[filePath(doc)] = doc.getText();
  }
  return files;
}

function uriForFile(file) {
  const open = vscode.workspace.textDocuments.find((doc) => {
    return (
      doc.uri.toString() === file ||
      pathEquals(filePath(doc), file) ||
      (doc.uri.scheme === "file" && pathEquals(doc.uri.fsPath, file))
    );
  });
  if (open) {
    return open.uri;
  }
  if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(file) && !/^[a-zA-Z]:[\\/]/.test(file)) {
    return vscode.Uri.parse(file);
  }
  return vscode.Uri.file(file);
}

function clearPublished(owner) {
  const prev = published.get(owner) || [];
  for (const old of prev) {
    diagnostics.delete(vscode.Uri.parse(old));
  }
  published.delete(owner);
}

function pathEquals(a, b) {
  if (!a || !b) {
    return false;
  }
  const norm = (p) => path.normalize(p).replace(/\\/g, "/").toLowerCase();
  return norm(a) === norm(b);
}

function activeRose() {
  const doc = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
  if (!isRose(doc) || doc.uri.scheme !== "file") {
    vscode.window.showInformationMessage("Open a RoseGold file to run it");
    return null;
  }
  return doc;
}

async function provideCodeLenses(doc) {
  if (!isRose(doc) || doc.uri.scheme !== "file") {
    return [];
  }
  const lenses = [];
  const project = projectFor(doc.uri.fsPath);
  let runnables = [];
  try {
    const msg = await request({
      method: "runnables",
      path: filePath(doc),
      source: doc.getText(),
      files: openSources(),
    });
    runnables = msg.runnables || [];
  } catch (err) {
    log(String(err.message || err));
    const at = findMain(doc.getText());
    if (at) {
      lenses.push(
        new vscode.CodeLens(at.range, {
          title: "$(play) Run",
          command: project && pathEquals(doc.uri.fsPath, project.entryPath) ? "rosegold.runProject" : "rosegold.runFile",
          arguments: project && pathEquals(doc.uri.fsPath, project.entryPath) ? [project.file] : [doc.uri.fsPath],
          tooltip: "Run main",
        })
      );
    }
  }
  for (const func of runnables) {
    if (!func.runnable) {
      continue;
    }
    if (func.kind === "main") {
      const useProject = project && pathEquals(doc.uri.fsPath, project.entryPath);
      lenses.push(
        new vscode.CodeLens(testRange(doc, func), {
          title: "$(play) Run",
          command: useProject ? "rosegold.runProject" : "rosegold.runFile",
          arguments: useProject ? [project.file] : [doc.uri.fsPath],
          tooltip: useProject ? "Run the project entry" : "Run main",
        })
      );
      continue;
    }
    lenses.push(
      new vscode.CodeLens(testRange(doc, func), {
        title: "$(play) Run",
        command: "rosegold.runFunction",
        arguments: [doc.uri.fsPath, func.name],
        tooltip: "Run " + func.name,
      })
    );
  }
  let tests = [];
  try {
    const msg = await request({
      method: "tests",
      path: filePath(doc),
      source: doc.getText(),
      files: openSources(),
    });
    tests = msg.tests || [];
  } catch (err) {
    log(String(err.message || err));
  }
  for (const func of tests) {
    lenses.push(
      new vscode.CodeLens(testRange(doc, func), {
        title: "$(play) Test",
        command: "rosegold.testFile",
        arguments: [doc.uri.fsPath],
        tooltip: "Run @test functions in this file",
      })
    );
  }
  return lenses;
}

function testRange(doc, func) {
  const line = Math.max(0, (func.line || 1) - 1);
  if (line >= doc.lineCount) {
    return new vscode.Range(0, 0, 0, 0);
  }
  const text = doc.lineAt(line).text;
  const raw = String(func.name || "");
  const name = raw.includes(".") ? raw.slice(raw.lastIndexOf(".") + 1) : raw;
  let col = name ? text.indexOf(name) : -1;
  if (col < 0) {
    col = Math.max(0, (func.col || 1) - 1);
  }
  const end = Math.min(text.length, col + Math.max(name.length, 1));
  return new vscode.Range(line, col, line, end);
}

function projectFor(file) {
  let dir = path.dirname(file);
  while (true) {
    const manifest = path.join(dir, "project.json");
    if (fs.existsSync(manifest)) {
      let data;
      try {
        data = JSON.parse(fs.readFileSync(manifest, "utf8"));
      } catch (err) {
        return null;
      }
      const entry = data && data.project && data.project.entry;
      if (typeof entry !== "string" || !entry.trim()) {
        return null;
      }
      return { file: manifest, entryPath: path.resolve(dir, entry) };
    }
    const parent = path.dirname(dir);
    if (parent === dir) {
      return null;
    }
    dir = parent;
  }
}

function findMain(text) {
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    const next = text[i + 1] || "";
    if (ch === "/" && next === "#") {
      i += 2;
      while (i < text.length && !(text[i] === "#" && text[i + 1] === "/")) {
        i += 1;
      }
      i = Math.min(text.length, i + 2);
      continue;
    }
    if (ch === "/" && next === "/") {
      while (i < text.length && text[i] !== "\n") {
        i += 1;
      }
      continue;
    }
    if (ch === "#") {
      while (i < text.length && text[i] !== "\n") {
        i += 1;
      }
      continue;
    }
    if (ch === '"') {
      i += 1;
      while (i < text.length && text[i] !== '"' && text[i] !== "\n") {
        i += text[i] === "\\" ? 2 : 1;
      }
      if (text[i] === '"') {
        i += 1;
      }
      continue;
    }
    if (isIdentStart(i, text, "fn")) {
      let j = i + 2;
      while (text[j] === " " || text[j] === "\t") {
        j += 1;
      }
      if (isIdentStart(j, text, "main")) {
        const start = positionAt(text, i);
        const end = positionAt(text, j + 4);
        return { range: new vscode.Range(start, end) };
      }
    }
    i += 1;
  }
  return null;
}

function isIdentStart(index, text, word) {
  if (!text.startsWith(word, index)) {
    return false;
  }
  const before = index > 0 ? text[index - 1] : "";
  const after = text[index + word.length] || "";
  return !identChar(before) && !identChar(after);
}

function identChar(ch) {
  return (ch >= "A" && ch <= "Z") || (ch >= "a" && ch <= "z") || (ch >= "0" && ch <= "9") || ch === "_";
}

function positionAt(text, index) {
  let line = 0;
  let col = 0;
  for (let i = 0; i < index && i < text.length; i += 1) {
    if (text[i] === "\n") {
      line += 1;
      col = 0;
    } else {
      col += 1;
    }
  }
  return new vscode.Position(line, col);
}

async function saveRoseDocs() {
  for (const doc of vscode.workspace.textDocuments) {
    if (!isRose(doc) || !doc.isDirty) {
      continue;
    }
    const saved = await doc.save();
    if (!saved) {
      vscode.window.showErrorMessage("Save the RoseGold file before running it");
      return false;
    }
  }
  return true;
}

function runCwd(file) {
  const found = projectFor(file);
  if (found) {
    return path.dirname(found.file);
  }
  return path.dirname(file);
}

async function runProject(projectFile) {
  if (typeof projectFile !== "string" || !projectFile) {
    const doc = activeRose();
    if (!doc) {
      return;
    }
    const found = projectFor(doc.uri.fsPath);
    if (!found) {
      vscode.window.showInformationMessage("No project.json for this file");
      return;
    }
    projectFile = found.file;
  }
  if (!(await saveRoseDocs())) {
    return;
  }
  await spawnRg(["run", projectFile], path.dirname(projectFile));
}

async function runTest(file) {
  if (!(await saveRoseDocs())) {
    return;
  }
  if (typeof file === "string" && file) {
    await spawnRg(["test", file], runCwd(file));
    return;
  }
  await runCli("test");
}

async function runCli(command, file) {
  let target = typeof file === "string" && file ? file : "";
  let doc = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
  if (!target) {
    doc = activeRose();
    if (!doc) {
      return;
    }
    target = doc.uri.fsPath;
  }
  if (!(await saveRoseDocs())) {
    return;
  }
  if (command === "run") {
    try {
      const source =
        doc && isRose(doc) && doc.uri.scheme === "file" && doc.uri.fsPath === target
          ? doc.getText()
          : fs.readFileSync(target, "utf8");
      const msg = await request({
        method: "runnables",
        path: target,
        source,
        files: openSources(),
      });
      const items = msg.runnables || [];
      const hasMain = items.some((item) => item.kind === "main");
      if (!hasMain) {
        const runnable = items.filter((item) => item.runnable);
        if (runnable.length) {
          vscode.window.showInformationMessage("This file has no main. Use Run on a function, or RoseGold: Run Function.");
        } else {
          vscode.window.showInformationMessage("This file has no main function to run");
        }
        return;
      }
    } catch (err) {
      log(String(err.message || err));
    }
  }
  await spawnRg([command, target], runCwd(target));
}

async function runFunction(file, name) {
  const doc = typeof file === "string" && file ? null : activeRose();
  const target = typeof file === "string" && file ? file : doc && doc.uri.fsPath;
  if (!target) {
    return;
  }
  if (!(await saveRoseDocs())) {
    return;
  }
  let chosen = typeof name === "string" ? name : "";
  if (!chosen) {
    const editor = vscode.window.activeTextEditor;
    const current = editor && editor.document.uri.fsPath === target ? editor.document : null;
    let runnables = [];
    try {
      const msg = await request({
        method: "runnables",
        path: target,
        source: current ? current.getText() : fs.readFileSync(target, "utf8"),
        files: openSources(),
      });
      runnables = (msg.runnables || []).filter((item) => item.runnable && item.kind !== "main");
    } catch (err) {
      vscode.window.showErrorMessage(String(err.message || err));
      return;
    }
    if (!runnables.length) {
      vscode.window.showInformationMessage("No zero-argument functions to run in this file");
      return;
    }
    if (current) {
      const line = current.lineAt(editor.selection.active.line).lineNumber + 1;
      const at = runnables.find((item) => item.line === line);
      if (at) {
        chosen = at.name;
      }
    }
    if (!chosen) {
      const pick = await vscode.window.showQuickPick(
        runnables.map((item) => ({ label: item.name, description: item.kind })),
        { placeHolder: "Run a RoseGold function" }
      );
      if (!pick) {
        return;
      }
      chosen = pick.label;
    }
  }
  await spawnRg(["run", "--fn", chosen, target], runCwd(target));
}

async function runWeb() {
  const doc = activeRose();
  if (!doc) {
    return;
  }
  if (!(await saveRoseDocs())) {
    return;
  }
  const out = doc.uri.fsPath.replace(/\.rg$/i, ".html");
  await spawnRg(["web", doc.uri.fsPath, "-o", out], runCwd(doc.uri.fsPath));
}

async function spawnRg(args, cwd) {
  const bin = rgBin();
  const channel = output;
  try {
    channel.show(true);
    channel.appendLine("");
    channel.appendLine("> " + args.join(" ") + "  (" + cwd + ")");
  } catch (err) {
    return;
  }
  await new Promise((resolve) => {
    const child = cp.spawn(bin, args, {
      cwd,
      windowsHide: true,
    });
    const write = (chunk) => {
      try {
        channel.append(String(chunk));
      } catch (err) {
        // The output channel is already closed when the extension host shuts down.
      }
    };
    child.stdout.on("data", write);
    child.stderr.on("data", write);
    child.on("error", (err) => {
      try {
        channel.appendLine(String(err));
      } catch (closed) {}
      resolve();
    });
    child.on("exit", (code) => {
      try {
        channel.appendLine("exit " + code);
      } catch (closed) {}
      resolve();
    });
  });
}

module.exports = { activate, deactivate };
