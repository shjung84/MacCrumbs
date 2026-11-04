use std::path::{Path, PathBuf};

use super::{empty_result, item_for, push_item, Category, ScanCtx};
use crate::fsutil::list_children;
use crate::safety::is_running;
use crate::types::{CategoryResult, Grade, Method};

/// (번들 ID, home 기준 캐시 경로들)
const BROWSERS: &[(&str, &[&str])] = &[
    ("com.google.Chrome", &[
        "Library/Caches/com.google.Chrome",
        "Library/Caches/Google/Chrome/Default/Cache",
        "Library/Caches/Google/Chrome/Default/Code Cache",
        "Library/Application Support/Google/Chrome/Default/Cache",
        "Library/Application Support/Google/Chrome/Default/Code Cache",
    ]),
    ("com.naver.Whale", &[
        "Library/Caches/Naver/Whale/Default/Cache",
        "Library/Caches/Naver/Whale/Default/Code Cache",
        "Library/Application Support/Naver/Whale/Default/Cache",
        "Library/Application Support/Naver/Whale/Default/Code Cache",
    ]),
    ("company.thebrowser.Browser", &[
        "Library/Caches/company.thebrowser.Browser",
        "Library/Caches/Arc/User Data/Default/Cache",
        "Library/Caches/Arc/User Data/Default/Code Cache",
        "Library/Application Support/Arc/User Data/Default/Cache",
        "Library/Application Support/Arc/User Data/Default/Code Cache",
    ]),
    ("com.microsoft.edgemac", &[
        "Library/Caches/com.microsoft.edgemac",
        "Library/Caches/Microsoft Edge/Default/Cache",
        "Library/Caches/Microsoft Edge/Default/Code Cache",
        "Library/Application Support/Microsoft Edge/Default/Cache",
        "Library/Application Support/Microsoft Edge/Default/Code Cache",
    ]),
    ("com.brave.Browser", &[
        "Library/Caches/com.brave.Browser",
        "Library/Caches/BraveSoftware/Brave-Browser/Default/Cache",
        "Library/Caches/BraveSoftware/Brave-Browser/Default/Code Cache",
        "Library/Application Support/BraveSoftware/Brave-Browser/Default/Cache",
        "Library/Application Support/BraveSoftware/Brave-Browser/Default/Code Cache",
    ]),
    ("com.apple.Safari", &["Library/Caches/com.apple.Safari"]),
    ("org.mozilla.firefox", &["Library/Caches/Firefox"]),
];

pub struct BrowserCache;

/// Firefox 는 Profiles/*/cache2 단위
fn firefox_targets(home: &Path) -> Vec<PathBuf> {
    list_children(&home.join("Library/Caches/Firefox/Profiles"))
        .into_iter()
        .map(|p| p.join("cache2"))
        .collect()
}

fn targets_for(bundle: &str, rels: &[&str], home: &Path) -> Vec<PathBuf> {
    if bundle == "org.mozilla.firefox" {
        return firefox_targets(home);
    }
    rels.iter().map(|r| home.join(r)).collect()
}

impl Category for BrowserCache {
    fn id(&self) -> &'static str { "browser_cache" }
    fn name(&self) -> &'static str { "브라우저 캐시" }
    fn grade(&self) -> Grade { Grade::A }
    fn method(&self) -> Method { Method::Rm }

    fn owned_paths(&self, home: &Path) -> Vec<PathBuf> {
        BROWSERS.iter().flat_map(|(_, rels)| rels.iter().map(|r| home.join(r))).collect()
    }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        for (bundle, rels) in BROWSERS {
            for p in targets_for(bundle, rels, &ctx.home) {
                if !p.exists() {
                    continue;
                }
                if is_running(bundle, &ctx.running) {
                    result.skipped_running.push(p.to_string_lossy().into_owned());
                    continue;
                }
                if let Some(mut item) = item_for(&p, ctx, &mut result) {
                    item.bundle = Some(bundle.to_string());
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

    #[test]
    fn running_browser_is_skipped_entirely() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Caches/com.google.Chrome/a"), 10);
        write(&d.path().join("Library/Application Support/Google/Chrome/Default/Cache/b"), 20);
        let mut ctx = ctx_for(&d);
        ctx.running.insert("com.google.Chrome".into());
        let r = BrowserCache.scan(&ctx);
        assert!(r.items.is_empty());
        assert_eq!(r.skipped_running.len(), 2);
        assert_eq!(r.total_bytes, 0);
    }

    #[test]
    fn chrome_and_whale_cache_dirs_under_caches_are_owned() {
        let home = Path::new("/Users/t");
        let owned = BrowserCache.owned_paths(home);
        assert!(owned.contains(&home.join("Library/Caches/Google/Chrome/Default/Cache")));
        assert!(owned.contains(&home.join("Library/Caches/Google/Chrome/Default/Code Cache")));
        assert!(owned.contains(&home.join("Library/Caches/Naver/Whale/Default/Cache")));
    }

    #[test]
    fn items_carry_browser_bundle_id() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Caches/com.apple.Safari/a"), 10);
        let r = BrowserCache.scan(&ctx_for(&d));
        assert_eq!(r.items[0].bundle.as_deref(), Some("com.apple.Safari"));
    }

    #[test]
    fn idle_browser_caches_are_listed() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Caches/com.apple.Safari/a"), 10);
        write(&d.path().join("Library/Caches/Firefox/Profiles/abc.default/cache2/x"), 5);
        let r = BrowserCache.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.total_bytes, 15);
    }
}
