use super::{items_from_children, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

pub struct XcodeArchives;

impl Category for XcodeArchives {
    fn id(&self) -> &'static str { "xcode_archives" }
    fn name(&self) -> &'static str { "Xcode 아카이브" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        items_from_children(&ctx.home.join("Library/Developer/Xcode/Archives"), ctx, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};

    #[test]
    fn missing_root_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        let r = XcodeArchives.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 0);
        assert_eq!(r.grade, Grade::B);
        assert_eq!(r.method, Method::Trash);
    }

    #[test]
    fn lists_date_folders() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Developer/Xcode/Archives/2026-01-01/a.xcarchive/x"), 9);
        let r = XcodeArchives.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 1);
        assert_eq!(r.total_bytes, 9);
    }
}
