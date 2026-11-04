use std::process::Command;

use super::{add_children, empty_result, Category, ScanCtx};
use crate::fsutil::list_children;
use crate::types::{CategoryResult, Grade, Method};

pub struct Trash;

fn uid() -> String {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

impl Category for Trash {
    fn id(&self) -> &'static str { "trash" }
    fn name(&self) -> &'static str { "휴지통" }
    fn grade(&self) -> Grade { Grade::A }
    fn method(&self) -> Method { Method::Rm }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        add_children(&ctx.home.join(".Trash"), ctx, &mut result);
        let uid = uid();
        if !uid.is_empty() {
            for vol in list_children(std::path::Path::new("/Volumes")) {
                add_children(&vol.join(".Trashes").join(&uid), ctx, &mut result);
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
    fn trash_lists_home_trash_children() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join(".Trash/a"), 1);
        write(&d.path().join(".Trash/b/c"), 2);
        let r = Trash.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.total_bytes, 3);
    }
}
