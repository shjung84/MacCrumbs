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
            if is_running(bundle, &ctx.running) {
                result.skipped_running.push(root.to_string_lossy().into_owned());
                continue;
            }
            for child in children(&root, &mut result) {
                if let Some(mut item) = item_for(&child, ctx, &mut result) {
                    item.note = Some(app.to_string());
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
    fn running_capcut_is_skipped() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Movies/CapCut/User Data/Cache/SmartCrop/a.mp4"), 100);
        let mut ctx = ctx_for(&d);
        ctx.running.insert("com.lemon.lvoverseas".into());
        let r = MediaCache.scan(&ctx);
        assert!(r.items.is_empty());
        assert_eq!(r.skipped_running.len(), 1);
        assert_eq!(r.total_bytes, 0);
    }

    #[test]
    fn missing_capcut_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        let r = MediaCache.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 0);
        assert!(r.items.is_empty() && r.skipped_running.is_empty());
    }
}
