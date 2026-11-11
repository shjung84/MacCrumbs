use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::safety::is_running;
use crate::types::{CategoryResult, Grade, Method};

/// (앱 이름, 번들 ID, home 기준 캐시 폴더). 하위 폴더 단위로 항목화
const EDITORS: &[(&str, &str, &str)] = &[("CapCut", "com.lemon.lvoverseas", "Movies/CapCut/User Data/Cache")];

pub struct MediaCache;

impl Category for MediaCache {
    fn id(&self) -> &'static str { "media_cache" }
    fn name(&self) -> &'static str { "영상 편집 캐시" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        for (app, bundle, rel) in EDITORS {
            let root = ctx.home.join(rel);
            if !root.exists() {
                continue;
            }
            // 실행 중에도 목록엔 표시. 실제 삭제는 cleaner 가 실행 중 번들 건너뜀
            let note = if is_running(bundle, &ctx.running) { format!("{app} 실행 중 · 종료 후 정리") } else { app.to_string() };
            for child in children(&root, &mut result) {
                if let Some(mut item) = item_for(&child, ctx, &mut result) {
                    item.note = Some(note.clone());
                    item.bundle = Some(bundle.to_string());
                    push_item(&mut result, item);
                }
            }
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
    fn lists_capcut_cache_subfolders_with_note() {
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("Movies/CapCut/User Data/Cache");
        write(&c.join("SmartCrop/a.mp4"), 100);
        write(&c.join("audioWave/w"), 7);
        write(&d.path().join("Movies/CapCut/User Data/Projects/p/draft.json"), 50);
        let r = MediaCache.scan(&ctx_for(&d));
        assert_eq!(r.grade, Grade::B);
        assert_eq!(r.method, Method::Trash);
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.total_bytes, 107);
        assert!(r.items.iter().all(|i| i.note.as_deref() == Some("CapCut")));
        assert!(r.items.iter().all(|i| i.bundle.as_deref() == Some("com.lemon.lvoverseas")));
    }

    #[test]
    fn running_capcut_still_lists_items_with_note() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Movies/CapCut/User Data/Cache/SmartCrop/a.mp4"), 100);
        let mut ctx = ctx_for(&d);
        ctx.running.insert("com.lemon.lvoverseas".into());
        let r = MediaCache.scan(&ctx);
        assert_eq!(r.items.len(), 1);
        assert_eq!(r.total_bytes, 100);
        assert!(r.skipped_running.is_empty());
        assert_eq!(r.items[0].note.as_deref(), Some("CapCut 실행 중 · 종료 후 정리"));
        assert_eq!(r.items[0].bundle.as_deref(), Some("com.lemon.lvoverseas"));
    }

    #[test]
    fn missing_capcut_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        let r = MediaCache.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 0);
        assert!(r.items.is_empty() && r.skipped_running.is_empty());
    }
}
