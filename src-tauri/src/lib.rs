//! Tauri shell: stores the app data on the device and hands CSV exports to
//! Android (share sheet or the public Downloads folder).

mod share;

use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager, Runtime};

const DATA_FILE: &str = "data.json";
const BACKUP_FILE: &str = "data.json.bak";

fn data_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Saved app data (JSON), or `None` on first start.
#[tauri::command]
fn load_data<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    let dir = data_dir(&app)?;
    for name in [DATA_FILE, BACKUP_FILE] {
        if let Ok(s) = fs::read_to_string(dir.join(name)) {
            if !s.trim().is_empty() {
                return Ok(Some(s));
            }
        }
    }
    Ok(None)
}

/// Write the data atomically and keep the previous version as a backup.
#[tauri::command]
fn save_data<R: Runtime>(app: AppHandle<R>, json: String) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| format!("refusing to save invalid JSON: {e}"))?;
    let dir = data_dir(&app)?;
    let file = dir.join(DATA_FILE);
    let tmp = dir.join("data.json.tmp");
    fs::write(&tmp, json.as_bytes()).map_err(|e| e.to_string())?;
    if file.exists() {
        let _ = fs::copy(&file, dir.join(BACKUP_FILE));
    }
    fs::rename(&tmp, &file).map_err(|e| e.to_string())
}

/// Only plain file names: no paths, no surprises.
fn safe_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).collect();
    if n.is_empty() || n.starts_with('.') { "export.csv".into() } else { n }
}

/// Open the system share sheet with the CSV attached (e-mail, Drive, …).
#[tauri::command]
fn share_csv<R: Runtime>(app: AppHandle<R>, file_name: String, contents: String) -> Result<String, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("exports");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(safe_name(&file_name));
    fs::write(&path, contents.as_bytes()).map_err(|e| e.to_string())?;
    share::share_file(&app, &path, "text/csv")
}

/// Save the CSV into the public Downloads folder.
#[tauri::command]
fn save_csv<R: Runtime>(app: AppHandle<R>, file_name: String, contents: String) -> Result<String, String> {
    share::save_to_downloads(&app, &safe_name(&file_name), &contents, "text/csv")
}

/// Back button on the home screen.
#[tauri::command]
fn exit_app<R: Runtime>(app: AppHandle<R>) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(share::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(tauri_plugin_log::Builder::default().level(log::LevelFilter::Info).build())?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load_data, save_data, share_csv, save_csv, exit_app])
        .run(tauri::generate_context!())
        .expect("error while running the 7 Wonders Assistant");
}
