pub mod categories;
pub mod cleaner;
pub mod commands;
pub mod disk;
pub mod fsutil;
pub mod history;
pub mod safety;
pub mod types;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            scan_all,
            scan_category,
            clean,
            disk_usage_cmd,
            reveal_in_finder,
            open_history_folder,
            open_full_disk_access_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
