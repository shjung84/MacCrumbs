use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::categories::{all_categories, build_ctx, home_dir};
use crate::cleaner::{self, Snapshot};
use crate::fsutil::to_unix;
use crate::history::history_dir;
use crate::safety::running_bundle_ids;
use crate::types::{CategoryResult, CleanResult, DiskUsage, ScanProgress, ScanResult, Selection};

#[derive(Default)]
pub struct AppState {
    pub snapshot: Mutex<Option<Snapshot>>,
    pub last_scan: Mutex<Option<ScanResult>>,
}

fn emit_progress(app: &AppHandle, category: &str, status: &str, r: Option<&CategoryResult>) {
    let _ = app.emit(
        "scan:progress",
        ScanProgress {
            category: category.to_string(),
            status: status.to_string(),
            bytes: r.map(|r| r.total_bytes).unwrap_or(0),
            count: r.map(|r| r.items.len() as u32).unwrap_or(0),
        },
    );
}

fn store(state: &AppState, scan: ScanResult) {
    *state.snapshot.lock().unwrap() = Some(Snapshot::from_scan(&scan));
    *state.last_scan.lock().unwrap() = Some(scan);
}

/// 카테고리 병렬 스캔. large_files 는 나머지가 끝난 뒤
#[tauri::command]
pub async fn scan_all(app: AppHandle, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let scan = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        move || {
            let ctx = build_ctx(home_dir());
            let cats = all_categories();
            let (fast, slow): (Vec<_>, Vec<_>) = cats.iter().partition(|c| c.id() != "large_files");
            let mut results: Vec<CategoryResult> = Vec::new();
            for group in [fast, slow] {
                let scanned: Vec<CategoryResult> = std::thread::scope(|s| {
                    let handles: Vec<_> = group
                        .iter()
                        .map(|c| {
                            let ctx = &ctx;
                            let app = &app;
                            s.spawn(move || {
                                emit_progress(app, c.id(), "running", None);
                                let r = c.scan(ctx);
                                emit_progress(app, c.id(), "done", Some(&r));
                                r
                            })
                        })
                        .collect();
                    handles.into_iter().map(|h| h.join().expect("scan thread")).collect()
                });
                results.extend(scanned);
            }
            // 스펙 순서 유지
            let order: Vec<&str> = all_categories().iter().map(|c| c.id()).collect();
            results.sort_by_key(|r| order.iter().position(|id| *id == r.id).unwrap_or(usize::MAX));
            ScanResult { scanned_at: to_unix(std::time::SystemTime::now()), categories: results }
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    store(&state, scan.clone());
    Ok(scan)
}

#[tauri::command]
pub fn scan_category(id: String, state: State<'_, AppState>) -> Result<CategoryResult, String> {
    let ctx = build_ctx(home_dir());
    let cats = all_categories();
    let cat = cats.iter().find(|c| c.id() == id).ok_or_else(|| format!("unknown category: {id}"))?;
    let r = cat.scan(&ctx);
    let mut guard = state.last_scan.lock().unwrap();
    let scan = guard.as_mut().ok_or("no scan yet")?;
    if let Some(slot) = scan.categories.iter_mut().find(|c| c.id == id) {
        *slot = r.clone();
    }
    *state.snapshot.lock().unwrap() = Some(Snapshot::from_scan(scan));
    Ok(r)
}

#[tauri::command]
pub async fn clean(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Vec<Selection>,
) -> Result<CleanResult, String> {
    let snap = state.snapshot.lock().unwrap().clone().ok_or("no scan yet")?;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let running = running_bundle_ids();
        cleaner::clean(&snap, &selection, &data_dir, &running, &mut |p| {
            let _ = app.emit("clean:progress", p);
        })
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn disk_usage_cmd() -> DiskUsage {
    crate::disk::disk_usage(&home_dir())
}

#[tauri::command]
pub fn reveal_in_finder(app: AppHandle, path: String) -> Result<(), String> {
    app.opener().reveal_item_in_dir(path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_history_folder(app: AppHandle) -> Result<(), String> {
    let dir = history_dir(&app.path().app_data_dir().map_err(|e| e.to_string())?);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_full_disk_access_settings(app: AppHandle) -> Result<(), String> {
    app.opener()
        .open_url("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles", None::<&str>)
        .map_err(|e| e.to_string())
}
