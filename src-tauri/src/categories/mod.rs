pub mod app_leftovers;
pub mod browser_cache;
pub mod dev_cache;
pub mod ios_backups;
pub mod large_files;
pub mod launch_agents;
pub mod logs;
pub mod mail_attachments;
pub mod media_cache;
pub mod old_downloads;
pub mod trash;
pub mod user_cache;
pub mod xcode_archives;
#[cfg(test)]
mod test_util;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::fsutil::{entry_size, mtime, to_unix};
use crate::safety::{is_symlink, running_bundle_ids, Blacklist};
use crate::types::{CategoryResult, Grade, Item, Method};

pub struct ScanCtx {
    pub home: PathBuf,
    pub blacklist: Blacklist,
    pub running: HashSet<String>,
    /// user_cache 가 제외할 경로 (다른 카테고리 소유)
    pub excluded: Vec<PathBuf>,
    pub now: SystemTime,
}

impl ScanCtx {
    pub fn new(home: PathBuf) -> Self {
        let blacklist = Blacklist::for_home(&home);
        Self {
            home,
            blacklist,
            running: running_bundle_ids(),
            excluded: vec![],
            now: SystemTime::now(),
        }
    }

    /// p 가 제외 경로와 같거나 하위, 또는 제외 경로를 품고 있음 (user_cache 전용)
    pub fn is_excluded(&self, p: &Path) -> bool {
        self.excluded.iter().any(|e| p.starts_with(e) || e.starts_with(p))
    }
}

pub trait Category: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn grade(&self) -> Grade;
    fn method(&self) -> Method;
    /// 이 카테고리가 소유하는 경로. user_cache 제외 목록으로 쓰임
    fn owned_paths(&self, _home: &Path) -> Vec<PathBuf> {
        vec![]
    }
    fn scan(&self, ctx: &ScanCtx) -> CategoryResult;
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// 스펙 5장 순서
pub fn all_categories() -> Vec<Box<dyn Category>> {
    vec![
        Box::new(user_cache::UserCache),
        Box::new(logs::Logs),
        Box::new(dev_cache::DevCache),
        Box::new(xcode_archives::XcodeArchives),
        Box::new(media_cache::MediaCache),
        Box::new(trash::Trash),
        Box::new(browser_cache::BrowserCache),
        Box::new(mail_attachments::MailAttachments),
        Box::new(ios_backups::IosBackups),
        Box::new(old_downloads::OldDownloads),
        Box::new(app_leftovers::AppLeftovers::default_for(&home_dir())),
        Box::new(launch_agents::LaunchAgents),
        Box::new(large_files::LargeFiles::default()),
    ]
}

/// excluded = dev_cache + browser_cache 의 owned_paths
pub fn build_ctx(home: PathBuf) -> ScanCtx {
    let mut ctx = ScanCtx::new(home);
    let excluded: Vec<PathBuf> = all_categories()
        .iter()
        .filter(|c| c.id() == "dev_cache" || c.id() == "browser_cache")
        .flat_map(|c| c.owned_paths(&ctx.home))
        .collect();
    ctx.excluded = excluded;
    ctx
}

pub fn empty_result(c: &dyn Category) -> CategoryResult {
    CategoryResult {
        id: c.id().to_string(),
        name: c.name().to_string(),
        grade: c.grade(),
        method: c.method(),
        total_bytes: 0,
        items: vec![],
        permission_denied: 0,
        skipped_running: vec![],
    }
}

/// 경로 하나를 Item 으로. 링크·블랙리스트면 None
pub fn item_for(p: &Path, ctx: &ScanCtx, result: &mut CategoryResult) -> Option<Item> {
    if is_symlink(p) || ctx.blacklist.is_blocked(p) {
        return None;
    }
    let size = entry_size(p, &ctx.blacklist);
    result.permission_denied += size.permission_denied;
    Some(Item {
        path: p.to_string_lossy().into_owned(),
        bytes: size.bytes,
        modified: mtime(p).map(to_unix),
        note: None,
        bundle: None,
        manual: false,
    })
}

/// dir 의 직계 자식. 권한 오류는 result.permission_denied 에 집계, 그 외 실패는 빈 벡터
pub fn children(dir: &Path, result: &mut CategoryResult) -> Vec<PathBuf> {
    match std::fs::read_dir(dir) {
        Ok(rd) => {
            let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            v.sort();
            v
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            result.permission_denied += 1;
            vec![]
        }
        Err(_) => vec![],
    }
}

pub fn push_item(result: &mut CategoryResult, item: Item) {
    result.total_bytes += item.bytes;
    result.items.push(item);
}

/// dir 의 직계 자식 각각을 Item 으로
pub fn items_from_children(dir: &Path, ctx: &ScanCtx, c: &dyn Category) -> CategoryResult {
    let mut result = empty_result(c);
    add_children(dir, ctx, &mut result);
    result
}

/// 기존 result 에 dir 직계 자식 추가
pub fn add_children(dir: &Path, ctx: &ScanCtx, result: &mut CategoryResult) {
    for child in children(dir, result) {
        if let Some(item) = item_for(&child, ctx, result) {
            push_item(result, item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Dummy;
    impl Category for Dummy {
        fn id(&self) -> &'static str { "dummy" }
        fn name(&self) -> &'static str { "더미" }
        fn grade(&self) -> Grade { Grade::A }
        fn method(&self) -> Method { Method::Rm }
        fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
            items_from_children(&ctx.home.join("c"), ctx, self)
        }
    }

    fn write(p: &Path, n: usize) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![0u8; n]).unwrap();
    }

    // c/x(10B), c/y/(dir, 20B), c/link
    fn fixture() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("c/x"), 10);
        write(&d.path().join("c/y/inner"), 20);
        std::os::unix::fs::symlink(d.path().join("c/y"), d.path().join("c/link")).unwrap();
        d
    }

    fn ctx_for(d: &tempfile::TempDir) -> ScanCtx {
        let mut ctx = ScanCtx::new(d.path().to_path_buf());
        ctx.running.clear();
        ctx
    }

    #[test]
    fn items_from_children_lists_direct_children_with_sizes() {
        let d = fixture();
        let r = Dummy.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.total_bytes, 30);
        assert_eq!(r.id, "dummy");
        assert_eq!(r.grade, Grade::A);
    }

    #[test]
    fn unreadable_root_counts_permission_denied() {
        if unsafe { getuid() } == 0 { return; }
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("c");
        write(&c.join("x"), 1);
        fs::set_permissions(&c, fs::Permissions::from_mode(0o000)).unwrap();
        let r = Dummy.scan(&ctx_for(&d));
        fs::set_permissions(&c, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(r.permission_denied, 1);
        assert!(r.items.is_empty());
    }
    unsafe extern "C" { fn getuid() -> u32; }

    #[test]
    fn missing_dir_gives_empty_result() {
        let d = tempfile::tempdir().unwrap();
        let r = Dummy.scan(&ctx_for(&d));
        assert_eq!(r.items, vec![]);
        assert_eq!(r.total_bytes, 0);
        assert_eq!(r.permission_denied, 0);
    }

    #[test]
    fn registry_has_thirteen_in_spec_order() {
        let ids: Vec<&str> = all_categories().iter().map(|c| c.id()).collect();
        assert_eq!(
            ids,
            vec![
                "user_cache", "logs", "dev_cache", "xcode_archives", "media_cache", "trash", "browser_cache",
                "mail_attachments", "ios_backups", "old_downloads", "app_leftovers",
                "launch_agents", "large_files"
            ]
        );
    }
}
