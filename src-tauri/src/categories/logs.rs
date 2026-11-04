use super::{add_children, children, empty_result, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

pub struct Logs;

impl Category for Logs {
    fn id(&self) -> &'static str { "logs" }
    fn name(&self) -> &'static str { "로그" }
    fn grade(&self) -> Grade { Grade::A }
    fn method(&self) -> Method { Method::Rm }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        add_children(&ctx.home.join("Library/Logs"), ctx, &mut result);
        for container in children(&ctx.home.join("Library/Containers"), &mut result) {
            add_children(&container.join("Data/Library/Logs"), ctx, &mut result);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::{ctx_for, write};

    #[test]
    fn logs_include_container_logs() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("Library/Logs/a"), 1);
        write(&d.path().join("Library/Containers/x/Data/Library/Logs/b"), 2);
        let r = Logs.scan(&ctx_for(&d));
        assert_eq!(r.total_bytes, 3);
        assert_eq!(r.items.len(), 2);
    }
}
