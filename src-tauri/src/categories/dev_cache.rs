use std::path::{Path, PathBuf};

use super::{empty_result, item_for, push_item, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

/// (도구명, home 기준 상대 경로)
const TOOLS: &[(&str, &str)] = &[
    ("npm", ".npm/_cacache"),
    ("yarn", "Library/Caches/Yarn"),
    ("pnpm", "Library/pnpm/store"),
    ("pip", "Library/Caches/pip"),
    ("gradle", ".gradle/caches"),
    ("cocoapods", "Library/Caches/CocoaPods"),
    ("xcode-deriveddata", "Library/Developer/Xcode/DerivedData"),
    ("simulator", "Library/Developer/CoreSimulator/Caches"),
    ("homebrew", "Library/Caches/Homebrew"),
];

pub struct DevCache;

impl Category for DevCache {
    fn id(&self) -> &'static str { "dev_cache" }
    fn name(&self) -> &'static str { "개발 캐시" }
    fn grade(&self) -> Grade { Grade::A }
    fn method(&self) -> Method { Method::Rm }

    fn owned_paths(&self, home: &Path) -> Vec<PathBuf> {
        TOOLS.iter().map(|(_, rel)| home.join(rel)).collect()
    }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        for (tool, rel) in TOOLS {
            let p = ctx.home.join(rel);
            if !p.exists() {
                continue;
            }
            if let Some(mut item) = item_for(&p, ctx, &mut result) {
                item.note = Some(tool.to_string());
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

    #[test]
    fn lists_existing_tool_caches_only() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join(".npm/_cacache/x"), 5);
        write(&d.path().join(".gradle/caches/y"), 7);
        let r = DevCache.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 2);
        let notes: Vec<&str> = r.items.iter().map(|i| i.note.as_deref().unwrap()).collect();
        assert_eq!(notes, vec!["npm", "gradle"]);
        assert_eq!(r.total_bytes, 12);
    }

    #[test]
    fn excluded_in_ctx_does_not_hide_own_paths() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join(".npm/_cacache/x"), 5);
        let mut ctx = ctx_for(&d);
        ctx.excluded = DevCache.owned_paths(d.path());
        assert_eq!(DevCache.scan(&ctx).total_bytes, 5);
    }

    #[test]
    fn no_tools_installed_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        let r = DevCache.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 0);
        assert!(r.items.is_empty());
    }

    #[test]
    fn owned_paths_cover_caches_subdirs() {
        let home = Path::new("/Users/t");
        let owned = DevCache.owned_paths(home);
        assert!(owned.contains(&home.join("Library/Caches/Homebrew")));
        assert!(owned.contains(&home.join("Library/Caches/Yarn")));
    }
}
