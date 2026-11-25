"use strict";
/* Lapisan data Scriptorium.
   Pakai node:sqlite (bawaan Electron) — tanpa native addon, tanpa electron-rebuild.
   ponytail: better-sqlite3 jadi pilihan PRD; node:sqlite dipilih karena risiko
   build native di Windows adalah risiko #1 di PRD §14. Upgrade path: ganti
   DatabaseSync dengan better-sqlite3 bila butuh fitur yang tidak ada di sini. */
const { DatabaseSync } = require("node:sqlite");
const fs = require("node:fs");
const path = require("node:path");
const { app } = require("electron");

const SCHEMA = `
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA synchronous = NORMAL;

CREATE TABLE IF NOT EXISTS codices(
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  cover_style TEXT NOT NULL DEFAULT 'default',
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS entries(
  id INTEGER PRIMARY KEY,
  codex_id INTEGER NOT NULL REFERENCES codices(id),
  title TEXT NOT NULL DEFAULT '',
  body_json TEXT NOT NULL DEFAULT '{}',
  body_text TEXT NOT NULL DEFAULT '',
  day TEXT NOT NULL,
  written_at INTEGER NOT NULL,
  status TEXT NOT NULL DEFAULT 'draft' CHECK(status IN ('draft','sealed','buried')),
  unseal_at INTEGER,
  humor TEXT,
  is_favorite INTEGER NOT NULL DEFAULT 0,
  word_count INTEGER NOT NULL DEFAULT 0,
  deleted_at INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS entry_revisions(
  id INTEGER PRIMARY KEY,
  entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  body_json TEXT NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tags(
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  emblem TEXT,
  color TEXT
);

CREATE TABLE IF NOT EXISTS entry_tags(
  entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY(entry_id, tag_id)
);

CREATE TABLE IF NOT EXISTS attachments(
  id INTEGER PRIMARY KEY,
  entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  file_hash TEXT NOT NULL,
  mime TEXT,
  size INTEGER,
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS settings(
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS achievements(
  id TEXT PRIMARY KEY,
  unlocked_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_entries_day ON entries(day);
CREATE INDEX IF NOT EXISTS idx_entries_status ON entries(status);
CREATE INDEX IF NOT EXISTS idx_entries_deleted ON entries(deleted_at);
CREATE INDEX IF NOT EXISTS idx_entries_codex ON entries(codex_id);
`;

const FTS_SCHEMA = `
CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(title, body_text, content='entries', content_rowid='id');
CREATE TRIGGER IF NOT EXISTS entries_fts_ai AFTER INSERT ON entries BEGIN
  INSERT INTO entries_fts(rowid, title, body_text) VALUES (new.id, new.title, new.body_text);
END;
CREATE TRIGGER IF NOT EXISTS entries_fts_ad AFTER DELETE ON entries BEGIN
  INSERT INTO entries_fts(entries_fts, rowid, title, body_text) VALUES ('delete', old.id, old.title, old.body_text);
END;
CREATE TRIGGER IF NOT EXISTS entries_fts_au AFTER UPDATE ON entries BEGIN
  INSERT INTO entries_fts(entries_fts, rowid, title, body_text) VALUES ('delete', old.id, old.title, old.body_text);
  INSERT INTO entries_fts(rowid, title, body_text) VALUES (new.id, new.title, new.body_text);
END;
`;

let db = null;
let hasFts = false;

function dataDir() {
  // Mode portable: electron-builder set PORTABLE_EXECUTABLE_DIR, atau
  // portable.flag ditaruh di samping .exe → data\ di sebelahnya.
  const exeDir = process.env.PORTABLE_EXECUTABLE_DIR || path.dirname(process.execPath);
  if (process.env.PORTABLE_EXECUTABLE_DIR ||
      fs.existsSync(path.join(exeDir, "portable.flag"))) {
    const d = path.join(exeDir, "data");
    fs.mkdirSync(d, { recursive: true });
    return d;
  }
  const d = app.getPath("userData");
  fs.mkdirSync(d, { recursive: true });
  return d;
}

function probeFts() {
  try {
    db.exec("CREATE VIRTUAL TABLE IF NOT EXISTS _fts_probe USING fts5(x)");
    db.exec("DROP TABLE IF EXISTS _fts_probe");
    return true;
  } catch (e) {
    return false;
  }
}

function seed() {
  const n = db.prepare("SELECT COUNT(*) c FROM codices").get().c;
  if (!n) {
    db.prepare("INSERT INTO codices(name, cover_style, created_at) VALUES(?,?,?)")
      .run("Jurnal Utama", "default", Date.now());
  }
  const t = db.prepare("SELECT COUNT(*) c FROM tags").get().c;
  if (!t) {
    const ins = db.prepare("INSERT INTO tags(name, emblem, color) VALUES(?,?,?)");
    ["Pribadi", "Kerja", "Mimpi", "Syukur", "Penyesalan", "Surat Terkubur"]
      .forEach(function (name) { ins.run(name, null, null); });
  }
}

function open(dirOverride) {
  if (db) return db;
  const file = path.join(dirOverride || dataDir(), "scriptorium.db");
  db = new DatabaseSync(file);
  db.exec(SCHEMA);
  hasFts = probeFts();
  if (hasFts) db.exec(FTS_SCHEMA);
  seed();
  return db;
}

function num(v) { return typeof v === "bigint" ? Number(v) : v; }
function int0(v) { const n = Number(v); return Number.isFinite(n) ? Math.trunc(n) : 0; }
function dayOf(ts) {
  const d = new Date(ts);
  const p = function (n) { return String(n).padStart(2, "0"); };
  return d.getFullYear() + "-" + p(d.getMonth() + 1) + "-" + p(d.getDate());
}

/* ---------- tags ---------- */
function tagsOf(entryId) {
  return db.prepare(
    "SELECT t.name n FROM tags t JOIN entry_tags et ON et.tag_id=t.id WHERE et.entry_id=?"
  ).all(entryId).map(function (r) { return r.n; });
}

function setTags(entryId, names) {
  db.prepare("DELETE FROM entry_tags WHERE entry_id=?").run(entryId);
  const find = db.prepare("SELECT id FROM tags WHERE name=?");
  const ins = db.prepare("INSERT INTO tags(name, emblem, color) VALUES(?,?,?)");
  (names || []).forEach(function (name) {
    let row = find.get(name);
    if (!row) { ins.run(name, null, null); row = find.get(name); }
    db.prepare("INSERT OR IGNORE INTO entry_tags(entry_id, tag_id) VALUES(?,?)")
      .run(entryId, row.id);
  });
}

function shape(r) {
  if (!r) return null;
  return {
    id: r.id, codex_id: r.codex_id, title: r.title,
    body_text: r.body_text, day: r.day, written_at: r.written_at,
    status: r.status, unseal_at: r.unseal_at, humor: r.humor,
    is_favorite: r.is_favorite, word_count: r.word_count,
    deleted_at: r.deleted_at, created_at: r.created_at, updated_at: r.updated_at,
    tags: tagsOf(r.id)
  };
}

/* ---------- entries ---------- */
const LIST_SQL =
  "SELECT * FROM entries WHERE deleted_at IS NULL" +
  " AND (?='' OR (?='fav' AND is_favorite=1) OR (?='Favorit' AND is_favorite=1)" +
  "      OR status=?)" +
  " ORDER BY written_at DESC, id DESC LIMIT ?";

function list(opts) {
  opts = opts || {};
  const f = opts.filter || "";
  const limit = Math.min(opts.limit || 500, 2000);
  let rows;
  if (f && f !== "Semua" && f !== "Favorit") {
    rows = db.prepare(
      "SELECT e.* FROM entries e JOIN entry_tags et ON et.entry_id=e.id" +
      " JOIN tags t ON t.id=et.tag_id" +
      " WHERE e.deleted_at IS NULL AND t.name=? ORDER BY e.written_at DESC LIMIT ?"
    ).all(f, limit);
  } else {
    rows = db.prepare(LIST_SQL).all(f, f, f, f === "Favorit" ? "sealed" : "\u0000", limit);
  }
  return rows.map(shape);
}

function get(id) {
  return shape(db.prepare("SELECT * FROM entries WHERE id=?").get(id));
}

function search(q) {
  q = String(q || "").trim();
  if (!q) return [];
  if (hasFts) {
    try {
      const rows = db.prepare(
        "SELECT e.* FROM entries e JOIN entries_fts f ON f.rowid=e.id" +
        " WHERE entries_fts MATCH ? AND e.deleted_at IS NULL" +
        " ORDER BY e.written_at DESC LIMIT 200"
      ).all('"' + q.replace(/"/g, '""') + '"');
      if (rows.length) return rows.map(shape);
    } catch (e) { /* jatuh ke LIKE */ }
  }
  const like = "%" + q.replace(/[%_]/g, " ") + "%";
  return db.prepare(
    "SELECT * FROM entries WHERE deleted_at IS NULL" +
    " AND (title LIKE ? OR body_text LIKE ?)" +
    " ORDER BY written_at DESC LIMIT 200"
  ).all(like, like).map(shape);
}

function upsert(d) {
  d = d || {};
  const now = Date.now();
  const has = function (k) {
    return Object.prototype.hasOwnProperty.call(d, k) && d[k] !== undefined && d[k] !== null;
  };
  const wc = function (text) {
    return String(text || "").trim() ? String(text).trim().split(/\s+/).length : 0;
  };
  if (d.id) {
    const old = db.prepare("SELECT * FROM entries WHERE id=?").get(d.id);
    if (!old) return null;
    const sets = [], vals = [];
    const put = function (col, v) { sets.push(col + "=?"); vals.push(v); };
    if (has("title")) put("title", String(d.title));
    const nj = has("body_json") ? String(d.body_json) : old.body_json;
    const nt = has("body_text") ? String(d.body_text) : old.body_text;
    if (nj !== old.body_json || nt !== old.body_text) {
      db.prepare("INSERT INTO entry_revisions(entry_id, body_json, created_at) VALUES(?,?,?)")
        .run(d.id, old.body_json, now);
    }
    if (has("body_json")) put("body_json", nj);
    if (has("body_text")) {
      put("body_text", nt);
      put("word_count", wc(nt));
    }
    if (has("humor")) put("humor", d.humor || null);
    if (has("is_favorite")) put("is_favorite", d.is_favorite ? 1 : 0);
    if (has("status")) put("status", d.status);
    if (has("unseal_at")) put("unseal_at", d.unseal_at || null);
    if (has("codex_id")) put("codex_id", int0(d.codex_id));
    put("updated_at", now);
    if (sets.length > 1) {
      const sql = "UPDATE entries SET " + sets.join(",") + " WHERE id=?";
      const stmt = db.prepare(sql);
      stmt.run.apply(stmt, vals.concat(d.id));
    }
    if (Array.isArray(d.tags)) setTags(d.id, d.tags);
    return get(d.id);
  }
  const writtenAt = has("written_at") ? Number(d.written_at) : now;
  const bodyText = has("body_text") ? String(d.body_text) : "";
  const info = db.prepare(
    "INSERT INTO entries(codex_id,title,body_json,body_text,day,written_at,status," +
    "unseal_at,humor,is_favorite,word_count,created_at,updated_at)" +
    " VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)"
  ).run(
    has("codex_id") ? int0(d.codex_id) : 1,
    has("title") ? String(d.title) : "",
    has("body_json") ? String(d.body_json) : "{}",
    bodyText, dayOf(writtenAt), writtenAt,
    has("status") ? String(d.status) : "draft",
    has("unseal_at") ? Number(d.unseal_at) || null : null,
    has("humor") ? String(d.humor) : null,
    has("is_favorite") ? (d.is_favorite ? 1 : 0) : 0,
    wc(bodyText), now, now
  );
  const id = num(info.lastInsertRowid);
  if (Array.isArray(d.tags)) setTags(id, d.tags);
  return get(id);
}

function softDelete(id) {
  return db.prepare("UPDATE entries SET deleted_at=?, updated_at=? WHERE id=?")
    .run(Date.now(), Date.now(), id).changes > 0;
}
function restore(id) {
  return db.prepare("UPDATE entries SET deleted_at=NULL, updated_at=? WHERE id=?")
    .run(Date.now(), id).changes > 0;
}
function purge(id) {
  // Hapus indeks FTS manual: trigger AFTER DELETE sudah menanganinya bila aktif.
  return db.prepare("DELETE FROM entries WHERE id=?").run(id).changes > 0;
}
function emptyTrash() {
  db.prepare("DELETE FROM entries WHERE deleted_at IS NOT NULL").run();
  return true;
}

/* ---------- perapian / kalender / statistik ---------- */
function listTrash() {
  return db.prepare(
    "SELECT * FROM entries WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC"
  ).all().map(shape);
}
function byDay(day) {
  return db.prepare(
    "SELECT * FROM entries WHERE day=? AND deleted_at IS NULL ORDER BY written_at"
  ).all(day).map(shape);
}
function sealedDays(year, month) {
  return db.prepare(
    "SELECT DISTINCT day FROM entries WHERE deleted_at IS NULL AND status='sealed'" +
    " AND day LIKE ?"
  ).all(year + "-" + String(month + 1).padStart(2, "0") + "-%")
    .map(function (r) { return Number(r.day.slice(8)); });
}
function chain() {
  const ok = db.prepare(
    "SELECT DISTINCT day FROM entries WHERE deleted_at IS NULL ORDER BY day DESC"
  ).all().map(function (r) { return r.day; });
  const set = new Set(ok);
  let n = 0;
  const cur = new Date();
  for (;;) {
    const p = function (v) { return String(v).padStart(2, "0"); };
    const key = cur.getFullYear() + "-" + p(cur.getMonth() + 1) + "-" + p(cur.getDate());
    if (!set.has(key)) break;
    n++;
    cur.setDate(cur.getDate() - 1);
  }
  return n;
}
function stats() {
  const r = db.prepare(
    "SELECT COUNT(*) total," +
    " COALESCE(SUM(word_count),0) words," +
    " COUNT(DISTINCT day) days" +
    " FROM entries WHERE deleted_at IS NULL"
  ).get();
  return { total: r.total, words: r.words, days: r.days, chain: chain() };
}

/* ---------- codices ---------- */
function codices() {
  return db.prepare(
    "SELECT c.*, (SELECT COUNT(*) FROM entries e WHERE e.codex_id=c.id AND e.deleted_at IS NULL) n" +
    " FROM codices c ORDER BY c.id"
  ).all().map(function (r) {
    return { id: r.id, name: r.name, cover_style: r.cover_style, created_at: r.created_at, entries: r.n };
  });
}
function addCodex(name) {
  const info = db.prepare("INSERT INTO codices(name, cover_style, created_at) VALUES(?,?,?)")
    .run(String(name || "Kodeks Baru"), "default", Date.now());
  return num(info.lastInsertRowid);
}
function tags() {
  return db.prepare("SELECT * FROM tags ORDER BY name").all();
}

/* ---------- settings ---------- */
function getAllSettings() {
  const out = {};
  db.prepare("SELECT key, value FROM settings").all().forEach(function (r) {
    try { out[r.key] = JSON.parse(r.value); } catch (e) { out[r.key] = r.value; }
  });
  return out;
}
function setSetting(key, value) {
  db.prepare("INSERT INTO settings(key, value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value")
    .run(String(key), JSON.stringify(value === undefined ? null : value));
  return true;
}

module.exports = {
  open: open,
  list: list, get: get, search: search, upsert: upsert,
  softDelete: softDelete, restore: restore, purge: purge, emptyTrash: emptyTrash,
  listTrash: listTrash, byDay: byDay, sealedDays: sealedDays, stats: stats,
  codices: codices, addCodex: addCodex, tags: tags,
  getAllSettings: getAllSettings, setSetting: setSetting,
  hasFts: function () { return hasFts; },
  file: function () { return db ? db : null; }
};
