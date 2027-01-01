pub mod apps;
pub mod categories;
pub mod cleaner;
pub mod commands;
pub mod details;
pub mod disk;
pub mod fsutil;
pub mod history;
pub mod safety;
pub mod stats;
pub mod tray;
pub mod types;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(AppState::default())
        .manage(stats::StatsState::new())
        .manage(DetailsCache::default())
        .manage(AppsState::default())
        .setup(|app| {
            tray::setup(app.handle())?;
            ensure_disk_breakdown(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan_all,
            scan_quick,
            scan_category,
            clean,
            disk_usage_cmd,
            reveal_in_finder,
            open_history_folder,
            open_full_disk_access_settings,
            relaunch_app,
            run_uninstaller,
            tray_summary,
            system_stats,
            show_main_window,
            hide_tray_window,
            quit_app,
            autostart_get,
            autostart_set,
            memory_detail,
            battery_detail,
            disk_detail,
            network_detail,
            speed_test,
            quit_app_bundle,
            running_among,
            tray_set_expanded,
            tray_set_height,
            apps_list,
            app_related,
            uninstall_app,
            uninstall_app_with_finder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
