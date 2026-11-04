use super::{add_children, children, empty_result, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

pub struct MailAttachments;

impl Category for MailAttachments {
    fn id(&self) -> &'static str { "mail_attachments" }
    fn name(&self) -> &'static str { "메일 첨부 캐시" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        for v in children(&ctx.home.join("Library/Mail"), &mut result) {
            let is_version = v
                .file_name()
                .map(|n| n.to_string_lossy().starts_with('V'))
                .unwrap_or(false);
            if is_version {
                add_children(&v.join("MailData/Attachments"), ctx, &mut result);
            }
        }
        add_children(
            &ctx.home.join("Library/Containers/com.apple.mail/Data/Library/Mail Downloads"),
            ctx,
            &mut result,
        );
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};

    #[test]
    fn missing_root_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(MailAttachments.scan(&ctx_for(&d)).total_bytes, 0);
    }

    #[test]
    fn lists_attachments_and_downloads() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Mail/V10/MailData/Attachments/1/a.pdf"), 3);
        write(&d.path().join("Library/Containers/com.apple.mail/Data/Library/Mail Downloads/b.pdf"), 4);
        let r = MailAttachments.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.total_bytes, 7);
    }
}
