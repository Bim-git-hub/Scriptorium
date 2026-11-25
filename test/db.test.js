"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "scriptorium-test-"));
const db = require("../src/main/db");
db.open(dir);

test("skema + data awal", function () {
  assert.equal(db.codices().length, 1);
  assert.ok(db.tags().length >= 6);
});

test("buat surat, cari via FTS, patch parsial tak menghapus isi", function () {
  const row = db.upsert({ title: "Surat Hujan", body_text: "Hari ini hujan sejak subuh", tags: ["Mimpi"] });
  assert.ok(row.id > 0);
  assert.equal(row.word_count, 5);
  assert.deepEqual(row.tags, ["Mimpi"]);
  assert.equal(db.search("hujan")[0].id, row.id);

  db.upsert({ id: row.id, is_favorite: 1 });
  const after = db.get(row.id);
  assert.equal(after.is_favorite, 1);
  assert.equal(after.body_text, "Hari ini hujan sejak subuh");
  assert.equal(after.title, "Surat Hujan");
  assert.deepEqual(after.tags, ["Mimpi"]);
});

test("riwayat revisi tercatat saat isi berubah", function () {
  const row = db.upsert({ title: "Versi satu", body_text: "isi lama" });
  db.upsert({ id: row.id, body_text: "isi baru" });
  assert.equal(db.get(row.id).body_text, "isi baru");
  const n = db.file().prepare("SELECT COUNT(*) c FROM entry_revisions WHERE entry_id=?").get(row.id).c;
  assert.equal(Number(n), 1);
});

test("perapian: hapus lunak, pulihkan, hanguskan", function () {
  const a = db.upsert({ title: "Draf A", body_text: "satu" });
  const b = db.upsert({ title: "Draf B", body_text: "dua" });
  db.softDelete(a.id);
  assert.equal(db.listTrash().length, 1);
  assert.equal(db.list({}).some(function (e) { return e.id === a.id; }), false);
  db.restore(a.id);
  assert.equal(db.listTrash().length, 0);
  db.softDelete(b.id);
  db.purge(b.id);
  assert.equal(db.get(b.id), null);
});

test("pengaturan tersimpan sebagai JSON", function () {
  db.setSetting("target", 750);
  db.setSetting("tex", 0.6);
  const s = db.getAllSettings();
  assert.equal(s.target, 750);
  assert.equal(s.tex, 0.6);
});

test("statistik dan hari tersegel", function () {
  const stat = db.stats();
  assert.ok(stat.total >= 3);
  assert.ok(stat.words > 0);
  const row = db.upsert({ title: "Tersegel", body_text: "selesai", status: "sealed" });
  const month = Number(row.day.slice(5, 7)) - 1;
  const year = Number(row.day.slice(0, 4));
  assert.ok(db.sealedDays(year, month).includes(Number(row.day.slice(8))));
});

test.after(function () {
  try { fs.rmSync(dir, { recursive: true, force: true }); } catch (e) { /* abaikan */ }
});
