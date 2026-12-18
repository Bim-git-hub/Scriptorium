#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod db;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

/// Mode portabel: folder `data/` di samping exe bila ada `portable.flag`.
fn portable_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("PORTABLE_EXECUTABLE_DIR") {
        let p = PathBuf::from(d);
        if p.join("portable.flag").exists() {
            return Some(p);
        }
    }
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    if dir.join("portable.flag").exists() {
        Some(dir)
    } else {
        None
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = match portable_dir() {
                Some(d) => d.join("data"),
                None => app.path().app_data_dir()?,
            };
            let conn = db::open(&dir.join("scriptorium.db"))?;
            app.manage(Mutex::new(conn));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![api::api])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Scriptorium");
}
