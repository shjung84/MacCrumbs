use std::path::Path;

use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::safety::is_running;
use crate::types::{CategoryResult, Grade, Method};

pub struct UserCache;

impl Category for UserCache {
    fn id(&self) -> &'static str { "user_cache" }
    fn name(&self) -> &'static str { "유저 캐시" }
    fn grade(&self) -> Grade { Grade::A }
    fn method(&self) -> Method { Method::Rm }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        let dir: &Path = &ctx.home.join("Library/Caches");
        for child in children(dir, &mut result) {
            let name = child.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if ctx.is_excluded(&child) {
                continue;
            }
            if is_running(&name, &ctx.running) {
                result.skipped_running.push(child.to_string_lossy().into_owned());
                continue;
            }
            if let Some(mut item) = item_for(&child, ctx, &mut result) {
                if name.matches('.').count() >= 2 {
                    item.bundle = Some(name.clone());
                }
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
    fn excludes_owned_by_other_categories_and_running() {
        let d = tempfile::tempdir().unwrap();
        let caches = d.path().join("Library/Caches");
        write(&caches.join("Yarn/a"), 10);
        write(&caches.join("Foo/a"), 20);
        write(&caches.join("com.google.Chrome/a"), 30);
        let mut ctx = ctx_for(&d);
        ctx.excluded.push(caches.join("Yarn"));
        ctx.running.insert("com.google.Chrome".into());
        let r = UserCache.scan(&ctx);
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["Foo"]);
        assert_eq!(r.total_bytes, 20);
        assert_eq!(r.skipped_running, vec![caches.join("com.google.Chrome").to_string_lossy()]);
    }

    #[test]
    fn items_carry_folder_name_as_bundle() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Caches/com.foo.App/a"), 1);
        let r = UserCache.scan(&ctx_for(&d));
        assert_eq!(r.items[0].bundle.as_deref(), Some("com.foo.App"));
    }

    #[test]
    fn ancestor_of_owned_path_is_excluded_too() {
        let d = tempfile::tempdir().unwrap();
        let caches = d.path().join("Library/Caches");
        write(&caches.join("Google/Chrome/Default/Cache/a"), 10);
        write(&caches.join("Google/Other/b"), 1);
        write(&caches.join("Foo/a"), 20);
        let mut ctx = ctx_for(&d);
        ctx.excluded.push(caches.join("Google/Chrome/Default/Cache"));
        let r = UserCache.scan(&ctx);
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["Foo"]);
    }
}
