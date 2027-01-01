use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::categories::{all_categories, build_ctx, home_dir};
use crate::cleaner::{self, Snapshot};
use crate::fsutil::to_unix;
use crate::history::history_dir;
use crate::safety::running_bundle_ids;
use crate::details::{self, BatteryDetail, DiskBreakdown, DiskDetail, MemoryDetail, NetworkDetail, SpeedResult, WifiInfo};
use crate::stats::StatsState;
use crate::types::{CategoryResult, CleanResult, DiskUsage, ScanProgress, ScanResult, Selection, SystemStats};

#[derive(Default)]
pub struct AppState {
    pub snapshot: Mutex<Option<Snapshot>>,
    pub last_scan: Mutex<Option<ScanResult>>,
    pub scanning: AtomicBool,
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

pub fn store(state: &AppState, scan: ScanResult) {
    *state.snapshot.lock().unwrap() = Some(Snapshot::from_scan(&scan));
    *state.last_scan.lock().unwrap() = Some(scan);
}

/// 카테고리 병렬 스캔. large_files 는 나머지가 끝난 뒤 (skip_large 면 생략)
pub fn scan_core(app: &AppHandle, skip_large: bool) -> ScanResult {
    let state = app.state::<AppState>();
    state.scanning.store(true, Ordering::SeqCst);
    let ctx = build_ctx(home_dir());
    let cats = all_categories();
    let (fast, slow): (Vec<_>, Vec<_>) = cats.iter().partition(|c| c.id() != "large_files");
    let groups = if skip_large { vec![fast] } else { vec![fast, slow] };
    let mut results: Vec<CategoryResult> = Vec::new();
    for group in groups {
        let scanned: Vec<CategoryResult> = std::thread::scope(|s| {
            let handles: Vec<_> = group
                .iter()
                .map(|c| {
                    let ctx = &ctx;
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
    state.scanning.store(false, Ordering::SeqCst);
    ScanResult { scanned_at: to_unix(std::time::SystemTime::now()), categories: results }
}

#[tauri::command]
pub async fn scan_all(app: AppHandle, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let scan = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        move || scan_core(&app, false)
    })
    .await
    .map_err(|e| e.to_string())?;
    store(&state, scan.clone());
    Ok(scan)
}

/// large_files 제외 빠른 스캔. 트레이·백그라운드용
#[tauri::command]
pub async fn scan_quick(app: AppHandle, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let scan = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        move || scan_core(&app, true)
    })
    .await
    .map_err(|e| e.to_string())?;
    store(&state, scan.clone());
    Ok(scan)
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct TraySummary {
    pub scanned_at: Option<i64>,
    pub a_bytes: u64,
    pub trash_bytes: u64,
    pub cleanable_bytes: u64,
    pub permission_denied: u32,
    pub scanning: bool,
}

#[tauri::command]
pub fn tray_summary(state: State<'_, AppState>) -> TraySummary {
    let scanning = state.scanning.load(Ordering::SeqCst);
    let guard = state.last_scan.lock().unwrap();
    let Some(scan) = guard.as_ref() else {
        return TraySummary { scanning, ..Default::default() };
    };
    let mut s = TraySummary { scanned_at: Some(scan.scanned_at), scanning, ..Default::default() };
    for c in &scan.categories {
        s.permission_denied += c.permission_denied;
        if c.grade == crate::types::Grade::A {
            s.a_bytes += c.total_bytes;
        }
        if c.id == "trash" {
            s.trash_bytes = c.total_bytes;
        }
    }
    s.cleanable_bytes = s.a_bytes;
    s
}

#[tauri::command]
pub fn system_stats(stats: State<'_, StatsState>) -> SystemStats {
    stats.collect(&home_dir())
}

#[derive(Default)]
pub struct DetailsCache {
    pub disk: Mutex<Option<DiskBreakdown>>,
    pub disk_computing: AtomicBool,
    pub wifi: Mutex<Option<(std::time::Instant, Option<WifiInfo>)>>,
    pub wifi_loading: AtomicBool,
}

const DISK_TTL_SECS: i64 = 3600;
const WIFI_TTL: std::time::Duration = std::time::Duration::from_secs(60);

#[tauri::command]
pub async fn memory_detail() -> Result<MemoryDetail, String> {
    tauri::async_runtime::spawn_blocking(details::memory_detail).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn battery_detail() -> Result<BatteryDetail, String> {
    tauri::async_runtime::spawn_blocking(details::battery_detail).await.map_err(|e| e.to_string())
}

/// 분류 계산은 백그라운드. 계산 중이면 이전 값 또는 None 과 computing=true
pub fn ensure_disk_breakdown(app: &AppHandle) {
    let cache = app.state::<DetailsCache>();
    let now = to_unix(std::time::SystemTime::now());
    let stale = cache.disk.lock().unwrap().as_ref().map(|d| now - d.computed_at > DISK_TTL_SECS).unwrap_or(true);
    if !stale || cache.disk_computing.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let home = home_dir();
        let du = crate::disk::disk_usage(&home);
        let (mut d, mut seen) = details::compute_disk_breakdown(&home, du.total, du.free);
        let cache = app.state::<DetailsCache>();
        let had_parts = cache.disk.lock().unwrap().as_ref().map(|p| p.other_parts.clone());
        // 이전 세부값 유지한 채 종류별 결과 먼저 반영
        if let Some(prev) = had_parts {
            d.other_parts = prev;
        }
        *cache.disk.lock().unwrap() = Some(d.clone());
        d.other_parts = details::compute_other_parts(&home, d.other, &mut seen);
        *cache.disk.lock().unwrap() = Some(d);
        cache.disk_computing.store(false, Ordering::SeqCst);
    });
}

#[tauri::command]
pub async fn disk_detail(app: AppHandle) -> Result<DiskDetail, String> {
    ensure_disk_breakdown(&app);
    let trash_bytes = {
        let st = app.state::<AppState>();
        let g = st.last_scan.lock().unwrap();
        g.as_ref().and_then(|s| s.categories.iter().find(|c| c.id == "trash").map(|c| c.total_bytes))
    };
    let (breakdown, computing) = {
        let cache = app.state::<DetailsCache>();
        let d = cache.disk.lock().unwrap().clone();
        (d, cache.disk_computing.load(Ordering::SeqCst))
    };
    tauri::async_runtime::spawn_blocking(move || {
        let du = crate::disk::disk_usage(&home_dir());
        let smart_ok = std::process::Command::new("diskutil")
            .args(["info", "/"])
            .output()
            .ok()
            .and_then(|o| details::parse_smart(&String::from_utf8_lossy(&o.stdout)));
        DiskDetail {
            total: du.total,
            free: du.free,
            breakdown,
            computing,
            smart_ok,
            temperature_c: details::pick_temp(&details::read_temps(), "NAND"),
            trash_bytes,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn network_detail(app: AppHandle, stats: State<'_, StatsState>) -> NetworkDetail {
    let s = stats.collect(&home_dir());
    let (rx_total, tx_total) = stats.totals();
    let history = stats.history.lock().unwrap().samples.clone();
    let cache = app.state::<DetailsCache>();
    let cached = cache.wifi.lock().unwrap().clone();
    let fresh = cached.as_ref().map(|(at, _)| at.elapsed() < WIFI_TTL).unwrap_or(false);
    if !fresh && !cache.wifi_loading.swap(true, Ordering::SeqCst) {
        let app = app.clone();
        std::thread::spawn(move || {
            let w = details::wifi_info();
            let cache = app.state::<DetailsCache>();
            *cache.wifi.lock().unwrap() = Some((std::time::Instant::now(), w));
            cache.wifi_loading.store(false, Ordering::SeqCst);
        });
    }
    NetworkDetail {
        rx_total,
        tx_total,
        up_bps: s.net_up_bps,
        down_bps: s.net_down_bps,
        history,
        wifi: cached.and_then(|(_, w)| w),
    }
}

#[tauri::command]
pub async fn speed_test() -> Result<SpeedResult, String> {
    tauri::async_runtime::spawn_blocking(details::speed_test).await.map_err(|e| e.to_string())?
}

#[derive(serde::Serialize)]
pub struct RunningApp {
    pub bundle: String,
    pub name: String,
}

/// bundles 중 지금 실행 중인 앱
#[tauri::command]
pub async fn running_among(bundles: Vec<String>) -> Result<Vec<RunningApp>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let running = crate::safety::running_apps();
        let mut out: Vec<RunningApp> = Vec::new();
        for b in bundles {
            if out.iter().any(|r| r.bundle == b) {
                continue;
            }
            if let Some(name) = running.get(&b) {
                out.push(RunningApp { bundle: b, name: name.clone() });
            }
        }
        out
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn quit_app_bundle(bundle_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || details::quit_app(&bundle_id)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn tray_set_expanded(app: AppHandle, expanded: bool) {
    crate::tray::set_expanded(&app, expanded);
}

#[tauri::command]
pub fn tray_set_height(app: AppHandle, height: f64, collapsed: f64) {
    crate::tray::set_height(&app, height, collapsed);
}

#[derive(Default)]
pub struct AppsState {
    pub apps: Mutex<Option<Vec<crate::apps::AppInfo>>>,
    pub computing: AtomicBool,
    pub progress: Mutex<(usize, usize)>,
    pub related: Mutex<std::collections::HashMap<String, Vec<crate::apps::RelatedFile>>>,
}

#[derive(Serialize, Clone)]
pub struct AppsList {
    pub apps: Vec<crate::apps::AppInfo>,
    pub computing: bool,
    pub done: usize,
    pub total: usize,
}

fn start_apps_scan(app: &AppHandle) {
    let st = app.state::<AppsState>();
    if st.computing.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let list = crate::apps::collect_apps(&home_dir(), &mut |d, t| {
            *app.state::<AppsState>().progress.lock().unwrap() = (d, t);
            let _ = app.emit("apps:progress", (d, t));
        });
        let st = app.state::<AppsState>();
        *st.apps.lock().unwrap() = Some(list);
        st.related.lock().unwrap().clear();
        st.computing.store(false, Ordering::SeqCst);
        let _ = app.emit("apps:done", ());
    });
}

#[tauri::command]
pub fn apps_list(app: AppHandle, refresh: bool) -> AppsList {
    let st = app.state::<AppsState>();
    if refresh || st.apps.lock().unwrap().is_none() {
        start_apps_scan(&app);
    }
    let (done, total) = *st.progress.lock().unwrap();
    AppsList {
        apps: st.apps.lock().unwrap().clone().unwrap_or_default().into_iter().filter(|a| !a.component).collect(),
        computing: st.computing.load(Ordering::SeqCst),
        done,
        total,
    }
}

#[tauri::command]
pub async fn app_related(app: AppHandle, path: String) -> Result<Vec<crate::apps::RelatedFile>, String> {
    let (info, shared) = {
        let st = app.state::<AppsState>();
        let g = st.apps.lock().unwrap();
        let list = g.as_ref().ok_or("앱 목록이 아직 없음")?;
        let info = list.iter().find(|a| a.path == path).cloned().ok_or("목록에 없는 앱")?;
        let shared = crate::apps::team_shared(list, &info);
        (info, shared)
    };
    let files = tauri::async_runtime::spawn_blocking(move || {
        let names: Vec<&str> = info.alt_names.iter().map(String::as_str).collect();
        let mut out: Vec<crate::apps::RelatedFile> = Vec::new();
        for id in crate::apps::bundle_ids(&info) {
            for f in crate::apps::related_files(&home_dir(), &id, &names, info.team_id.as_deref(), shared) {
                if !out.iter().any(|o| o.path == f.path) {
                    out.push(f);
                }
            }
        }
        out
    })
    .await
    .map_err(|e| e.to_string())?;
    app.state::<AppsState>().related.lock().unwrap().insert(path, files.clone());
    Ok(files)
}

#[tauri::command]
pub async fn uninstall_app(app: AppHandle, path: String, files: Vec<String>) -> Result<crate::apps::UninstallResult, String> {
    let (info, chosen) = {
        let st = app.state::<AppsState>();
        let apps_g = st.apps.lock().unwrap();
        let list = apps_g.as_ref().ok_or("앱 목록이 아직 없음")?;
        let rel_g = st.related.lock().unwrap();
        let related = rel_g.get(&path).cloned().unwrap_or_default();
        let app_paths: Vec<String> = list.iter().map(|a| a.path.clone()).collect();
        let rel_paths: Vec<String> = related.iter().map(|f| f.path.clone()).collect();
        let sys_paths: Vec<String> = related.iter().filter(|f| f.system).map(|f| f.path.clone()).collect();
        crate::apps::validate_uninstall_files(&app_paths, &rel_paths, &sys_paths, &path, &files)?;
        let info = list.iter().find(|a| a.path == path).cloned().unwrap();
        let chosen: Vec<_> = related.into_iter().filter(|f| files.contains(&f.path)).collect();
        (info, chosen)
    };
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let r = tauri::async_runtime::spawn_blocking(move || crate::apps::uninstall(&info, &chosen, &data_dir))
        .await
        .map_err(|e| e.to_string())?;
    if r.app_removed {
        let st = app.state::<AppsState>();
        if let Some(list) = st.apps.lock().unwrap().as_mut() {
            list.retain(|a| a.path != path);
        }
        st.related.lock().unwrap().remove(&path);
    }
    Ok(r)
}

/// 묶음 앱의 언인스톨러 실행. 목록에 있는 묶음의 언인스톨러만 허용
#[tauri::command]
pub fn run_uninstaller(app: AppHandle, path: String) -> Result<(), String> {
    let uninstaller = {
        let st = app.state::<AppsState>();
        let g = st.apps.lock().unwrap();
        let list = g.as_ref().ok_or("앱 목록이 아직 없음")?;
        list.iter().find(|a| a.path == path).and_then(|a| a.uninstaller.clone()).ok_or("언인스톨러 없음")?
    };
    app.opener().open_path(uninstaller, None::<&str>).map_err(|e| e.to_string())
}

/// 권한 부족으로 실패한 앱을 Finder 로 휴지통 이동 (관리자 암호 창)
#[tauri::command]
pub async fn uninstall_app_with_finder(app: AppHandle, path: String) -> Result<(), String> {
    {
        let st = app.state::<AppsState>();
        let g = st.apps.lock().unwrap();
        if !g.as_ref().map(|l| l.iter().any(|a| a.path == path)).unwrap_or(false) {
            return Err("목록에 없는 앱".into());
        }
    }
    let p = path.clone();
    tauri::async_runtime::spawn_blocking(move || crate::apps::trash_with_finder(&p)).await.map_err(|e| e.to_string())??;
    let st = app.state::<AppsState>();
    if let Some(list) = st.apps.lock().unwrap().as_mut() {
        list.retain(|a| a.path != path);
    }
    Ok(())
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) {
    crate::tray::show_main(&app);
}

#[tauri::command]
pub fn hide_tray_window(app: AppHandle) {
    if let Some(w) = app.get_webview_window(crate::tray::TRAY_WINDOW) {
        let _ = w.hide();
    }
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn autostart_get(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn autostart_set(app: AppHandle, enabled: bool) -> Result<(), String> {
    let m = app.autolaunch();
    if enabled { m.enable() } else { m.disable() }.map_err(|e| e.to_string())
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

/// 전체 디스크 접근 권한 반영용 재실행
#[tauri::command]
pub fn relaunch_app(app: AppHandle) {
    app.restart();
}
