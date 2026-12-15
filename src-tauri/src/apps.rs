use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SignState {
    Signed,
    AdHoc,
    Unsigned,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignInfo {
    pub vendor: Option<String>,
    pub team_id: Option<String>,
    pub state: SignState,
}

/// `codesign -dv --verbose=2` 의 stderr 파싱
pub fn parse_codesign(text: &str, bundle_id: &str) -> SignInfo {
    if text.contains("not signed at all") {
        return SignInfo { vendor: None, team_id: None, state: SignState::Unsigned };
    }
    let mut vendor = None;
    let mut apple = false;
    let mut team_id = None;
    let mut adhoc = false;
    for line in text.lines() {
        if let Some(a) = line.strip_prefix("Authority=") {
            if vendor.is_none() {
                if let Some(rest) = a.strip_prefix("Developer ID Application: ") {
                    let name = rest.rsplit_once(" (").map(|(n, _)| n).unwrap_or(rest);
                    vendor = Some(name.trim().to_string());
                }
            }
            if a == "Software Signing" || a.starts_with("Apple Mac OS Application Signing") {
                apple = true;
            }
        } else if let Some(t) = line.strip_prefix("TeamIdentifier=") {
            if t != "not set" && !t.is_empty() {
                team_id = Some(t.trim().to_string());
            }
        } else if line.trim() == "Signature=adhoc" {
            adhoc = true;
        }
    }
    if vendor.is_none() && apple && bundle_id.starts_with("com.apple.") {
        vendor = Some("Apple".into());
    }
    let state = if adhoc { SignState::AdHoc } else { SignState::Signed };
    SignInfo { vendor, team_id, state }
}

/// `mdls -raw -name kMDItemLastUsedDate a b c` 출력(\0 구분) → unix 초
pub fn parse_mdls_dates(out: &str, n: usize) -> Vec<Option<i64>> {
    let mut v: Vec<Option<i64>> = out
        .split('\0')
        .map(|s| chrono::DateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M:%S %z").ok().map(|d| d.timestamp()))
        .collect();
    if v.len() != n {
        v = vec![None; n];
    }
    v
}

pub fn is_unused(last_used: Option<i64>, now: i64, days: i64) -> bool {
    match last_used {
        None => true,
        Some(t) => now - t > days * 86_400,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// 끝이 `*` 면 접두사 매칭
    pub pattern: String,
    /// 시스템 영역 (표시만)
    pub system: bool,
}

/// 앱 관련 파일 후보 경로. 실제 존재 확인은 related_files
/// 여러 앱이 같이 쓰는 회사 폴더명이라 이름 매칭에서 제외
const GENERIC_NAMES: &[&str] = &["Google", "Microsoft", "Adobe", "Apple", "Mozilla", "JetBrains", "Electron", "Helper", "Update", "Updater"];

pub fn related_candidates(home: &Path, bundle_id: &str, names: &[&str], team_id: Option<&str>, team_shared: bool) -> Vec<Candidate> {
    let lib = home.join("Library");
    let l = |rel: String| Candidate { pattern: lib.join(rel).to_string_lossy().into_owned(), system: false };
    let sys = |p: String| Candidate { pattern: p, system: true };
    let mut v = vec![
        l(format!("Containers/{bundle_id}")),
        l(format!("Application Support/{bundle_id}")),
        l(format!("Caches/{bundle_id}")),
        l(format!("Preferences/{bundle_id}.plist")),
        l(format!("Preferences/{bundle_id}.*")),
        l(format!("Saved Application State/{bundle_id}.savedState")),
        l(format!("HTTPStorages/{bundle_id}")),
        l(format!("HTTPStorages/{bundle_id}.binarycookies")),
        l(format!("WebKit/{bundle_id}")),
        l(format!("Logs/{bundle_id}")),
        l(format!("LaunchAgents/{bundle_id}*")),
        l(format!("Application Scripts/{bundle_id}")),
        l(format!("Cookies/{bundle_id}.binarycookies")),
        sys(format!("/Library/LaunchDaemons/{bundle_id}*")),
        sys(format!("/Library/LaunchAgents/{bundle_id}*")),
        sys(format!("/Library/PrivilegedHelperTools/{bundle_id}*")),
    ];
    for name in names.iter().filter(|n| n.chars().count() >= 3 && !GENERIC_NAMES.contains(n)) {
        v.push(l(format!("Application Support/{name}")));
        v.push(l(format!("Caches/{name}")));
        v.push(l(format!("Logs/{name}")));
        v.push(sys(format!("/Library/Application Support/{name}")));
    }
    if let Some(t) = team_id {
        if !team_shared {
            v.push(l(format!("Group Containers/{t}.*")));
        }
    }
    v
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct RelatedFile {
    pub path: String,
    pub bytes: u64,
    pub system: bool,
}

/// 후보 패턴을 실제 경로로 펼침. 링크·블랙리스트 제외, 중복 제거
pub fn related_files(home: &Path, bundle_id: &str, names: &[&str], team_id: Option<&str>, team_shared: bool) -> Vec<RelatedFile> {
    let bl = crate::safety::Blacklist::for_home(home);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for c in related_candidates(home, bundle_id, names, team_id, team_shared) {
        let paths: Vec<PathBuf> = if let Some(prefix) = c.pattern.strip_suffix('*') {
            let p = Path::new(prefix);
            let (Some(dir), Some(stem)) = (p.parent(), p.file_name()) else { continue };
            let stem = stem.to_string_lossy();
            crate::fsutil::list_children(dir)
                .into_iter()
                .filter(|x| x.file_name().map(|n| n.to_string_lossy().starts_with(&*stem)).unwrap_or(false))
                .collect()
        } else {
            vec![PathBuf::from(&c.pattern)]
        };
        for p in paths {
            if !p.exists() || crate::safety::is_symlink(&p) || !seen.insert(p.clone()) {
                continue;
            }
            // 시스템 영역은 /Library 라 블랙리스트에 걸리지만 표시는 함
            if !c.system && bl.is_blocked(&p) {
                continue;
            }
            let bytes = crate::fsutil::entry_size(&p, &bl).bytes;
            out.push(RelatedFile { path: p.to_string_lossy().into_owned(), bytes, system: c.system });
        }
    }
    out
}

/// root 아래 depth 단계까지 .app 찾기. 번들 안으로는 안 내려감
pub fn find_apps(root: &Path, depth: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut it = walkdir::WalkDir::new(root).follow_links(false).max_depth(depth).into_iter();
    while let Some(Ok(e)) = it.next() {
        if !e.file_type().is_dir() {
            continue;
        }
        if e.path().extension().and_then(|x| x.to_str()) == Some("app") {
            out.push(e.path().to_path_buf());
            it.skip_current_dir();
        }
    }
    out.sort();
    out
}

/// 요청 경로가 수집 결과와 관련 파일 목록에 있는지
pub fn validate_uninstall(apps: &[String], related: &[String], app: &str, files: &[String]) -> Result<(), String> {
    if !apps.iter().any(|a| a == app) {
        return Err(format!("목록에 없는 앱: {app}"));
    }
    if let Some(bad) = files.iter().find(|f| !related.contains(f)) {
        return Err(format!("관련 파일 목록에 없는 경로: {bad}"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct BundleMeta {
    pub name: String,
    /// 파일명·CFBundleName·CFBundleExecutable (중복 제거, 순서 유지)
    pub alt_names: Vec<String>,
    pub bundle_id: String,
    pub version: Option<String>,
    pub icon_path: Option<PathBuf>,
    pub app_store: bool,
}

/// Info.plist 에서 이름·번들 ID·버전·아이콘 파일. 번들 ID 없으면 None
pub fn read_bundle(app: &Path) -> Option<BundleMeta> {
    let v = plist::Value::from_file(app.join("Contents/Info.plist")).ok()?;
    let d = v.as_dictionary()?;
    let get = |k: &str| d.get(k).and_then(|x| x.as_string()).map(str::to_string);
    let bundle_id = get("CFBundleIdentifier")?;
    let file_name = app.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let icon_path = get("CFBundleIconFile").map(|f| {
        let f = if f.ends_with(".icns") { f } else { format!("{f}.icns") };
        app.join("Contents/Resources").join(f)
    });
    let mut alt_names: Vec<String> = Vec::new();
    for n in [Some(file_name.clone()), get("CFBundleName"), get("CFBundleExecutable")].into_iter().flatten() {
        if !n.is_empty() && !alt_names.contains(&n) {
            alt_names.push(n);
        }
    }
    Some(BundleMeta {
        alt_names,
        name: file_name,
        bundle_id,
        version: get("CFBundleShortVersionString").or_else(|| get("CFBundleVersion")),
        icon_path,
        app_store: app.join("Contents/_MASReceipt/receipt").exists(),
    })
}

fn access_w(p: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else { return false };
    unsafe { libc::access(c.as_ptr(), libc::W_OK) == 0 }
}

/// 휴지통 이동 가능 여부: 앱 폴더와 상위 폴더 둘 다 쓰기 가능
pub fn can_move(app: &Path) -> bool {
    access_w(app) && app.parent().map(access_w).unwrap_or(false)
}

fn sign_info(app: &Path, bundle_id: &str) -> SignInfo {
    let out = Command::new("codesign").args(["-dv", "--verbose=2"]).arg(app).output();
    match out {
        Ok(o) => parse_codesign(&String::from_utf8_lossy(&o.stderr), bundle_id),
        Err(_) => SignInfo { vendor: None, team_id: None, state: SignState::Unsigned },
    }
}

/// .icns → 64px PNG data URL. 실패 시 None
fn icon_data_url(icns: &Path, tmp_dir: &Path, idx: usize) -> Option<String> {
    use base64::Engine;
    if !icns.exists() {
        return None;
    }
    let out = tmp_dir.join(format!("icon-{idx}.png"));
    let ok = Command::new("sips")
        .args(["-s", "format", "png", "-Z", "64"])
        .arg(icns)
        .arg("--out")
        .arg(&out)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !ok {
        return None;
    }
    let bytes = std::fs::read(&out).ok()?;
    let _ = std::fs::remove_file(&out);
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

#[derive(Serialize, Debug, Clone)]
pub struct AppInfo {
    pub path: String,
    pub name: String,
    pub alt_names: Vec<String>,
    pub bundle_id: String,
    pub version: Option<String>,
    pub bytes: u64,
    pub last_used: Option<i64>,
    pub app_store: bool,
    pub vendor: Option<String>,
    pub team_id: Option<String>,
    pub sign: SignState,
    pub needs_admin: bool,
    pub running: bool,
    pub icon: Option<String>,
}

const SELF_ID: &str = "io.github.shjung84.maccrumbs";

/// 앱 목록 수집. on_progress(done, total)
pub fn collect_apps(home: &Path, on_progress: &mut dyn FnMut(usize, usize)) -> Vec<AppInfo> {
    let mut paths = find_apps(Path::new("/Applications"), 4);
    paths.extend(find_apps(&home.join("Applications"), 3));
    let metas: Vec<(PathBuf, BundleMeta)> = paths
        .into_iter()
        .filter_map(|p| read_bundle(&p).map(|m| (p, m)))
        .filter(|(_, m)| m.bundle_id != SELF_ID)
        .collect();
    let total = metas.len();
    let running = crate::safety::running_bundle_ids();
    let last_used = {
        let mut cmd = Command::new("mdls");
        cmd.args(["-raw", "-name", "kMDItemLastUsedDate"]);
        for (p, _) in &metas {
            cmd.arg(p);
        }
        let out = if total > 0 { cmd.output().ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()) } else { None };
        parse_mdls_dates(&out.unwrap_or_default(), total)
    };
    let tmp = std::env::temp_dir().join(format!("maccrumbs-icons-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let bl = crate::safety::Blacklist::for_home(Path::new("/nonexistent-home"));
    let mut apps = Vec::with_capacity(total);
    for (i, (p, m)) in metas.into_iter().enumerate() {
        let sign = sign_info(&p, &m.bundle_id);
        apps.push(AppInfo {
            path: p.to_string_lossy().into_owned(),
            alt_names: m.alt_names,
            name: m.name,
            version: m.version,
            bytes: crate::fsutil::dir_size(&p, &bl).bytes,
            last_used: last_used[i],
            app_store: m.app_store,
            vendor: sign.vendor,
            team_id: sign.team_id,
            sign: sign.state,
            needs_admin: !can_move(&p),
            running: running.contains(&m.bundle_id),
            icon: m.icon_path.as_deref().and_then(|ic| icon_data_url(ic, &tmp, i)),
            bundle_id: m.bundle_id,
        });
        on_progress(i + 1, total);
    }
    let _ = std::fs::remove_dir_all(&tmp);
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

/// 같은 팀 ID 를 쓰는 다른 앱이 있는지
pub fn team_shared(apps: &[AppInfo], app: &AppInfo) -> bool {
    match &app.team_id {
        Some(t) => apps.iter().any(|a| a.path != app.path && a.team_id.as_deref() == Some(t)),
        None => false,
    }
}

/// Finder 로 휴지통 이동하는 AppleScript. macOS 가 필요하면 관리자 암호를 물음
pub fn finder_trash_script(path: &str) -> String {
    let esc = path.replace('\\', "\\\\").replace('"', "\\\"");
    format!("tell application \"Finder\" to delete (POSIX file \"{esc}\")")
}

/// validate_uninstall + 시스템 영역 파일 요청 거부
pub fn validate_uninstall_files(apps: &[String], related: &[String], system: &[String], app: &str, files: &[String]) -> Result<(), String> {
    validate_uninstall(apps, related, app, files)?;
    if let Some(bad) = files.iter().find(|f| system.contains(f)) {
        return Err(format!("시스템 영역은 자동 삭제 안 함: {bad}"));
    }
    Ok(())
}

fn trash_one(p: &Path) -> Result<(), String> {
    use trash::macos::TrashContextExtMacos;
    let mut ctx = trash::TrashContext::new();
    ctx.set_delete_method(trash::macos::DeleteMethod::NsFileManager);
    ctx.delete(p).map_err(|e| e.to_string())
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct UninstallResult {
    pub app_removed: bool,
    pub trashed_bytes: u64,
    pub failed: Vec<crate::types::Failure>,
    pub needs_admin: bool,
    pub still_running: bool,
}

/// 실행 중이면 종료 요청 후 최대 5초 대기. 그래도 실행 중이면 still_running
pub fn uninstall(app: &AppInfo, files: &[RelatedFile], app_data_dir: &Path) -> UninstallResult {
    let mut r = UninstallResult::default();
    if crate::safety::running_bundle_ids().contains(&app.bundle_id) {
        let _ = crate::details::quit_app(&app.bundle_id);
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            if !crate::safety::running_bundle_ids().contains(&app.bundle_id) {
                break;
            }
        }
        if crate::safety::running_bundle_ids().contains(&app.bundle_id) {
            r.still_running = true;
            return r;
        }
    }
    let log = |path: &str, bytes: u64, result: String| {
        let _ = crate::history::append(
            app_data_dir,
            &crate::history::HistoryEntry {
                time: crate::fsutil::to_unix(std::time::SystemTime::now()),
                category: "app_uninstall".into(),
                path: path.into(),
                bytes,
                method: crate::types::Method::Trash,
                result,
            },
        );
    };
    match trash_one(Path::new(&app.path)) {
        Ok(()) => {
            r.app_removed = true;
            r.trashed_bytes += app.bytes;
            log(&app.path, app.bytes, "ok".into());
        }
        Err(e) => {
            r.needs_admin = app.needs_admin || e.to_lowercase().contains("permission");
            r.failed.push(crate::types::Failure { path: app.path.clone(), reason: e.clone() });
            log(&app.path, app.bytes, format!("failed: {e}"));
        }
    }
    for f in files.iter().filter(|f| !f.system) {
        match trash_one(Path::new(&f.path)) {
            Ok(()) => {
                r.trashed_bytes += f.bytes;
                log(&f.path, f.bytes, "ok".into());
            }
            Err(e) => {
                r.failed.push(crate::types::Failure { path: f.path.clone(), reason: e.clone() });
                log(&f.path, f.bytes, format!("failed: {e}"));
            }
        }
    }
    r
}

pub fn trash_with_finder(path: &str) -> Result<(), String> {
    let out = Command::new("osascript").args(["-e", &finder_trash_script(path)]).output().map_err(|e| e.to_string())?;
    if out.status.success() && !Path::new(path).exists() {
        return Ok(());
    }
    let msg: String = String::from_utf8_lossy(&out.stderr).trim().chars().take(200).collect();
    Err(if msg.is_empty() { "취소되었거나 실패함".into() } else { msg })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn parses_developer_id_signature() {
        let s = parse_codesign("Executable=/x\nIdentifier=com.google.Chrome\nAuthority=Developer ID Application: Google LLC (EQHXZ8M8AV)\nAuthority=Developer ID Certification Authority\nTeamIdentifier=EQHXZ8M8AV\n", "com.google.Chrome");
        assert_eq!(s.vendor.as_deref(), Some("Google LLC"));
        assert_eq!(s.team_id.as_deref(), Some("EQHXZ8M8AV"));
        assert_eq!(s.state, SignState::Signed);
    }

    #[test]
    fn apple_signed_apps_get_apple_vendor() {
        let s = parse_codesign("Authority=Apple Mac OS Application Signing\nTeamIdentifier=K36BKF7T3D\n", "com.apple.iWork.Keynote");
        assert_eq!(s.vendor.as_deref(), Some("Apple"));
        let mas = parse_codesign("Authority=Apple Mac OS Application Signing\nTeamIdentifier=ABCDE12345\n", "com.foo.bar");
        assert_eq!(mas.vendor, None);
        assert_eq!(mas.state, SignState::Signed);
    }

    #[test]
    fn unsigned_and_adhoc_are_flagged() {
        assert_eq!(parse_codesign("/x: code object is not signed at all\n", "a.b.c").state, SignState::Unsigned);
        let adhoc = parse_codesign("Signature=adhoc\nTeamIdentifier=not set\n", "a.b.c");
        assert_eq!(adhoc.state, SignState::AdHoc);
        assert_eq!(adhoc.team_id, None);
    }

    #[test]
    fn parses_mdls_last_used_dates_in_order() {
        let out = "2026-11-04 14:17:12 +0000\0(null)\02025-01-02 03:04:05 +0000";
        let d = parse_mdls_dates(out, 3);
        assert_eq!(d[0], Some(1_793_801_832));
        assert_eq!(d[1], None);
        assert_eq!(d[2], Some(1_735_787_045));
        assert_eq!(parse_mdls_dates("garbage", 2), vec![None, None]);
    }

    #[test]
    fn unused_means_older_than_threshold_or_never() {
        let now = 1_800_000_000;
        assert!(is_unused(None, now, 90));
        assert!(is_unused(Some(now - 91 * 86_400), now, 90));
        assert!(!is_unused(Some(now - 10 * 86_400), now, 90));
    }

    #[test]
    fn too_generic_names_are_not_used() {
        let c = related_candidates(Path::new("/Users/t"), "com.foo.App", &["Google", "ab", "Foo"], None, false);
        assert!(!c.iter().any(|x| x.pattern.ends_with("/Application Support/Google")));
        assert!(!c.iter().any(|x| x.pattern.ends_with("/Application Support/ab")));
        assert!(c.iter().any(|x| x.pattern.ends_with("/Application Support/Foo")));
    }

    #[test]
    fn related_candidates_cover_user_library_and_system_report_only() {
        let home = Path::new("/Users/t");
        let c = related_candidates(home, "com.foo.App", &["Foo", "FooCore"], Some("TEAM123456"), false);
        let user: Vec<String> = c.iter().filter(|r| !r.system).map(|r| r.pattern.clone()).collect();
        assert!(user.contains(&"/Users/t/Library/Containers/com.foo.App".to_string()));
        assert!(user.contains(&"/Users/t/Library/Preferences/com.foo.App.plist".to_string()));
        assert!(user.contains(&"/Users/t/Library/Application Support/Foo".to_string()));
        assert!(user.contains(&"/Users/t/Library/Application Support/FooCore".to_string()));
        assert!(user.contains(&"/Users/t/Library/Caches/com.foo.App".to_string()));
        assert!(user.contains(&"/Users/t/Library/Group Containers/TEAM123456.*".to_string()));
        assert!(c.iter().any(|r| r.system && r.pattern == "/Library/LaunchDaemons/com.foo.App*"));
        let shared = related_candidates(home, "com.foo.App", &["Foo"], Some("TEAM123456"), true);
        assert!(!shared.iter().any(|r| r.pattern.contains("Group Containers")));
    }

    #[test]
    fn related_files_expands_globs_and_skips_missing() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("Library");
        std::fs::create_dir_all(lib.join("Containers/com.foo.App/Data")).unwrap();
        std::fs::create_dir_all(lib.join("Preferences")).unwrap();
        std::fs::write(lib.join("Preferences/com.foo.App.plist"), b"x").unwrap();
        std::fs::write(lib.join("Preferences/com.foo.App.helper.plist"), b"xy").unwrap();
        std::fs::write(lib.join("Preferences/com.foo.Apple.plist"), b"no").unwrap();
        let r = related_files(d.path(), "com.foo.App", &["Foo"], None, false);
        let names: Vec<String> = r.iter().map(|f| f.path.rsplit('/').next().unwrap().to_string()).collect();
        assert!(names.contains(&"com.foo.App".to_string()));
        assert!(names.contains(&"com.foo.App.plist".to_string()));
        assert!(names.contains(&"com.foo.App.helper.plist".to_string()));
        assert!(!names.contains(&"com.foo.Apple.plist".to_string()));
    }

    #[test]
    fn app_search_does_not_descend_into_bundles() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        for p in ["A.app/Contents", "Vendor/B.app/Contents", "A.app/Contents/Helpers/H.app/Contents", "Deep/1/2/3/4/C.app/Contents"] {
            std::fs::create_dir_all(root.join(p)).unwrap();
        }
        let mut found: Vec<String> = find_apps(root, 4).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        found.sort();
        assert_eq!(found, vec!["A.app", "B.app"]);
    }

    fn fake_app(dir: &Path, name: &str, id: &str, icon: Option<&str>) -> PathBuf {
        let app = dir.join(format!("{name}.app"));
        std::fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        let mut d = plist::Dictionary::new();
        d.insert("CFBundleIdentifier".into(), id.into());
        d.insert("CFBundleShortVersionString".into(), "1.2.3".into());
        d.insert("CFBundleName".into(), format!("{name}Core").into());
        d.insert("CFBundleExecutable".into(), name.into());
        if let Some(i) = icon {
            d.insert("CFBundleIconFile".into(), i.into());
        }
        plist::Value::Dictionary(d).to_file_xml(app.join("Contents/Info.plist")).unwrap();
        std::fs::write(app.join("Contents/Resources/big.bin"), vec![0u8; 4096]).unwrap();
        app
    }

    #[test]
    fn reads_bundle_metadata_and_store_receipt() {
        let d = tempfile::tempdir().unwrap();
        let app = fake_app(d.path(), "Foo", "com.foo.app", Some("AppIcon"));
        let m = read_bundle(&app).unwrap();
        assert_eq!(m.name, "Foo");
        assert_eq!(m.bundle_id, "com.foo.app");
        assert_eq!(m.version.as_deref(), Some("1.2.3"));
        assert_eq!(m.icon_path, Some(app.join("Contents/Resources/AppIcon.icns")));
        assert_eq!(m.alt_names, vec!["Foo".to_string(), "FooCore".to_string()]);
        assert!(!m.app_store);
        std::fs::create_dir_all(app.join("Contents/_MASReceipt")).unwrap();
        std::fs::write(app.join("Contents/_MASReceipt/receipt"), b"r").unwrap();
        assert!(read_bundle(&app).unwrap().app_store);
    }

    #[test]
    fn bundle_without_plist_is_skipped() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Broken.app/Contents")).unwrap();
        assert!(read_bundle(&d.path().join("Broken.app")).is_none());
    }

    #[test]
    fn writable_reflects_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let app = fake_app(d.path(), "Foo", "com.foo.app", None);
        assert!(can_move(&app));
        std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o555)).unwrap();
        let r = can_move(&app);
        std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!r);
    }

    #[test]
    fn finder_script_escapes_quotes_and_backslashes() {
        assert_eq!(
            finder_trash_script(r#"/Applications/My "Odd"\App.app"#),
            r#"tell application "Finder" to delete (POSIX file "/Applications/My \"Odd\"\\App.app")"#
        );
    }

    #[test]
    fn system_files_cannot_be_requested() {
        let apps = vec!["/Applications/Foo.app".to_string()];
        let related = vec!["/Library/LaunchDaemons/com.foo.plist".to_string()];
        let sys = vec!["/Library/LaunchDaemons/com.foo.plist".to_string()];
        assert!(validate_uninstall_files(&apps, &related, &sys, "/Applications/Foo.app", &["/Library/LaunchDaemons/com.foo.plist".into()]).is_err());
    }

    #[test]
    fn uninstall_validation_rejects_unknown_paths() {
        let apps = vec!["/Applications/Foo.app".to_string()];
        let related = vec!["/Users/t/Library/Caches/com.foo".to_string()];
        assert!(validate_uninstall(&apps, &related, "/Applications/Foo.app", &["/Users/t/Library/Caches/com.foo".into()]).is_ok());
        assert!(validate_uninstall(&apps, &related, "/Applications/Bar.app", &[]).is_err());
        assert!(validate_uninstall(&apps, &related, "/Applications/Foo.app", &["/Users/t/Documents".into()]).is_err());
    }
}
