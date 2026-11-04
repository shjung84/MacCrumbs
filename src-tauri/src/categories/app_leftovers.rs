use std::collections::HashSet;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::fsutil::list_children;
use crate::safety::bundle_id_of;
use crate::types::{CategoryResult, Grade, Method};

const DEFAULT_ROOTS: &[&str] = &[
    "/Applications",
    "/System/Applications",
    "/System/Library/CoreServices",
];

const HELPER_DIRS: &[&str] = &[
    "Contents/Library/LoginItems",
    "Contents/XPCServices",
    "Contents/PlugIns",
];

pub struct AppLeftovers {
    roots: Vec<PathBuf>,
}

impl AppLeftovers {
    pub fn with_roots(roots: Vec<PathBuf>) -> Self {
        Self { roots }
    }

    pub fn default_for(home: &Path) -> Self {
        let mut roots: Vec<PathBuf> = DEFAULT_ROOTS.iter().map(PathBuf::from).collect();
        roots.push(home.join("Applications"));
        Self { roots }
    }
}

fn is_bundle(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()),
        Some("app") | Some("xpc") | Some("appex")
    )
}

/// roots 하위(깊이 3) 의 .app 과 각 앱 헬퍼 번들의 CFBundleIdentifier
pub fn installed_bundle_ids(roots: &[PathBuf]) -> HashSet<String> {
    let mut ids = HashSet::new();
    for root in roots {
        let apps = WalkDir::new(root)
            .follow_links(false)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
            .map(|e| e.into_path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("app"));
        for app in apps {
            if let Some(id) = bundle_id_of(&app) {
                ids.insert(id);
            }
            // Apple Silicon 의 iOS 앱: Foo.app/Wrapper/Foo.app/Info.plist
            for inner in list_children(&app.join("Wrapper")) {
                if inner.extension().and_then(|e| e.to_str()) == Some("app") {
                    if let Some(id) = ios_bundle_id_of(&inner) {
                        ids.insert(id);
                    }
                }
            }
            for h in HELPER_DIRS {
                for b in list_children(&app.join(h)) {
                    if is_bundle(&b) {
                        if let Some(id) = bundle_id_of(&b) {
                            ids.insert(id);
                        }
                    }
                }
            }
        }
    }
    ids
}

/// iOS 번들은 Info.plist 가 루트에 있음
fn ios_bundle_id_of(app: &Path) -> Option<String> {
    let v = plist::Value::from_file(app.join("Info.plist")).ok()?;
    v.as_dictionary()?.get("CFBundleIdentifier")?.as_string().map(str::to_string)
}

/// 파일명에서 번들 ID 추출 (.plist / .savedState 접미사, 팀 ID 접두사 제거)
fn bundle_id_from_name(p: &Path) -> Option<String> {
    let name = p.file_name()?.to_str()?;
    let id = name
        .strip_suffix(".plist")
        .or_else(|| name.strip_suffix(".savedState"))
        .unwrap_or(name);
    Some(strip_team_id(id).to_string())
}

/// "S8EX82NJP6.com.foo" → "com.foo"
fn strip_team_id(id: &str) -> &str {
    match id.split_once('.') {
        Some((head, rest))
            if head.len() == 10 && head.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) =>
        {
            rest
        }
        _ => id,
    }
}

/// 역도메인 형태(3개 이상 구성요소, 공백 없음, 점으로 시작 안 함)
fn looks_like_bundle_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    parts.len() >= 3
        && parts.iter().all(|p| {
            !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
}

/// 앞 두 구성요소 (벤더 접두사)
fn vendor_prefix(id: &str) -> String {
    id.split('.').take(2).collect::<Vec<_>>().join(".").to_ascii_lowercase()
}

fn is_orphan(id: &str, installed: &HashSet<String>, vendors: &HashSet<String>) -> bool {
    let lower = id.to_ascii_lowercase();
    looks_like_bundle_id(id)
        && !lower.contains(".apple.")
        && !lower.starts_with("org.cups.")
        && !installed.contains(id)
        && !vendors.contains(&vendor_prefix(id))
}

impl Category for AppLeftovers {
    fn id(&self) -> &'static str { "app_leftovers" }
    fn name(&self) -> &'static str { "앱 잔여물" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        let installed = installed_bundle_ids(&self.roots);
        let vendors: HashSet<String> = installed.iter().map(|i| vendor_prefix(i)).collect();
        let dirs = [
            "Library/Containers",
            "Library/Preferences",
            "Library/Saved Application State",
        ];
        for d in dirs {
            for p in children(&ctx.home.join(d), &mut result) {
                let Some(id) = bundle_id_from_name(&p) else { continue };
                if !is_orphan(&id, &installed, &vendors) {
                    continue;
                }
                if let Some(mut item) = item_for(&p, ctx, &mut result) {
                    item.note = Some(id);
                    push_item(&mut result, item);
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};

    fn fake_app(root: &Path, name: &str, bundle: &str) {
        let info = root.join(format!("{name}.app/Contents/Info.plist"));
        std::fs::create_dir_all(info.parent().unwrap()).unwrap();
        let mut dict = plist::Dictionary::new();
        dict.insert("CFBundleIdentifier".into(), plist::Value::String(bundle.into()));
        plist::Value::Dictionary(dict).to_file_xml(info).unwrap();
    }

    #[test]
    fn leftover_detected_when_app_missing() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("Apps");
        fake_app(&apps, "Foo", "com.foo.app");
        for id in ["com.foo.app", "com.bar.gone", "com.apple.Notes"] {
            write(&d.path().join("Library/Containers").join(id).join("x"), 1);
        }
        write(&d.path().join("Library/Preferences/com.bar.gone.plist"), 1);
        write(&d.path().join("Library/Preferences/com.foo.app.plist"), 1);
        let r = AppLeftovers::with_roots(vec![apps]).scan(&ctx_for(&d));
        let mut names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        names.sort();
        assert_eq!(names, vec!["com.bar.gone", "com.bar.gone.plist"]);
    }

    #[test]
    fn non_bundle_names_and_apple_groups_are_ignored() {
        let d = tempfile::tempdir().unwrap();
        let prefs = d.path().join("Library/Preferences");
        for n in [".DS_Store", ".GlobalPreferences.plist", "nPlayer.db", "AIRobin 27.0.0 Settings",
                  "group.com.apple.mail.plist", "systemgroup.com.apple.icloud.x.plist", "org.cups.PrintingPrefs.plist",
                  "com.foo.plist"] {
            write(&prefs.join(n), 1);
        }
        let r = AppLeftovers::with_roots(vec![d.path().join("Apps")]).scan(&ctx_for(&d));
        assert!(r.items.is_empty(), "{:?}", r.items.iter().map(|i| &i.path).collect::<Vec<_>>());
    }

    #[test]
    fn same_vendor_as_installed_app_counts_as_installed() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("Apps");
        fake_app(&apps, "Illustrator", "com.adobe.illustrator");
        write(&d.path().join("Library/Preferences/com.adobe.CSXS.11.plist"), 1);
        write(&d.path().join("Library/Preferences/S8EX82NJP6.com.adobe.helper.plist"), 1);
        write(&d.path().join("Library/Preferences/com.gone.vendor.app.plist"), 1);
        let r = AppLeftovers::with_roots(vec![apps]).scan(&ctx_for(&d));
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["com.gone.vendor.app.plist"]);
    }

    #[test]
    fn ios_wrapper_apps_count_as_installed() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("Apps");
        let info = apps.join("Game.app/Wrapper/Game.app/Info.plist");
        std::fs::create_dir_all(info.parent().unwrap()).unwrap();
        let mut dict = plist::Dictionary::new();
        dict.insert("CFBundleIdentifier".into(), plist::Value::String("com.gamevendor.game".into()));
        plist::Value::Dictionary(dict).to_file_xml(info).unwrap();
        assert!(installed_bundle_ids(&[apps]).contains("com.gamevendor.game"));
    }

    #[test]
    fn helper_bundle_ids_count_as_installed() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("Apps");
        fake_app(&apps, "Foo", "com.foo.app");
        fake_app(&apps.join("Foo.app/Contents/Library/LoginItems"), "Helper", "com.foo.helper");
        let ids = installed_bundle_ids(&[apps]);
        assert!(ids.contains("com.foo.app"));
        assert!(ids.contains("com.foo.helper"));
    }
}
