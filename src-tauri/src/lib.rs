mod capture;
mod clip;
mod hotkeys;
mod store;

use tauri::{Manager, State};

use clip::Clip;
use store::Store;

/// Most recent clips, newest first.
#[tauri::command]
fn recent_clips(store: State<Store>, limit: Option<u32>) -> Result<Vec<Clip>, String> {
    store.recent(limit.unwrap_or(200)).map_err(|e| e.to_string())
}

/// Puts a saved clip back on the clipboard.
#[tauri::command]
fn copy_clip(store: State<Store>, id: i64) -> Result<(), String> {
    let clip = store
        .get(id)
        .map_err(|e| e.to_string())?
        .ok_or("clip not found")?;
    if capture::write_text(&clip.text) {
        Ok(())
    } else {
        Err("could not write to the clipboard".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(hotkeys::plugin())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            app.manage(Store::open(&data_dir.join("clips.db"))?);

            hotkeys::register(app.handle())?;
            capture::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![recent_clips, copy_clip])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
