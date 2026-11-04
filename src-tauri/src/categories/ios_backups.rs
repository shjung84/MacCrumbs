use std::path::Path;

use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

pub struct IosBackups;

fn device_name(backup: &Path) -> Option<String> {
    let v = plist::Value::from_file(backup.join("Info.plist")).ok()?;
    v.as_dictionary()?.get("Device Name")?.as_string().map(str::to_string)
}

impl Category for IosBackups {
    fn id(&self) -> &'static str { "ios_backups" }
    fn name(&self) -> &'static str { "iOS 백업" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        let root = ctx.home.join("Library/Application Support/MobileSync/Backup");
        for b in children(&root, &mut result) {
            if let Some(mut item) = item_for(&b, ctx, &mut result) {
                item.note = device_name(&b);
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
    fn missing_root_gives_empty() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(IosBackups.scan(&ctx_for(&d)).total_bytes, 0);
    }

    #[test]
    fn ios_backup_note_is_device_name() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("Library/Application Support/MobileSync/Backup/abc");
        write(&b.join("Manifest.db"), 100);
        let mut dict = plist::Dictionary::new();
        dict.insert("Device Name".into(), plist::Value::String("JSH iPhone".into()));
        plist::Value::Dictionary(dict).to_file_xml(b.join("Info.plist")).unwrap();
        let r = IosBackups.scan(&ctx_for(&d));
        assert_eq!(r.items.len(), 1);
        assert_eq!(r.items[0].note.as_deref(), Some("JSH iPhone"));
    }
}
