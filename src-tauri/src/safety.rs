use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 어떤 카테고리도 건드리지 않는 경로 집합
#[derive(Clone, Debug)]
pub struct Blacklist {
    roots: Vec<PathBuf>,
    /// 막힌 루트 안에서 예외로 허용하는 정확한 캐시 경로
    allowed: Vec<PathBuf>,
}

impl Blacklist {
    pub fn for_home(home: &Path) -> Self {
        let system = ["/System", "/Library", "/usr", "/bin", "/sbin", "/private"];
        let user = [
            "Documents",
            "Desktop",
            "Pictures",
            "Movies",
            "Music",
            "Library/Mobile Documents",
            "Library/CloudStorage",
            "Library/Photos",
            "Library/Keychains",
        ];
        let mut roots: Vec<PathBuf> = system.iter().map(PathBuf::from).collect();
        roots.extend(user.iter().map(|p| home.join(p)));
        let allowed = vec![home.join("Movies/CapCut/User Data/Cache")];
        Self { roots, allowed }
    }

    /// roots 와 같거나 하위, 또는 경로 구성요소에 .git 포함
    pub fn is_blocked(&self, p: &Path) -> bool {
        if p.components().any(|c| c.as_os_str() == ".git") {
            return true;
        }
        if self.allowed.iter().any(|a| p.starts_with(a)) {
            return false;
        }
        self.roots.iter().any(|r| p.starts_with(r))
    }
}

pub fn is_symlink(p: &Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// 실행 중 프로세스의 .app 번들 ID 집합. ps 실패 시 빈 집합
pub fn running_bundle_ids() -> HashSet<String> {
    running_apps().into_keys().collect()
}

/// 실행 중 .app 의 번들 ID → 앱 이름(.app 폴더명)
pub fn running_apps() -> std::collections::HashMap<String, String> {
    let mut apps = std::collections::HashMap::new();
    let Ok(out) = Command::new("ps").args(["-axo", "comm"]).output() else {
        return apps;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut seen_apps = HashSet::new();
    for line in text.lines() {
        let Some(idx) = line.find(".app/") else { continue };
        let app = &line[..idx + 4];
        if !seen_apps.insert(app.to_string()) {
            continue;
        }
        let p = Path::new(app);
        if let Some(id) = bundle_id_of(p) {
            let name = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| id.clone());
            apps.entry(id).or_insert(name);
        }
    }
    apps
}

/// .app 폴더의 CFBundleIdentifier
pub fn bundle_id_of(app: &Path) -> Option<String> {
    let info = app.join("Contents/Info.plist");
    let v = plist::Value::from_file(info).ok()?;
    v.as_dictionary()?
        .get("CFBundleIdentifier")?
        .as_string()
        .map(|s| s.to_string())
}

pub fn is_running(bundle_id: &str, running: &HashSet<String>) -> bool {
    running.contains(bundle_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_system_and_user_data_roots() {
        let home = Path::new("/Users/t");
        let b = Blacklist::for_home(home);
        assert!(b.is_blocked(Path::new("/System/Library/x")));
        assert!(b.is_blocked(Path::new("/Users/t/Documents/a.txt")));
        assert!(b.is_blocked(Path::new("/Users/t/Library/Mobile Documents/x")));
        assert!(b.is_blocked(Path::new("/Users/t/proj/.git/objects")));
        assert!(!b.is_blocked(Path::new("/Users/t/Library/Caches/x")));
        assert!(!b.is_blocked(Path::new(
            "/Users/t/Library/Application Support/MobileSync/Backup/a"
        )));
    }

    #[test]
    fn capcut_cache_is_the_only_exception_under_movies() {
        let b = Blacklist::for_home(Path::new("/Users/t"));
        assert!(!b.is_blocked(Path::new("/Users/t/Movies/CapCut/User Data/Cache/SmartCrop/a.mp4")));
        assert!(b.is_blocked(Path::new("/Users/t/Movies/CapCut/User Data/Projects/p")));
        assert!(b.is_blocked(Path::new("/Users/t/Movies/CapCut/260919.mp4")));
        assert!(b.is_blocked(Path::new("/Users/t/Movies/trip.mov")));
        assert!(b.is_blocked(Path::new("/Users/t/Movies/CapCut/User Data/CacheOther")));
    }

    #[test]
    fn detects_symlink_without_following() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("real");
        std::fs::create_dir(&target).unwrap();
        let link = d.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(is_symlink(&link));
        assert!(!is_symlink(&target));
    }

    #[test]
    fn running_detection_uses_set() {
        let mut s = HashSet::new();
        s.insert("com.google.Chrome".to_string());
        assert!(is_running("com.google.Chrome", &s));
        assert!(!is_running("org.mozilla.firefox", &s));
    }
}
