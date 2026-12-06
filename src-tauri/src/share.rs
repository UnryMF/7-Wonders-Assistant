//! Native file hand-off. On Android this talks to `SharePlugin.kt`; on the
//! desktop (used only for development) files go to the Downloads folder.

use std::path::Path;

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Runtime};

#[cfg(target_os = "android")]
mod mobile {
    use serde::{Deserialize, Serialize};
    use tauri::plugin::PluginHandle;
    use tauri::Runtime;

    pub struct Share<R: Runtime>(pub PluginHandle<R>);

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ShareArgs {
        pub path: String,
        pub mime: String,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SaveArgs {
        pub file_name: String,
        pub contents: String,
        pub mime: String,
    }

    #[derive(Deserialize)]
    pub struct Saved {
        pub location: String,
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("wonders-share")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle = _api.register_android_plugin("com.unrymf.wonders", "SharePlugin")?;
                _app.manage(mobile::Share(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
pub fn share_file<R: Runtime>(app: &AppHandle<R>, path: &Path, mime: &str) -> Result<String, String> {
    use tauri::Manager;
    let share = app.state::<mobile::Share<R>>();
    share
        .0
        .run_mobile_plugin::<serde_json::Value>(
            "shareFile",
            mobile::ShareArgs { path: path.to_string_lossy().into_owned(), mime: mime.into() },
        )
        .map_err(|e| e.to_string())?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

#[cfg(target_os = "android")]
pub fn save_to_downloads<R: Runtime>(app: &AppHandle<R>, file_name: &str, contents: &str, mime: &str) -> Result<String, String> {
    use tauri::Manager;
    let share = app.state::<mobile::Share<R>>();
    let saved: mobile::Saved = share
        .0
        .run_mobile_plugin(
            "saveToDownloads",
            mobile::SaveArgs { file_name: file_name.into(), contents: contents.into(), mime: mime.into() },
        )
        .map_err(|e| e.to_string())?;
    Ok(saved.location)
}

#[cfg(not(target_os = "android"))]
pub fn share_file<R: Runtime>(app: &AppHandle<R>, path: &Path, _mime: &str) -> Result<String, String> {
    // No share sheet on the desktop: put a copy in Downloads instead.
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "export.csv".into());
    let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    save_to_downloads(app, &name, &contents, "text/csv")
}

#[cfg(not(target_os = "android"))]
pub fn save_to_downloads<R: Runtime>(app: &AppHandle<R>, file_name: &str, contents: &str, _mime: &str) -> Result<String, String> {
    use tauri::Manager;
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = dir.join(file_name);
    std::fs::write(&path, contents.as_bytes()).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}
