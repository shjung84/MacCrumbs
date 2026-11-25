use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::safety::is_running;
use crate::types::{CategoryResult, Grade, Method};

/// (앱 이름, 번들 ID, home 기준 캐시 폴더). 하위 폴더 단위로 항목화
const EDITORS: &[(&str, &str, &str)] = &[("CapCut", "com.lemon.lvoverseas", "Movies/CapCut/User Data/Cache")];

/// 내 영상에서 만들어진 찌꺼기. 지우면 편집할 때 다시 생성. 그 외 폴더는 내려받은 리소스로 취급
const RESIDUE: &[&str] = &[
    "SmartCrop",
    "agencycache",
    "audioWave",
    "frameThumbnail",
    "segmentPrerenderCache",
    "prerender",
    "MotionBlurCache",
    "matting",
    "AIInpaintingMask",
    "AIInpaintingSmartSelect",
    "AIAvatarFrameCache",
    "AlgorithmCache",
    "VideoAlgorithm",
    "streamingEdit",
    "TextEditorExport",
];

pub fn is_residue(name: &str) -> bool {
    RESIDUE.contains(&name)
}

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
            let running = is_running(bundle, &ctx.running);
            for child in children(&root, &mut result) {
                let name = child.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let residue = is_residue(&name);
                if let Some(mut item) = item_for(&child, ctx, &mut result) {
                    // 빈 폴더는 지울 것 없음
                    if item.bytes == 0 {
                        continue;
                    }
                    let kind = if residue { "영상 찌꺼기" } else { "리소스 · 지우면 다시 다운로드" };
                    item.note = Some(if running { format!("{app} 실행 중 · {kind}") } else { format!("{app} · {kind}") });
                    item.manual = !residue;
                    item.bundle = Some(bundle.to_string());
                    push_item(&mut result, item);
                }
            }
        }
        // 찌꺼기 먼저, 그 안에서 큰 순서
        result.items.sort_by(|a, b| a.manual.cmp(&b.manual).then(b.bytes.cmp(&a.bytes)));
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
        assert!(r.items.iter().all(|i| i.note.as_deref().unwrap().starts_with("CapCut · ")));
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
        assert_eq!(r.items[0].note.as_deref(), Some("CapCut 실행 중 · 영상 찌꺼기"));
        assert_eq!(r.items[0].bundle.as_deref(), Some("com.lemon.lvoverseas"));
    }

    #[test]
    fn residue_first_and_resources_are_manual() {
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("Movies/CapCut/User Data/Cache");
        write(&c.join("effect/e.bin"), 500);
        write(&c.join("SmartCrop/a.mp4"), 100);
        write(&c.join("audioWave/w"), 7);
        std::fs::create_dir_all(c.join("prerender")).unwrap();
        let r = MediaCache.scan(&ctx_for(&d));
        let got: Vec<(String, bool)> = r
            .items
            .iter()
            .map(|i| (std::path::Path::new(&i.path).file_name().unwrap().to_string_lossy().into_owned(), i.manual))
            .collect();
        assert_eq!(got, vec![("SmartCrop".into(), false), ("audioWave".into(), false), ("effect".into(), true)]);
        assert_eq!(r.items[2].note.as_deref(), Some("CapCut · 리소스 · 지우면 다시 다운로드"));
    }

    #[test]
    fn missing_capcut_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        let r = MediaCache.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 0);
        assert!(r.items.is_empty() && r.skipped_running.is_empty());
    }
}
