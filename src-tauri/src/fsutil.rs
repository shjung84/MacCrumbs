use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use walkdir::WalkDir;

use crate::safety::{is_symlink, Blacklist};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SizeReport {
    pub bytes: u64,
    pub permission_denied: u32,
}

fn is_permission_error(e: &walkdir::Error) -> bool {
    e.io_error()
        .map(|io| io.kind() == io::ErrorKind::PermissionDenied)
        .unwrap_or(false)
}

/// 재귀 용량 합산. 링크 미추적, 블랙리스트 디렉토리 스킵, 권한 오류는 카운트
pub fn dir_size(root: &Path, bl: &Blacklist) -> SizeReport {
    let mut r = SizeReport::default();
    let mut it = WalkDir::new(root).follow_links(false).into_iter();
    while let Some(entry) = it.next() {
        match entry {
            Ok(e) => {
                let ft = e.file_type();
                if ft.is_symlink() {
                    continue;
                }
                if ft.is_dir() {
                    if e.depth() > 0 && bl.is_blocked(e.path()) {
                        it.skip_current_dir();
                    }
                    continue;
                }
                match e.metadata() {
                    Ok(m) => r.bytes += m.len(),
                    Err(err) if is_permission_error(&err) => r.permission_denied += 1,
                    Err(_) => {}
                }
            }
            Err(err) => {
                if is_permission_error(&err) {
                    r.permission_denied += 1;
                }
            }
        }
    }
    r
}

/// 파일이면 길이, 디렉토리면 dir_size, 링크면 0
pub fn entry_size(p: &Path, bl: &Blacklist) -> SizeReport {
    if is_symlink(p) {
        return SizeReport::default();
    }
    match std::fs::metadata(p) {
        Ok(m) if m.is_dir() => dir_size(p, bl),
        Ok(m) => SizeReport { bytes: m.len(), permission_denied: 0 },
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => SizeReport {
            bytes: 0,
            permission_denied: 1,
        },
        Err(_) => SizeReport::default(),
    }
}

/// 재귀 max(mtime), 링크 미추적
pub fn newest_mtime(root: &Path) -> Option<SystemTime> {
    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| !e.file_type().is_symlink())
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .max()
}

pub fn birthtime(p: &Path) -> Option<SystemTime> {
    std::fs::symlink_metadata(p).ok()?.created().ok()
}

pub fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::symlink_metadata(p).ok()?.modified().ok()
}

pub fn to_unix(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 직계 자식 경로, 이름순. 실패 시 빈 벡터
pub fn list_children(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::Blacklist;
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn write(p: &std::path::Path, n: usize) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![0u8; n]).unwrap();
    }

    // a/f1(100B), a/sub/f2(50B), a/link -> outside/big(1000B)
    fn fixture() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a/f1"), 100);
        write(&d.path().join("a/sub/f2"), 50);
        write(&d.path().join("outside/big"), 1000);
        std::os::unix::fs::symlink(d.path().join("outside"), d.path().join("a/link")).unwrap();
        d
    }

    #[test]
    fn dir_size_sums_without_following_symlink() {
        let d = fixture();
        let bl = Blacklist::for_home(d.path());
        assert_eq!(dir_size(&d.path().join("a"), &bl).bytes, 150);
    }

    #[test]
    fn dir_size_skips_blacklisted_subdir() {
        let d = fixture();
        write(&d.path().join("a/.git/obj"), 500);
        let bl = Blacklist::for_home(d.path());
        assert_eq!(dir_size(&d.path().join("a"), &bl).bytes, 150);
    }

    #[test]
    fn entry_size_of_symlink_is_zero() {
        let d = fixture();
        let bl = Blacklist::for_home(d.path());
        assert_eq!(entry_size(&d.path().join("a/link"), &bl).bytes, 0);
        assert_eq!(entry_size(&d.path().join("a/f1"), &bl).bytes, 100);
    }

    #[test]
    fn newest_mtime_picks_deepest_recent() {
        let d = fixture();
        let future = SystemTime::now() + Duration::from_secs(3600);
        let f = fs::File::options().write(true).open(d.path().join("a/sub/f2")).unwrap();
        f.set_modified(future).unwrap();
        let got = newest_mtime(&d.path().join("a")).unwrap();
        assert!(got.duration_since(future).unwrap_or_default() < Duration::from_secs(2));
    }

    #[test]
    fn permission_denied_is_counted_not_fatal() {
        if unsafe { libc_getuid() } == 0 {
            return;
        }
        let d = fixture();
        let locked = d.path().join("a/locked");
        write(&locked.join("x"), 10);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let bl = Blacklist::for_home(d.path());
        let r = dir_size(&d.path().join("a"), &bl);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(r.permission_denied, 1);
        assert_eq!(r.bytes, 150);
    }

    #[test]
    fn list_children_sorted_and_empty_on_missing() {
        let d = fixture();
        let names: Vec<String> = list_children(&d.path().join("a"))
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["f1", "link", "sub"]);
        assert!(list_children(&d.path().join("nope")).is_empty());
    }

    use std::os::unix::fs::PermissionsExt;
    unsafe extern "C" {
        #[link_name = "getuid"]
        fn libc_getuid() -> u32;
    }
}
