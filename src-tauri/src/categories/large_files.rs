use walkdir::WalkDir;

use super::{empty_result, Category, ScanCtx};
use crate::fsutil::{mtime, to_unix};
use crate::types::{CategoryResult, Grade, Item, Method};

pub struct LargeFiles {
    pub threshold: u64,
}

impl Default for LargeFiles {
    fn default() -> Self {
        Self { threshold: 1 << 30 }
    }
}

impl Category for LargeFiles {
    fn id(&self) -> &'static str { "large_files" }
    fn name(&self) -> &'static str { "대용량 파일" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        let mut it = WalkDir::new(&ctx.home).follow_links(false).into_iter();
        while let Some(entry) = it.next() {
            let Ok(e) = entry else { continue };
            let ft = e.file_type();
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if e.depth() > 0 && ctx.blacklist.is_blocked(e.path()) {
                    it.skip_current_dir();
                }
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if m.len() < self.threshold {
                continue;
            }
            result.total_bytes += m.len();
            let app_data = e.path().starts_with(ctx.home.join("Library")) || e.path().starts_with(ctx.home.join(".android"));
            result.items.push(Item {
                path: e.path().to_string_lossy().into_owned(),
                bytes: m.len(),
                modified: mtime(e.path()).map(to_unix),
                note: app_data.then(|| "앱 데이터".to_string()),
                bundle: None,
                manual: false,
            });
        }
        result.items.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};

    #[test]
    fn finds_files_over_threshold_sorted_desc() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a"), 150);
        write(&d.path().join("deep/b"), 300);
        write(&d.path().join("c"), 50);
        write(&d.path().join("Documents/d"), 500);
        let r = LargeFiles { threshold: 100 }.scan(&ctx_for(&d));
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["b", "a"]);
        assert_eq!(r.total_bytes, 450);
        assert_eq!(r.grade, Grade::B);
        assert_eq!(r.method, Method::Trash);
    }

    #[test]
    fn marks_library_files_as_app_data() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Application Support/X/disk.img"), 200);
        write(&d.path().join("Downloads/clip.mov"), 200);
        let r = LargeFiles { threshold: 100 }.scan(&ctx_for(&d));
        let note = |name: &str| r.items.iter().find(|i| i.path.ends_with(name)).unwrap().note.clone();
        assert_eq!(note("disk.img").as_deref(), Some("앱 데이터"));
        assert_eq!(note("clip.mov"), None);
    }
}
