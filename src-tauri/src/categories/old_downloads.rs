use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::fsutil::{birthtime, mtime, newest_mtime};
use crate::types::{CategoryResult, Grade, Method};

const NINETY_DAYS: Duration = Duration::from_secs(90 * 86_400);

pub struct OldDownloads;

fn older_than(t: Option<SystemTime>, cutoff: SystemTime) -> bool {
    t.map(|t| t < cutoff).unwrap_or(false)
}

/// 파일: mtime·birthtime 모두 cutoff 이전. 폴더: 재귀 max(mtime)·birthtime 모두 이전
fn is_old(p: &Path, cutoff: SystemTime) -> bool {
    let is_dir = std::fs::metadata(p).map(|m| m.is_dir()).unwrap_or(false);
    let last = if is_dir { newest_mtime(p) } else { mtime(p) };
    older_than(last, cutoff) && older_than(birthtime(p), cutoff)
}

impl Category for OldDownloads {
    fn id(&self) -> &'static str { "old_downloads" }
    fn name(&self) -> &'static str { "오래된 다운로드" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        let Some(cutoff) = ctx.now.checked_sub(NINETY_DAYS) else {
            return result;
        };
        for p in children(&ctx.home.join("Downloads"), &mut result) {
            if p.file_name().map(|n| n == ".DS_Store").unwrap_or(false) {
                continue;
            }
            if !is_old(&p, cutoff) {
                continue;
            }
            if let Some(item) = item_for(&p, ctx, &mut result) {
                push_item(&mut result, item);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};
    use std::time::{Duration, SystemTime};

    const DAY: u64 = 86_400;

    fn set_mtime(p: &Path, t: SystemTime) {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(t).unwrap();
    }

    // birthtime 은 생성 시각이라 now 를 미래로 옮겨 둘 다 90일을 넘기게 함
    fn ctx_in_future(d: &tempfile::TempDir, days: u64) -> ScanCtx {
        let mut ctx = ctx_for(d);
        ctx.now = SystemTime::now() + Duration::from_secs(days * DAY);
        ctx
    }

    #[test]
    fn old_file_is_candidate_recent_file_is_not() {
        let d = tempfile::tempdir().unwrap();
        let dl = d.path().join("Downloads");
        write(&dl.join("f_old"), 1);
        write(&dl.join("f_new"), 1);
        write(&dl.join(".DS_Store"), 1);
        let ctx = ctx_in_future(&d, 100);
        set_mtime(&dl.join("f_new"), ctx.now - Duration::from_secs(10 * DAY));
        let r = OldDownloads.scan(&ctx);
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["f_old"]);
    }

    #[test]
    fn folder_with_recent_child_is_not_candidate() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("Downloads/dir");
        write(&dir.join("old"), 1);
        write(&dir.join("new"), 1);
        let ctx = ctx_in_future(&d, 100);
        set_mtime(&dir.join("new"), ctx.now - Duration::from_secs(DAY));
        assert!(OldDownloads.scan(&ctx).items.is_empty());
    }

    #[test]
    fn recent_now_means_nothing_is_old() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Downloads/x"), 1);
        assert!(OldDownloads.scan(&ctx_for(&d)).items.is_empty());
    }
}
