use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::fsutil::to_unix;
use crate::history::{append, HistoryEntry};
use crate::safety::is_symlink;
use crate::types::{CleanProgress, CleanResult, Failure, Method, ScanResult, Selection};

#[derive(Clone, Debug)]
pub struct Allowed {
    pub bytes: u64,
    pub method: Method,
    pub bundle: Option<String>,
}

/// 마지막 스캔에서 허용된 경로: category → path → Allowed
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    allowed: HashMap<String, HashMap<String, Allowed>>,
}

impl Snapshot {
    pub fn from_scan(s: &ScanResult) -> Self {
        let mut allowed = HashMap::new();
        for c in &s.categories {
            let paths: HashMap<String, Allowed> = c
                .items
                .iter()
                .map(|i| {
                    (i.path.clone(), Allowed { bytes: i.bytes, method: c.method, bundle: i.bundle.clone() })
                })
                .collect();
            allowed.insert(c.id.clone(), paths);
        }
        Self { allowed }
    }
}

#[derive(Debug, PartialEq)]
pub enum CleanError {
    NotInSnapshot(Vec<String>),
    MethodNone(String),
}

impl std::fmt::Display for CleanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CleanError::NotInSnapshot(p) => write!(f, "스캔 결과에 없는 경로: {}", p.join(", ")),
            CleanError::MethodNone(c) => write!(f, "삭제 불가 카테고리: {c}"),
        }
    }
}

pub struct Job {
    category: String,
    path: String,
    allowed: Allowed,
}

/// 하나라도 스냅샷에 없으면 전체 거부
pub fn validate(snap: &Snapshot, sel: &[Selection]) -> Result<Vec<Job>, CleanError> {
    let mut jobs = Vec::new();
    let mut missing = Vec::new();
    for s in sel {
        let Some(paths) = snap.allowed.get(&s.category) else {
            missing.extend(s.paths.iter().cloned());
            continue;
        };
        for p in &s.paths {
            match paths.get(p) {
                Some(a) if a.method == Method::None => {
                    return Err(CleanError::MethodNone(s.category.clone()))
                }
                Some(a) => jobs.push(Job { category: s.category.clone(), path: p.clone(), allowed: a.clone() }),
                None => missing.push(p.clone()),
            }
        }
    }
    if !missing.is_empty() {
        return Err(CleanError::NotInSnapshot(missing));
    }
    Ok(jobs)
}

fn remove(path: &Path, method: Method) -> Result<(), String> {
    match method {
        Method::Rm => {
            let m = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
            if m.is_dir() {
                std::fs::remove_dir_all(path).map_err(|e| e.to_string())
            } else {
                std::fs::remove_file(path).map_err(|e| e.to_string())
            }
        }
        Method::Trash => {
            use trash::macos::TrashContextExtMacos;
            let mut ctx = trash::TrashContext::new();
            ctx.set_delete_method(trash::macos::DeleteMethod::NsFileManager);
            ctx.delete(path).map_err(|e| e.to_string())
        }
        Method::None => Err("method none".into()),
    }
}

pub fn clean(
    snap: &Snapshot,
    sel: &[Selection],
    app_data_dir: &Path,
    running: &HashSet<String>,
    on_progress: &mut dyn FnMut(CleanProgress),
) -> Result<CleanResult, CleanError> {
    let jobs = validate(snap, sel)?;
    let total = jobs.len() as u32;
    let mut result = CleanResult::default();
    for (i, Job { category, path: path_s, allowed }) in jobs.into_iter().enumerate() {
        let (bytes, method) = (allowed.bytes, allowed.method);
        let path = Path::new(&path_s);
        let is_running = allowed.bundle.as_deref().map(|b| running.contains(b)).unwrap_or(false);
        let outcome: Result<(), String> = if is_running {
            result.skipped.push(Failure { path: path_s.clone(), reason: "running".into() });
            Err("skipped: running".into())
        } else if is_symlink(path) {
            result.skipped.push(Failure { path: path_s.clone(), reason: "symlink".into() });
            Err("skipped: symlink".into())
        } else {
            match remove(path, method) {
                Ok(()) => {
                    match method {
                        Method::Trash => result.trashed_bytes += bytes,
                        _ => result.freed_bytes += bytes,
                    }
                    Ok(())
                }
                Err(e) => {
                    result.failed.push(Failure { path: path_s.clone(), reason: e.clone() });
                    Err(format!("failed: {e}"))
                }
            }
        };
        let entry = HistoryEntry {
            time: to_unix(std::time::SystemTime::now()),
            category,
            path: path_s,
            bytes,
            method,
            result: outcome.map(|_| "ok".to_string()).unwrap_or_else(|e| e),
        };
        let _ = append(app_data_dir, &entry);
        on_progress(CleanProgress {
            done: i as u32 + 1,
            total,
            bytes_freed: result.freed_bytes,
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CategoryResult, Grade, Item, ScanResult};
    use std::fs;
    use std::path::Path;

    fn write(p: &Path, n: usize) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![0u8; n]).unwrap();
    }

    fn snap_with(cat: &str, grade: Grade, m: Method, items: &[(&Path, u64)]) -> Snapshot {
        let scan = ScanResult {
            scanned_at: 0,
            categories: vec![CategoryResult {
                id: cat.into(),
                name: cat.into(),
                grade,
                method: m,
                total_bytes: items.iter().map(|i| i.1).sum(),
                items: items
                    .iter()
                    .map(|(p, b)| Item { path: p.to_string_lossy().into_owned(), bytes: *b, modified: None, note: None, bundle: None, manual: false })
                    .collect(),
                permission_denied: 0,
                skipped_running: vec![],
            }],
        };
        Snapshot::from_scan(&scan)
    }

    fn sel(cat: &str, paths: &[&Path]) -> Vec<Selection> {
        vec![Selection { category: cat.into(), paths: paths.iter().map(|p| p.to_string_lossy().into_owned()).collect() }]
    }

    #[test]
    fn rejects_path_not_in_snapshot_without_touching_anything() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a");
        let b = d.path().join("b");
        write(&a, 1);
        write(&b, 1);
        let snap = snap_with("user_cache", Grade::A, Method::Rm, &[(&a, 1)]);
        let r = clean(&snap, &sel("user_cache", &[&a, &b]), d.path(), &Default::default(), &mut |_| {});
        assert_eq!(r.unwrap_err(), CleanError::NotInSnapshot(vec![b.to_string_lossy().into_owned()]));
        assert!(a.exists() && b.exists());
    }

    #[test]
    fn rm_removes_dir_and_counts_freed() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a");
        write(&a.join("x"), 30);
        let snap = snap_with("user_cache", Grade::A, Method::Rm, &[(&a, 30)]);
        let mut ticks = 0;
        let r = clean(&snap, &sel("user_cache", &[&a]), d.path(), &Default::default(), &mut |_| ticks += 1).unwrap();
        assert_eq!(r.freed_bytes, 30);
        assert_eq!(r.trashed_bytes, 0);
        assert!(!a.exists());
        assert_eq!(ticks, 1);
        let hist = fs::read_dir(crate::history::history_dir(d.path())).unwrap().count();
        assert_eq!(hist, 1);
    }

    #[test]
    fn symlink_is_skipped_not_deleted() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("target");
        write(&target.join("x"), 5);
        let link = d.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let snap = snap_with("user_cache", Grade::A, Method::Rm, &[(&link, 5)]);
        let r = clean(&snap, &sel("user_cache", &[&link]), d.path(), &Default::default(), &mut |_| {}).unwrap();
        assert_eq!(r.skipped.len(), 1);
        assert_eq!(r.skipped[0].reason, "symlink");
        assert_eq!(r.freed_bytes, 0);
        assert!(target.join("x").exists());
        assert!(link.exists());
    }

    #[test]
    #[ignore]
    fn trash_moves_file_without_finder() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("maccrumbs-trash-test.txt");
        write(&f, 1);
        remove(&f, Method::Trash).unwrap();
        assert!(!f.exists());
    }

    #[test]
    fn running_bundle_is_skipped_at_clean_time() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("com.google.Chrome");
        write(&a.join("x"), 3);
        let scan = ScanResult {
            scanned_at: 0,
            categories: vec![CategoryResult {
                id: "user_cache".into(), name: "".into(), grade: Grade::A, method: Method::Rm, total_bytes: 3,
                items: vec![Item { path: a.to_string_lossy().into_owned(), bytes: 3, modified: None, note: None, bundle: Some("com.google.Chrome".into()), manual: false }],
                permission_denied: 0, skipped_running: vec![],
            }],
        };
        let snap = Snapshot::from_scan(&scan);
        let mut running = std::collections::HashSet::new();
        running.insert("com.google.Chrome".to_string());
        let r = clean(&snap, &sel("user_cache", &[&a]), d.path(), &running, &mut |_| {}).unwrap();
        assert_eq!(r.skipped[0].reason, "running");
        assert!(a.exists());
        assert_eq!(r.freed_bytes, 0);
    }

    #[test]
    fn method_none_is_rejected() {
        let d = tempfile::tempdir().unwrap();
        let big = d.path().join("big");
        write(&big, 1);
        let snap = snap_with("large_files", Grade::C, Method::None, &[(&big, 1)]);
        let r = clean(&snap, &sel("large_files", &[&big]), d.path(), &Default::default(), &mut |_| {});
        assert_eq!(r.unwrap_err(), CleanError::MethodNone("large_files".into()));
        assert!(big.exists());
    }

    #[test]
    fn missing_file_is_recorded_as_failed_and_continues() {
        let d = tempfile::tempdir().unwrap();
        let gone = d.path().join("gone");
        let a = d.path().join("a");
        write(&a, 2);
        let snap = snap_with("logs", Grade::A, Method::Rm, &[(&gone, 9), (&a, 2)]);
        let r = clean(&snap, &sel("logs", &[&gone, &a]), d.path(), &Default::default(), &mut |_| {}).unwrap();
        assert_eq!(r.failed.len(), 1);
        assert_eq!(r.freed_bytes, 2);
        assert!(!a.exists());
    }
}
