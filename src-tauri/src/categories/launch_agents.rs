use std::path::Path;

use super::{children, empty_result, item_for, push_item, Category, ScanCtx};
use crate::types::{CategoryResult, Grade, Method};

pub struct LaunchAgents;

/// Program 또는 ProgramArguments[0]. 파싱 실패면 None
fn program_of(plist_path: &Path) -> Option<String> {
    let v = plist::Value::from_file(plist_path).ok()?;
    let dict = v.as_dictionary()?;
    if let Some(p) = dict.get("Program").and_then(|v| v.as_string()) {
        return Some(p.to_string());
    }
    dict.get("ProgramArguments")?
        .as_array()?
        .first()?
        .as_string()
        .map(str::to_string)
}

/// 절대경로이고 NotFound 일 때만 깨진 것으로 판정 (PATH 검색 명령·EPERM 은 제외)
fn is_missing_absolute(prog: &Path) -> bool {
    prog.is_absolute()
        && matches!(std::fs::symlink_metadata(prog), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

impl Category for LaunchAgents {
    fn id(&self) -> &'static str { "launch_agents" }
    fn name(&self) -> &'static str { "깨진 시작 항목" }
    fn grade(&self) -> Grade { Grade::B }
    fn method(&self) -> Method { Method::Trash }

    fn scan(&self, ctx: &ScanCtx) -> CategoryResult {
        let mut result = empty_result(self);
        for p in children(&ctx.home.join("Library/LaunchAgents"), &mut result) {
            if p.extension().and_then(|e| e.to_str()) != Some("plist") {
                continue;
            }
            let Some(prog) = program_of(&p) else { continue };
            if !is_missing_absolute(Path::new(&prog)) {
                continue;
            }
            if let Some(mut item) = item_for(&p, ctx, &mut result) {
                item.note = Some(prog);
                push_item(&mut result, item);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::test_util::ctx_for;

    fn agent(dir: &Path, name: &str, key: &str, v: plist::Value) {
        std::fs::create_dir_all(dir).unwrap();
        let mut dict = plist::Dictionary::new();
        dict.insert("Label".into(), plist::Value::String(name.into()));
        dict.insert(key.into(), v);
        plist::Value::Dictionary(dict).to_file_xml(dir.join(format!("{name}.plist"))).unwrap();
    }

    #[test]
    fn relative_program_is_not_broken() {
        let d = tempfile::tempdir().unwrap();
        let la = d.path().join("Library/LaunchAgents");
        agent(&la, "bash", "ProgramArguments", plist::Value::Array(vec!["bash".into(), "-c".into(), "true".into()]));
        agent(&la, "py", "Program", "python3".into());
        assert!(LaunchAgents.scan(&ctx_for(&d)).items.is_empty());
    }

    #[test]
    fn broken_agent_detected() {
        let d = tempfile::tempdir().unwrap();
        let la = d.path().join("Library/LaunchAgents");
        agent(&la, "ok", "ProgramArguments", plist::Value::Array(vec!["/bin/ls".into()]));
        agent(&la, "broken", "Program", "/nonexistent/x".into());
        std::fs::write(la.join("garbage.plist"), b"not a plist").unwrap();
        let r = LaunchAgents.scan(&ctx_for(&d));
        let names: Vec<&str> = r.items.iter().map(|i| i.path.rsplit('/').next().unwrap()).collect();
        assert_eq!(names, vec!["broken.plist"]);
    }
}
