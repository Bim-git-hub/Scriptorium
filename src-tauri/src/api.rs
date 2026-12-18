//! Dispatcher tunggal untuk semua kanal IPC (`window.api.*` di renderer).

use crate::db;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub fn api(
    state: State<'_, Mutex<Connection>>,
    channel: String,
    args: Vec<Value>,
) -> Result<Value, String> {
    let conn = state.lock().map_err(|_| "basis data terkunci".to_string())?;
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);
    match channel.as_str() {
        "app:info" => Ok(json!({
            "name": "Scriptorium",
            "version": env!("CARGO_PKG_VERSION"),
            "runtime": "rust",
            "fts": true
        })),
        "entries:list" => {
            let o = arg(0);
            let filter = o
                .get("filter")
                .and_then(|v| v.as_str())
                .unwrap_or("Semua");
            let limit = o.get("limit").and_then(|v| v.as_i64()).unwrap_or(200);
            Ok(json!(db::list(&conn, filter, limit)?))
        }
        "entries:search" => {
            let q = arg(0);
            Ok(json!(db::search(&conn, q.as_str().unwrap_or(""))?))
        }
        "entries:upsert" => {
            let o = arg(0);
            let d = o.as_object().ok_or("argumen tidak valid")?;
            Ok(db::upsert(&conn, d)?.unwrap_or(Value::Null))
        }
        "entries:restore" => {
            let id = arg(0).as_i64().ok_or("id tidak valid")?;
            Ok(json!(db::restore(&conn, id)?))
        }
        "entries:purge" => {
            let id = arg(0).as_i64().ok_or("id tidak valid")?;
            Ok(json!(db::purge(&conn, id)?))
        }
        "entries:trash" => Ok(json!(db::list_trash(&conn)?)),
        "entries:sealedDays" => {
            let y = arg(0).as_i64().ok_or("tahun tidak valid")? as i32;
            let m = arg(1).as_i64().ok_or("bulan tidak valid")? as u32;
            Ok(json!(db::sealed_days(&conn, y, m)?))
        }
        "codices:list" => Ok(json!(db::codices(&conn)?)),
        "codices:add" => {
            let name = arg(0);
            let id = db::add_codex(&conn, name.as_str().unwrap_or(""))?;
            Ok(json!({ "id": id }))
        }
        "settings:getAll" => db::all_settings(&conn),
        "settings:set" => {
            let k = arg(0).as_str().ok_or("kunci tidak valid")?.to_string();
            let v = arg(1);
            Ok(json!(db::set_setting(&conn, &k, &v)?))
        }
        "stats:get" => db::stats(&conn),
        other => Err(format!("kanal tidak dikenal: {}", other)),
    }
}
