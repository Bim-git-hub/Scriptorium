//! Lapisan data Scriptorium: SQLite lewat rusqlite (bundled), WAL + FTS5.

use chrono::{Duration, Local, TimeZone};
use rusqlite::{
    params, params_from_iter, types::Value as SqlValue, Connection, OptionalExtension, Row,
};
use serde_json::{json, Map, Value};
use std::path::Path;

const SCHEMA: &str = r#"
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
"#;

const FTS_SCHEMA: &str = r#"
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
"#;

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn day_of(ts: i64) -> String {
    Local
        .timestamp_millis_opt(ts)
        .single()
        .unwrap_or_else(Local::now)
        .format("%Y-%m-%d")
        .to_string()
}

pub fn open(path: &Path) -> Result<Connection, String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    let fts = probe_fts(&conn);
    if fts {
        conn.execute_batch(FTS_SCHEMA).map_err(|e| e.to_string())?;
    }
    seed(&conn)?;
    Ok(conn)
}

fn probe_fts(conn: &Connection) -> bool {
    conn.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS _fts_probe USING fts5(x); DROP TABLE IF EXISTS _fts_probe;",
    )
    .is_ok()
}

fn seed(conn: &Connection) -> Result<(), String> {
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM codices", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if n == 0 {
        conn.execute(
            "INSERT INTO codices(name, cover_style, created_at) VALUES(?1,'default',?2)",
            params!["Jurnal Utama", now_ms()],
        )
        .map_err(|e| e.to_string())?;
    }
    let t: i64 = conn
        .query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if t == 0 {
        for name in [
            "Pribadi",
            "Kerja",
            "Mimpi",
            "Syukur",
            "Penyesalan",
            "Surat Terkubur",
        ] {
            conn.execute(
                "INSERT OR IGNORE INTO tags(name) VALUES(?1)",
                params![name],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: i64,
    pub codex_id: i64,
    pub title: String,
    pub body_json: String,
    pub body_text: String,
    pub day: String,
    pub written_at: i64,
    pub status: String,
    pub unseal_at: Option<i64>,
    pub humor: Option<String>,
    pub is_favorite: i64,
    pub word_count: i64,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Entry {
    fn from_row(r: &Row) -> rusqlite::Result<Self> {
        Ok(Entry {
            id: r.get("id")?,
            codex_id: r.get("codex_id")?,
            title: r.get("title")?,
            body_json: r.get("body_json")?,
            body_text: r.get("body_text")?,
            day: r.get("day")?,
            written_at: r.get("written_at")?,
            status: r.get("status")?,
            unseal_at: r.get("unseal_at")?,
            humor: r.get("humor")?,
            is_favorite: r.get("is_favorite")?,
            word_count: r.get("word_count")?,
            deleted_at: r.get("deleted_at")?,
            created_at: r.get("created_at")?,
            updated_at: r.get("updated_at")?,
        })
    }

    pub fn to_json(&self, tags: Vec<String>) -> Value {
        json!({
            "id": self.id,
            "codex_id": self.codex_id,
            "title": self.title,
            "body_text": self.body_text,
            "day": self.day,
            "written_at": self.written_at,
            "status": self.status,
            "unseal_at": self.unseal_at,
            "humor": self.humor,
            "is_favorite": self.is_favorite,
            "word_count": self.word_count,
            "deleted_at": self.deleted_at,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
            "tags": tags,
        })
    }
}

fn tags_of(conn: &Connection, entry_id: i64) -> Result<Vec<String>, String> {
    let mut st = conn
        .prepare(
            "SELECT t.name FROM tags t JOIN entry_tags et ON et.tag_id=t.id \
             WHERE et.entry_id=?1 ORDER BY t.name",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![entry_id], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

fn set_tags(conn: &Connection, entry_id: i64, names: &[String]) -> Result<(), String> {
    conn.execute("DELETE FROM entry_tags WHERE entry_id=?1", params![entry_id])
        .map_err(|e| e.to_string())?;
    for name in names {
        conn.execute("INSERT OR IGNORE INTO tags(name) VALUES(?1)", params![name])
            .map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR IGNORE INTO entry_tags(entry_id, tag_id) \
             SELECT ?1, id FROM tags WHERE name=?2",
            params![entry_id, name],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn shape(conn: &Connection, e: Entry) -> Result<Value, String> {
    let tags = tags_of(conn, e.id)?;
    Ok(e.to_json(tags))
}

fn get_raw(conn: &Connection, id: i64) -> Result<Option<Entry>, String> {
    conn.query_row("SELECT * FROM entries WHERE id=?1", params![id], Entry::from_row)
        .optional()
        .map_err(|e| e.to_string())
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<Value>, String> {
    match get_raw(conn, id)? {
        Some(e) => Ok(Some(shape(conn, e)?)),
        None => Ok(None),
    }
}

pub fn list(conn: &Connection, filter: &str, limit: i64) -> Result<Vec<Value>, String> {
    let limit = limit.clamp(1, 2000);
    let entries: Vec<Entry> = if !filter.is_empty() && filter != "Semua" && filter != "Favorit" {
        let mut st = conn
            .prepare(
                "SELECT e.* FROM entries e \
                 JOIN entry_tags et ON et.entry_id=e.id \
                 JOIN tags t ON t.id=et.tag_id \
                 WHERE e.deleted_at IS NULL AND t.name=?1 \
                 ORDER BY e.written_at DESC, e.id DESC LIMIT ?2",
            )
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map(params![filter, limit], Entry::from_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    } else {
        let fav = i64::from(filter == "Favorit");
        let mut st = conn
            .prepare(
                "SELECT * FROM entries WHERE deleted_at IS NULL \
                 AND (?1=0 OR is_favorite=1) \
                 ORDER BY written_at DESC, id DESC LIMIT ?2",
            )
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map(params![fav, limit], Entry::from_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?
    };
    entries
        .into_iter()
        .map(|e| shape(conn, e))
        .collect::<Result<Vec<_>, _>>()
}

pub fn search(conn: &Connection, q: &str) -> Result<Vec<Value>, String> {
    let q = q.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    if probe_fts(conn) {
        let quoted = format!("\"{}\"", q.replace('"', "\"\""));
        let mut st = conn
            .prepare(
                "SELECT e.* FROM entries e JOIN entries_fts f ON f.rowid=e.id \
                 WHERE entries_fts MATCH ?1 AND e.deleted_at IS NULL \
                 ORDER BY e.written_at DESC LIMIT 200",
            )
            .map_err(|e| e.to_string())?;
        let rows = st.query_map(params![quoted], Entry::from_row);
        if let Ok(rows) = rows {
            let entries: Vec<Entry> = rows
                .filter_map(|r| r.ok())
                .collect();
            if !entries.is_empty() {
                return entries
                    .into_iter()
                    .map(|e| shape(conn, e))
                    .collect::<Result<Vec<_>, _>>();
            }
        }
    }
    let like = format!("%{}%", q.replace(['%', '_'], " "));
    let mut st = conn
        .prepare(
            "SELECT * FROM entries WHERE deleted_at IS NULL \
             AND (title LIKE ?1 OR body_text LIKE ?1) \
             ORDER BY written_at DESC LIMIT 200",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![like], Entry::from_row)
        .map_err(|e| e.to_string())?;
    let entries: Vec<Entry> = rows
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    entries
        .into_iter()
        .map(|e| shape(conn, e))
        .collect::<Result<Vec<_>, _>>()
}

fn word_count(text: &str) -> i64 {
    text.split_whitespace().count() as i64
}

fn str_field(d: &Map<String, Value>, key: &str) -> Option<String> {
    d.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn int_field(d: &Map<String, Value>, key: &str) -> Option<i64> {
    d.get(key).and_then(|v| v.as_i64())
}

pub fn upsert(conn: &Connection, d: &Map<String, Value>) -> Result<Option<Value>, String> {
    let now = now_ms();
    if let Some(id) = int_field(d, "id") {
        let old = match get_raw(conn, id)? {
            Some(e) => e,
            None => return Ok(None),
        };
        let new_json = str_field(d, "body_json").unwrap_or_else(|| old.body_json.clone());
        let new_text = str_field(d, "body_text").unwrap_or_else(|| old.body_text.clone());
        if new_json != old.body_json || new_text != old.body_text {
            conn.execute(
                "INSERT INTO entry_revisions(entry_id, body_json, created_at) VALUES(?1,?2,?3)",
                params![id, old.body_json, now],
            )
            .map_err(|e| e.to_string())?;
        }

        let mut sets: Vec<String> = Vec::new();
        let mut vals: Vec<SqlValue> = Vec::new();
        if let Some(v) = str_field(d, "title") {
            sets.push("title=?".into());
            vals.push(SqlValue::Text(v));
        }
        if d.contains_key("body_json") {
            sets.push("body_json=?".into());
            vals.push(SqlValue::Text(new_json));
        }
        if d.contains_key("body_text") {
            sets.push("body_text=?".into());
            vals.push(SqlValue::Text(new_text.clone()));
            sets.push("word_count=?".into());
            vals.push(SqlValue::Integer(word_count(&new_text)));
        }
        if let Some(v) = d.get("humor") {
            sets.push("humor=?".into());
            vals.push(match v.as_str() {
                Some(s) => SqlValue::Text(s.to_string()),
                None => SqlValue::Null,
            });
        }
        if let Some(v) = d.get("is_favorite") {
            sets.push("is_favorite=?".into());
            vals.push(SqlValue::Integer(i64::from(v.as_bool().unwrap_or(false) || v.as_i64() == Some(1))));
        }
        if let Some(v) = str_field(d, "status") {
            sets.push("status=?".into());
            vals.push(SqlValue::Text(v));
        }
        if let Some(v) = d.get("unseal_at") {
            sets.push("unseal_at=?".into());
            vals.push(match v.as_i64() {
                Some(n) => SqlValue::Integer(n),
                None => SqlValue::Null,
            });
        }
        if let Some(v) = int_field(d, "codex_id") {
            sets.push("codex_id=?".into());
            vals.push(SqlValue::Integer(v));
        }
        sets.push("updated_at=?".into());
        vals.push(SqlValue::Integer(now));
        vals.push(SqlValue::Integer(id));
        let sql = format!("UPDATE entries SET {} WHERE id=?", sets.join(","));
        conn.execute(&sql, params_from_iter(vals))
            .map_err(|e| e.to_string())?;

        if let Some(Value::Array(names)) = d.get("tags") {
            let names: Vec<String> = names
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            set_tags(conn, id, &names)?;
        }
        return get(conn, id);
    }

    let written_at = int_field(d, "written_at").unwrap_or(now);
    let body_text = str_field(d, "body_text").unwrap_or_default();
    let body_json = str_field(d, "body_json").unwrap_or_else(|| "{}".to_string());
    let is_fav = d
        .get("is_favorite")
        .map(|v| i64::from(v.as_bool().unwrap_or(false) || v.as_i64() == Some(1)))
        .unwrap_or(0);
    conn.execute(
        "INSERT INTO entries(codex_id,title,body_json,body_text,day,written_at,status,\
         unseal_at,humor,is_favorite,word_count,created_at,updated_at) \
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
        params![
            int_field(d, "codex_id").unwrap_or(1),
            str_field(d, "title").unwrap_or_default(),
            body_json,
            body_text,
            day_of(written_at),
            written_at,
            str_field(d, "status").unwrap_or_else(|| "draft".to_string()),
            int_field(d, "unseal_at"),
            str_field(d, "humor"),
            is_fav,
            word_count(&body_text),
            now,
            now
        ],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    if let Some(Value::Array(names)) = d.get("tags") {
        let names: Vec<String> = names
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        set_tags(conn, id, &names)?;
    }
    get(conn, id)
}

pub fn soft_delete(conn: &Connection, id: i64) -> Result<bool, String> {
    let n = conn
        .execute(
            "UPDATE entries SET deleted_at=?1, updated_at=?1 WHERE id=?2",
            params![now_ms(), id],
        )
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn restore(conn: &Connection, id: i64) -> Result<bool, String> {
    let n = conn
        .execute(
            "UPDATE entries SET deleted_at=NULL, updated_at=?1 WHERE id=?2",
            params![now_ms(), id],
        )
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn purge(conn: &Connection, id: i64) -> Result<bool, String> {
    let n = conn
        .execute("DELETE FROM entries WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn list_trash(conn: &Connection) -> Result<Vec<Value>, String> {
    let mut st = conn
        .prepare("SELECT * FROM entries WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], Entry::from_row)
        .map_err(|e| e.to_string())?;
    let entries: Vec<Entry> = rows
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    entries
        .into_iter()
        .map(|e| shape(conn, e))
        .collect::<Result<Vec<_>, _>>()
}

pub fn sealed_days(conn: &Connection, year: i32, month: u32) -> Result<Vec<i64>, String> {
    let prefix = format!("{:04}-{:02}-", year, month + 1);
    let mut st = conn
        .prepare(
            "SELECT DISTINCT day FROM entries WHERE deleted_at IS NULL \
             AND status='sealed' AND day LIKE ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![format!("{}%", prefix)], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for d in rows.flatten() {
        if let Some(part) = d.rsplit('-').next() {
            if let Ok(n) = part.parse::<i64>() {
                out.push(n);
            }
        }
    }
    out.sort_unstable();
    Ok(out)
}

pub fn chain(conn: &Connection) -> Result<i64, String> {
    let mut st = conn
        .prepare("SELECT DISTINCT day FROM entries WHERE deleted_at IS NULL")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let days: std::collections::HashSet<String> = rows.flatten().collect();
    let mut n = 0i64;
    let mut cur = Local::now().date_naive();
    loop {
        let key = cur.format("%Y-%m-%d").to_string();
        if !days.contains(&key) {
            break;
        }
        n += 1;
        cur -= Duration::days(1);
    }
    Ok(n)
}

pub fn stats(conn: &Connection) -> Result<Value, String> {
    let (total, words, days): (i64, i64, i64) = conn
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(word_count),0), COUNT(DISTINCT day) \
             FROM entries WHERE deleted_at IS NULL",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "total": total,
        "words": words,
        "days": days,
        "chain": chain(conn)?,
    }))
}

pub fn codices(conn: &Connection) -> Result<Vec<Value>, String> {
    let mut st = conn
        .prepare(
            "SELECT c.id, c.name, c.cover_style, c.created_at, \
             (SELECT COUNT(*) FROM entries e WHERE e.codex_id=c.id AND e.deleted_at IS NULL) \
             FROM codices c ORDER BY c.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "cover_style": r.get::<_, String>(2)?,
                "created_at": r.get::<_, i64>(3)?,
                "entries": r.get::<_, i64>(4)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn add_codex(conn: &Connection, name: &str) -> Result<i64, String> {
    let name = if name.trim().is_empty() {
        "Kodeks Baru"
    } else {
        name.trim()
    };
    conn.execute(
        "INSERT INTO codices(name, cover_style, created_at) VALUES(?1,'default',?2)",
        params![name, now_ms()],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

pub fn tags(conn: &Connection) -> Result<Vec<Value>, String> {
    let mut st = conn
        .prepare("SELECT id, name, emblem, color FROM tags ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "emblem": r.get::<_, Option<String>>(2)?,
                "color": r.get::<_, Option<String>>(3)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn all_settings(conn: &Connection) -> Result<Value, String> {
    let mut st = conn
        .prepare("SELECT key, value FROM settings")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;
    let mut out = Map::new();
    for row in rows.flatten() {
        let parsed = serde_json::from_str(&row.1).unwrap_or(Value::String(row.1));
        out.insert(row.0, parsed);
    }
    Ok(Value::Object(out))
}

pub fn set_setting(conn: &Connection, key: &str, value: &Value) -> Result<bool, String> {
    let text = serde_json::to_string(value).unwrap_or_else(|_| "null".to_string());
    conn.execute(
        "INSERT INTO settings(key, value) VALUES(?1,?2) \
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, text],
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        if probe_fts(&conn) {
            conn.execute_batch(FTS_SCHEMA).unwrap();
        }
        seed(&conn).unwrap();
        conn
    }

    #[test]
    fn seed_creates_codex_and_tags() {
        let c = mem();
        assert_eq!(codices(&c).unwrap().len(), 1);
        assert!(tags(&c).unwrap().len() >= 6);
    }

    #[test]
    fn upsert_then_partial_patch_keeps_body() {
        let c = mem();
        let mut d = Map::new();
        d.insert("title".into(), json!("Surat Hujan"));
        d.insert("body_text".into(), json!("Hari ini hujan sejak subuh"));
        d.insert("tags".into(), json!(["Mimpi"]));
        let row = upsert(&c, &d).unwrap().unwrap();
        let id = row["id"].as_i64().unwrap();
        assert_eq!(row["word_count"], json!(5));
        assert_eq!(row["tags"], json!(["Mimpi"]));

        let mut p = Map::new();
        p.insert("id".into(), json!(id));
        p.insert("is_favorite".into(), json!(1));
        let after = upsert(&c, &p).unwrap().unwrap();
        assert_eq!(after["is_favorite"], json!(1));
        assert_eq!(after["body_text"], json!("Hari ini hujan sejak subuh"));
        assert_eq!(after["title"], json!("Surat Hujan"));
    }

    #[test]
    fn search_finds_entry() {
        let c = mem();
        let mut d = Map::new();
        d.insert("title".into(), json!("Kronik"));
        d.insert("body_text".into(), json!("suara hujan di atap batu"));
        upsert(&c, &d).unwrap();
        assert_eq!(search(&c, "hujan").unwrap().len(), 1);
    }

    #[test]
    fn revision_recorded_on_body_change() {
        let c = mem();
        let mut d = Map::new();
        d.insert("title".into(), json!("v1"));
        d.insert("body_text".into(), json!("isi lama"));
        let id = upsert(&c, &d).unwrap().unwrap()["id"].as_i64().unwrap();
        let mut p = Map::new();
        p.insert("id".into(), json!(id));
        p.insert("body_text".into(), json!("isi baru"));
        upsert(&c, &p).unwrap();
        let n: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM entry_revisions WHERE entry_id=?1",
                params![id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn trash_flow() {
        let c = mem();
        let mut d = Map::new();
        d.insert("title".into(), json!("Draf"));
        let id = upsert(&c, &d).unwrap().unwrap()["id"].as_i64().unwrap();
        assert!(soft_delete(&c, id).unwrap());
        assert_eq!(list_trash(&c).unwrap().len(), 1);
        assert!(restore(&c, id).unwrap());
        assert_eq!(list_trash(&c).unwrap().len(), 0);
        assert!(purge(&c, id).unwrap());
        assert!(get(&c, id).unwrap().is_none());
    }

    #[test]
    fn settings_roundtrip() {
        let c = mem();
        set_setting(&c, "target", &json!(750)).unwrap();
        set_setting(&c, "tex", &json!(0.6)).unwrap();
        let s = all_settings(&c).unwrap();
        assert_eq!(s["target"], json!(750));
        assert_eq!(s["tex"], json!(0.6));
    }
}
