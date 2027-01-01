use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum Grade {
    A,
    B,
    C,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Rm,
    Trash,
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub path: String,
    pub bytes: u64,
    /// unix 초
    pub modified: Option<i64>,
    pub note: Option<String>,
    /// 연관 앱 번들 ID (삭제 시점 실행 중 재확인용)
    #[serde(default)]
    pub bundle: Option<String>,
    /// 카테고리 일괄 선택·전체 선택에서 제외. 직접 골라야만 선택
    #[serde(default)]
    pub manual: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CategoryResult {
    pub id: String,
    pub name: String,
    pub grade: Grade,
    pub method: Method,
    pub total_bytes: u64,
    pub items: Vec<Item>,
    pub permission_denied: u32,
    pub skipped_running: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ScanResult {
    pub scanned_at: i64,
    pub categories: Vec<CategoryResult>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Selection {
    pub category: String,
    pub paths: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Failure {
    pub path: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub trashed_bytes: u64,
    pub failed: Vec<Failure>,
    pub skipped: Vec<Failure>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DiskUsage {
    pub total: u64,
    pub free: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Battery {
    pub percent: u8,
    /// "charging" | "discharging" | "charged" | "unknown"
    pub state: String,
    pub remaining_min: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SystemStats {
    pub disk: DiskUsage,
    pub mem_total: u64,
    pub mem_used: u64,
    pub cpu_load: f32,
    pub battery: Option<Battery>,
    pub net_up_bps: u64,
    pub net_down_bps: u64,
    pub cpu_temp: Option<f32>,
    pub charge_watts: Option<f32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ScanProgress {
    pub category: String,
    /// "running" | "done" | "error"
    pub status: String,
    pub bytes: u64,
    pub count: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CleanProgress {
    pub done: u32,
    pub total: u32,
    pub bytes_freed: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_and_method_serialize_as_spec() {
        assert_eq!(serde_json::to_string(&Grade::A).unwrap(), "\"A\"");
        assert_eq!(serde_json::to_string(&Method::Trash).unwrap(), "\"trash\"");
    }
}
