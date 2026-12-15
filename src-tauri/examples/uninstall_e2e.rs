//! 가짜 앱으로 삭제 흐름 끝까지 점검. 인자: <앱 폴더> <가짜 home>
use maccrumbs_lib::apps::*;
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (apps_dir, home) = (Path::new(&args[1]), Path::new(&args[2]));
    let path = find_apps(apps_dir, 2).into_iter().next().expect("app");
    let m = read_bundle(&path).unwrap();
    let info = AppInfo { path: path.to_string_lossy().into(), name: m.name.clone(), alt_names: m.alt_names.clone(), bundle_id: m.bundle_id.clone(),
        version: None, bytes: 1, last_used: None, app_store: false, vendor: None, team_id: None, sign: SignState::Unsigned,
        needs_admin: !can_move(&path), running: false, icon: None };
    let names: Vec<&str> = info.alt_names.iter().map(String::as_str).collect();
    let rel = related_files(home, &info.bundle_id, &names, None, false);
    println!("related {:?}", rel.iter().map(|r| r.path.rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>());
    let r = uninstall(&info, &rel, &home.join("appdata"));
    println!("removed={} trashed={} failed={:?} admin={}", r.app_removed, r.trashed_bytes, r.failed, r.needs_admin);
    println!("exists after: app={} cache={} pref={}", path.exists(), home.join("Library/Caches/com.maccrumbs.dummy").exists(), home.join("Library/Preferences/com.maccrumbs.dummy.plist").exists());
}
