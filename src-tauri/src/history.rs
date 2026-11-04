use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::types::Method;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub time: i64,
    pub category: String,
    pub path: String,
    pub bytes: u64,
    pub method: Method,
    /// "ok" | "failed: <reason>"
    pub result: String,
}

pub fn history_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("history")
}

/// YYYY-MM-DD.jsonl (로컬 날짜) 에 한 줄 추가
pub fn append(app_data_dir: &Path, e: &HistoryEntry) -> io::Result<()> {
    let dir = history_dir(app_data_dir);
    std::fs::create_dir_all(&dir)?;
    let name = format!("{}.jsonl", chrono::Local::now().format("%Y-%m-%d"));
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(name))?;
    let line = serde_json::to_string(e).map_err(io::Error::other)?;
    writeln!(f, "{line}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_line_is_valid_json_with_fields() {
        let d = tempfile::tempdir().unwrap();
        let e = HistoryEntry {
            time: 1_700_000_000,
            category: "user_cache".into(),
            path: "/x/y".into(),
            bytes: 42,
            method: Method::Rm,
            result: "ok".into(),
        };
        append(d.path(), &e).unwrap();
        let files = std::fs::read_dir(history_dir(d.path())).unwrap().count();
        assert_eq!(files, 1);
        let file = std::fs::read_dir(history_dir(d.path())).unwrap().next().unwrap().unwrap();
        assert!(file.file_name().to_string_lossy().ends_with(".jsonl"));
        let text = std::fs::read_to_string(file.path()).unwrap();
        let v: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        assert_eq!(v["category"], "user_cache");
        assert_eq!(v["path"], "/x/y");
        assert_eq!(v["result"], "ok");
        assert_eq!(v["method"], "rm");
    }
}
