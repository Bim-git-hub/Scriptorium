"use strict";
/* Proses utama: jendela, keamanan, IPC, database. */
const { app, BrowserWindow, ipcMain, session } = require("electron");
const path = require("node:path");
const db = require("./db");

let win = null;

/* ---------- keamanan ---------- */
function lockDownNetwork() {
  // PRD §9: tidak ada permintaan jaringan keluar sama sekali.
  session.defaultSession.webRequest.onBeforeRequest(function (details, cb) {
    const u = details.url;
    const ok = u.startsWith("file://") || u.startsWith("data:") ||
      u.startsWith("devtools://") || u.startsWith("chrome-error://") ||
      u.startsWith("chrome-extension://");
    cb({ cancel: !ok });
  });
}

function createWindow() {
  win = new BrowserWindow({
    width: 1380, height: 880, minWidth: 980, minHeight: 620,
    backgroundColor: "#1d130b",
    show: false,
    title: "Scriptorium",
    webPreferences: {
      preload: path.join(__dirname, "..", "preload", "index.js"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      spellcheck: false,
      devTools: !app.isPackaged
    }
  });
  win.once("ready-to-show", function () { win.show(); });
  win.loadFile(path.join(__dirname, "..", "..", "index.html"));
  win.on("closed", function () { win = null; });
}

/* ---------- IPC ---------- */
function str(v, d) { return typeof v === "string" ? v : (d === undefined ? "" : d); }
function int(v, d) { const n = Number(v); return Number.isFinite(n) ? Math.trunc(n) : d; }

function handle(channel, fn) {
  ipcMain.handle(channel, function (_e) {
    const args = Array.prototype.slice.call(arguments, 1);
    try {
      return fn.apply(null, args);
    } catch (err) {
      console.error("[ipc]", channel, err);
      throw new Error(String((err && err.message) || err));
    }
  });
}

function registerIpc() {
  handle("entries:list", function (o) {
    o = o || {};
    return db.list({ filter: str(o.filter), limit: int(o.limit, 500) });
  });
  handle("entries:get", function (id) { return db.get(int(id, 0)); });
  handle("entries:search", function (q) { return db.search(str(q)); });
  handle("entries:upsert", function (d) {
    d = d || {};
    const o = {};
    if (d.id != null && int(d.id, 0)) o.id = int(d.id, 0);
    if (d.codex_id != null) o.codex_id = int(d.codex_id, 1);
    if (d.title != null) o.title = str(d.title);
    if (d.body_json != null) o.body_json = str(d.body_json);
    if (d.body_text != null) o.body_text = str(d.body_text);
    if (d.written_at != null) o.written_at = int(d.written_at, Date.now());
    if (d.status != null) o.status = str(d.status, "draft");
    if (d.unseal_at != null) o.unseal_at = int(d.unseal_at, 0) || null;
    if (d.humor != null) o.humor = str(d.humor);
    if (d.is_favorite != null) o.is_favorite = d.is_favorite ? 1 : 0;
    if (Array.isArray(d.tags)) o.tags = d.tags.map(function (t) { return str(t); });
    return db.upsert(o);
  });
  handle("entries:delete", function (id) { return db.softDelete(int(id, 0)); });
  handle("entries:restore", function (id) { return db.restore(int(id, 0)); });
  handle("entries:purge", function (id) { return db.purge(int(id, 0)); });
  handle("entries:emptyTrash", function () { return db.emptyTrash(); });
  handle("entries:trash", function () { return db.listTrash(); });
  handle("entries:byDay", function (day) { return db.byDay(str(day)); });
  handle("entries:sealedDays", function (y, m) {
    return db.sealedDays(int(y, 2026), int(m, 0));
  });
  handle("stats:get", function () { return db.stats(); });
  handle("codices:list", function () { return db.codices(); });
  handle("codices:add", function (name) { return db.addCodex(str(name)); });
  handle("tags:list", function () { return db.tags(); });
  handle("settings:getAll", function () { return db.getAllSettings(); });
  handle("settings:set", function (key, value) {
    return db.setSetting(str(key), value);
  });
  handle("app:info", function () {
    return { version: app.getVersion(), fts: db.hasFts(), packaged: app.isPackaged };
  });
}

/* ---------- jalankan ---------- */
const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on("second-instance", function () {
    if (win) { if (win.isMinimized()) win.restore(); win.focus(); }
  });
  app.whenReady().then(function () {
    lockDownNetwork();
    db.open();
    registerIpc();
    createWindow();
    app.on("activate", function () {
      if (BrowserWindow.getAllWindows().length === 0) createWindow();
    });
  });
  app.on("window-all-closed", function () {
    if (process.platform !== "darwin") app.quit();
  });
}
