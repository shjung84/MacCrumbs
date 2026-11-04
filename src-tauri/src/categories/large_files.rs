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
    fn grade(&self) -> Grade { Grade::C }
    fn method(&self) -> Method { Method::None }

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
            result.items.push(Item {
                path: e.path().to_string_lossy().into_owned(),
                bytes: m.len(),
                modified: mtime(e.path()).map(to_unix),
                note: None,
                bundle: None,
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
        assert_eq!(r.grade, Grade::C);
        assert_eq!(r.method, Method::None);
    }
}
