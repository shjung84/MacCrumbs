use std::collections::HashMap;
use std::process::Command;

use serde::Serialize;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct VmPages {
    pub page_size: u64,
    pub free: u64,
    pub active: u64,
    pub inactive: u64,
    pub speculative: u64,
    pub wired: u64,
    pub purgeable: u64,
    pub compressed: u64,
}

/// `vm_stat` 출력 파싱. 페이지 크기 줄이 없으면 None
pub fn parse_vm_stat(text: &str) -> Option<VmPages> {
    let mut v = VmPages::default();
    for line in text.lines() {
        if let Some(rest) = line.split("page size of ").nth(1) {
            v.page_size = rest.split_whitespace().next()?.parse().ok()?;
            continue;
        }
        let Some((key, val)) = line.split_once(':') else { continue };
        let Ok(n) = val.trim().trim_end_matches('.').parse::<u64>() else { continue };
        match key.trim().trim_matches('"') {
            "Pages free" => v.free = n,
            "Pages active" => v.active = n,
            "Pages inactive" => v.inactive = n,
            "Pages speculative" => v.speculative = n,
            "Pages wired down" => v.wired = n,
            "Pages purgeable" => v.purgeable = n,
            "Pages occupied by compressor" => v.compressed = n,
            _ => {}
        }
    }
    (v.page_size > 0).then_some(v)
}

#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct MemoryBreakdown {
    pub total: u64,
    pub available: u64,
    pub active: u64,
    pub wired: u64,
    pub compressed: u64,
}

/// 사용 가능 = free + inactive + speculative + purgeable
pub fn memory_breakdown(v: &VmPages, total: u64) -> MemoryBreakdown {
    let ps = v.page_size;
    MemoryBreakdown {
        total,
        available: (v.free + v.inactive + v.speculative + v.purgeable) * ps,
        active: v.active * ps,
        wired: v.wired * ps,
        compressed: v.compressed * ps,
    }
}

/// "392.44M" / "2.00G" / "512K" → 바이트
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let (num, unit) = s.split_at(s.len().checked_sub(1)?);
    let n: f64 = num.parse().ok()?;
    let mul = match unit {
        "K" => 1024.0,
        "M" => 1024.0 * 1024.0,
        "G" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((n * mul).round() as u64)
}

/// `sysctl vm.swapusage` → (used, total)
pub fn parse_swapusage(text: &str) -> Option<(u64, u64)> {
    let field = |name: &str| -> Option<u64> {
        let rest = text.split(&format!("{name} = ")).nth(1)?;
        parse_size(rest.split_whitespace().next()?)
    };
    Some((field("used")?, field("total")?))
}

/// `memory_pressure -Q` 의 free % 로 압력 % 계산
pub fn parse_pressure(text: &str) -> Option<u8> {
    let rest = text.split("free percentage:").nth(1)?;
    let free: u8 = rest.trim().trim_end_matches('%').split('%').next()?.trim().parse().ok()?;
    Some(100u8.saturating_sub(free))
}

#[derive(Debug, Clone)]
pub struct ProcMem {
    pub pid: u32,
    pub exe: String,
    pub name: String,
    pub bytes: u64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AppMem {
    pub name: String,
    pub app_path: Option<String>,
    pub bundle_id: Option<String>,
    pub bytes: u64,
    pub pids: Vec<u32>,
}

/// exe 경로의 첫 ".app" 까지 (가장 바깥 번들)
fn outer_app(exe: &str) -> Option<&str> {
    let idx = exe.find(".app/").or_else(|| exe.ends_with(".app").then(|| exe.len() - 4))?;
    Some(&exe[..idx + 4])
}

/// 프로세스를 앱 단위로 합산해 상위 limit 개
pub fn group_by_app(procs: Vec<ProcMem>, limit: usize) -> Vec<AppMem> {
    let mut map: HashMap<String, AppMem> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for p in procs {
        let (key, name, app_path) = match outer_app(&p.exe) {
            Some(app) => {
                let name = app.rsplit('/').next().unwrap_or(app).trim_end_matches(".app").to_string();
                (app.to_string(), name, Some(app.to_string()))
            }
            None => (format!("proc:{}", p.name), p.name.clone(), None),
        };
        let entry = map.entry(key.clone()).or_insert_with(|| {
            order.push(key.clone());
            AppMem { name, app_path, bundle_id: None, bytes: 0, pids: vec![] }
        });
        entry.bytes += p.bytes;
        entry.pids.push(p.pid);
    }
    let mut v: Vec<AppMem> = order.into_iter().filter_map(|k| map.remove(&k)).collect();
    for a in &mut v {
        a.pids.sort();
    }
    v.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    v.truncate(limit);
    v
}

const SELF_BUNDLE: &str = "io.github.shjung84.maccrumbs";

pub fn quit_allowed(bundle_id: Option<&str>) -> bool {
    matches!(bundle_id, Some(id) if id != SELF_BUNDLE)
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[derive(Serialize, Debug, Clone)]
pub struct MemoryDetail {
    pub breakdown: MemoryBreakdown,
    pub pressure_pct: Option<u8>,
    pub swap_used: u64,
    pub swap_total: u64,
    pub top_apps: Vec<AppMem>,
}

pub fn memory_detail() -> MemoryDetail {
    let total = run("sysctl", &["-n", "hw.memsize"]).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let breakdown = run("vm_stat", &[])
        .and_then(|s| parse_vm_stat(&s))
        .map(|v| memory_breakdown(&v, total))
        .unwrap_or(MemoryBreakdown { total, ..Default::default() });
    let pressure_pct = run("memory_pressure", &["-Q"]).and_then(|s| parse_pressure(&s));
    let (swap_used, swap_total) = run("sysctl", &["vm.swapusage"]).and_then(|s| parse_swapusage(&s)).unwrap_or((0, 0));

    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let procs: Vec<ProcMem> = sys
        .processes()
        .values()
        .map(|p| ProcMem {
            pid: p.pid().as_u32(),
            exe: p.exe().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default(),
            name: p.name().to_string_lossy().into_owned(),
            bytes: p.memory(),
        })
        .collect();
    let mut top_apps = group_by_app(procs, 5);
    for a in &mut top_apps {
        a.bundle_id = a.app_path.as_deref().and_then(|p| crate::safety::bundle_id_of(std::path::Path::new(p)));
    }
    MemoryDetail { breakdown, pressure_pct, swap_used, swap_total, top_apps }
}

/// 번들 ID 앱에 정상 종료 요청
pub fn quit_app(bundle_id: &str) -> Result<(), String> {
    if !quit_allowed(Some(bundle_id)) {
        return Err("종료할 수 없는 앱".into());
    }
    if !bundle_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_') {
        return Err("잘못된 번들 ID".into());
    }
    let script = format!("tell application id \"{bundle_id}\" to quit");
    let status = Command::new("osascript").args(["-e", &script]).status().map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err("종료 요청 실패".into()) }
}

// ---- 배터리

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BatteryHealth {
    pub cycle_count: u32,
    pub design_cycles: u32,
    pub health_pct: u8,
    pub temperature_c: Option<f32>,
}

fn ioreg_field(text: &str, key: &str) -> Option<i64> {
    let needle = format!("\"{key}\" = ");
    let rest = text.split(&needle).nth(1)?;
    rest.split_whitespace().next()?.parse().ok()
}

/// `ioreg -rn AppleSmartBattery` 파싱. 배터리 없으면 None
pub fn parse_ioreg_battery(text: &str) -> Option<BatteryHealth> {
    let cycle_count = ioreg_field(text, "CycleCount")? as u32;
    let design_cycles = ioreg_field(text, "DesignCycleCount9C").unwrap_or(1000) as u32;
    let raw = ioreg_field(text, "AppleRawMaxCapacity").or_else(|| ioreg_field(text, "NominalChargeCapacity"));
    let design = ioreg_field(text, "DesignCapacity");
    let health_pct = match (raw, design) {
        (Some(r), Some(d)) if d > 0 => ((r as f64 / d as f64) * 100.0).round().clamp(0.0, 100.0) as u8,
        _ => ioreg_field(text, "MaxCapacity").unwrap_or(0).clamp(0, 100) as u8,
    };
    let temperature_c = ioreg_field(text, "Temperature").map(|t| t as f32 / 100.0);
    Some(BatteryHealth { cycle_count, design_cycles, health_pct, temperature_c })
}

/// 충전기에서 실제로 들어오는 전력(W). 충전 중이 아니거나 값이 없으면 None
pub fn parse_charge_watts(text: &str) -> Option<f32> {
    if !text.contains("\"IsCharging\" = Yes") {
        return None;
    }
    let rest = text.split("\"SystemPowerIn\"=").nth(1)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let mw: u32 = digits.parse().ok()?;
    (mw > 0).then(|| mw as f32 / 1000.0)
}

pub fn read_charge_watts() -> Option<f32> {
    run("ioreg", &["-rn", "AppleSmartBattery"]).and_then(|s| parse_charge_watts(&s))
}

#[derive(Serialize, Debug, Clone)]
pub struct BatteryDetail {
    pub status: Option<crate::types::Battery>,
    pub health: Option<BatteryHealth>,
    pub charge_watts: Option<f32>,
}

const BATTERY_SENSOR: &str = "gas gauge battery";

pub fn battery_detail() -> BatteryDetail {
    let status = run("pmset", &["-g", "batt"]).and_then(|s| crate::stats::parse_pmset(&s));
    let ioreg = run("ioreg", &["-rn", "AppleSmartBattery"]).unwrap_or_default();
    let mut health = parse_ioreg_battery(&ioreg);
    // ioreg 에 Temperature 가 없는 Mac 은 배터리 센서로 대체
    if let Some(h) = health.as_mut().filter(|h| h.temperature_c.is_none()) {
        h.temperature_c = pick_temp(&read_temps(), BATTERY_SENSOR);
    }
    BatteryDetail { status, health, charge_watts: parse_charge_watts(&ioreg) }
}

// ---- 온도

/// prefix 로 시작하는 센서 중 0~130℃ 범위 최댓값
pub fn pick_temp(temps: &[(String, f32)], prefix: &str) -> Option<f32> {
    temps
        .iter()
        .filter(|(l, t)| l.starts_with(prefix) && (0.0..=130.0).contains(t))
        .map(|(_, t)| *t)
        .fold(None, |acc: Option<f32>, t| Some(acc.map_or(t, |a| a.max(t))))
}

pub fn read_temps() -> Vec<(String, f32)> {
    let comps = sysinfo::Components::new_with_refreshed_list();
    comps
        .list()
        .iter()
        .filter_map(|c| c.temperature().map(|t| (c.label().to_string(), t)))
        .collect()
}

// ---- 디스크

/// `diskutil info /` 의 SMART Status. Verified → true, Failing → false, 그 외 None
pub fn parse_smart(text: &str) -> Option<bool> {
    let line = text.lines().find(|l| l.trim_start().starts_with("SMART Status:"))?;
    let v = line.split(':').nth(1)?.trim();
    match v {
        "Verified" => Some(true),
        "Failing" => Some(false),
        _ => None,
    }
}

#[derive(Serialize, Debug, Clone, Default, PartialEq)]
pub struct DiskBreakdown {
    pub video: u64,
    pub apps: u64,
    pub images: u64,
    pub documents: u64,
    pub audio: u64,
    pub other: u64,
    /// 기타 세부. 큰 순서, 마지막은 측정 못 한 나머지
    pub other_parts: Vec<OtherPart>,
    pub computed_at: i64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OtherPart {
    pub label: String,
    pub bytes: u64,
}

impl DiskBreakdown {
    /// parts = [동영상, 응용 프로그램, 이미지, 문서, 오디오]. 기타 = 사용량 - 합계
    pub fn from_parts(total: u64, free: u64, parts: [u64; 5]) -> Self {
        let used = total.saturating_sub(free);
        let sum: u64 = parts.iter().sum();
        DiskBreakdown {
            video: parts[0],
            apps: parts[1],
            images: parts[2],
            documents: parts[3],
            audio: parts[4],
            other: used.saturating_sub(sum),
            other_parts: Vec::new(),
            computed_at: 0,
        }
    }
}

/// Spotlight 로 home 아래 해당 타입 파일 용량 합산. 실제 블록 기준, 같은 inode 는 한 번만
fn spotlight_bytes(home: &std::path::Path, query: &str, seen: &mut std::collections::HashSet<(u64, u64)>) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let Some(out) = run("mdfind", &["-0", "-onlyin", &home.to_string_lossy(), query]) else { return 0 };
    out.split('\0')
        .filter(|p| !p.is_empty())
        .filter_map(|p| std::fs::symlink_metadata(p).ok())
        .filter(|m| m.is_file() && seen.insert((m.dev(), m.ino())))
        .map(|m| m.blocks() * 512)
        .sum()
}

/// 파일 종류별 분해. 이미 센 inode 집합도 반환해 기타 세부 계산에서 중복 제외
pub fn compute_disk_breakdown(
    home: &std::path::Path,
    total: u64,
    free: u64,
) -> (DiskBreakdown, std::collections::HashSet<(u64, u64)>) {
    let mut seen = std::collections::HashSet::new();
    let video = spotlight_bytes(home, "kMDItemContentTypeTree == 'public.movie'", &mut seen);
    let images = spotlight_bytes(home, "kMDItemContentTypeTree == 'public.image'", &mut seen);
    let audio = spotlight_bytes(home, "kMDItemContentTypeTree == 'public.audio'", &mut seen);
    let documents = spotlight_bytes(
        home,
        "kMDItemContentTypeTree == 'public.composite-content' || kMDItemContentTypeTree == 'public.spreadsheet' || kMDItemContentTypeTree == 'public.presentation'",
        &mut seen,
    );
    let apps_dirs = [std::path::PathBuf::from("/Applications"), home.join("Applications")];
    let apps: u64 = apps_dirs.iter().map(|d| alloc_bytes(d, &[], &mut seen)).sum();
    let mut d = DiskBreakdown::from_parts(total, free, [video, apps, images, documents, audio]);
    d.computed_at = crate::fsutil::to_unix(std::time::SystemTime::now());
    (d, seen)
}

/// root 아래 파일 실제 블록 합. skip 디렉토리·심볼릭 링크·다른 볼륨·이미 센 inode 제외
fn alloc_bytes(
    root: &std::path::Path,
    skip: &[std::path::PathBuf],
    seen: &mut std::collections::HashSet<(u64, u64)>,
) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let mut sum = 0;
    let mut it = walkdir::WalkDir::new(root).follow_links(false).same_file_system(true).into_iter();
    while let Some(entry) = it.next() {
        let Ok(e) = entry else { continue };
        let ft = e.file_type();
        if ft.is_dir() {
            if skip.iter().any(|s| s == e.path()) {
                it.skip_current_dir();
            }
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        if let Ok(m) = e.metadata() {
            if seen.insert((m.dev(), m.ino())) {
                sum += m.blocks() * 512;
            }
        }
    }
    sum
}

/// 기타를 위치별로 분해. 측정분 합이 기타를 넘으면 기타 한도로 자름
pub fn split_other(other: u64, measured: Vec<(&str, u64)>) -> Vec<OtherPart> {
    let mut parts: Vec<OtherPart> = Vec::new();
    let mut left = other;
    let mut measured = measured;
    measured.sort_by(|a, b| b.1.cmp(&a.1));
    for (label, bytes) in measured {
        let b = bytes.min(left);
        left -= b;
        if b > 0 {
            parts.push(OtherPart { label: label.to_string(), bytes: b });
        }
    }
    parts.push(OtherPart { label: "macOS 시스템·스냅샷".to_string(), bytes: left });
    parts
}

pub fn compute_other_parts(
    home: &std::path::Path,
    other: u64,
    seen: &mut std::collections::HashSet<(u64, u64)>,
) -> Vec<OtherPart> {
    use std::path::{Path, PathBuf};
    let library = home.join("Library");
    let user_lib = alloc_bytes(&library, &[], seen);
    let home_rest = alloc_bytes(home, &[library, home.join("Applications")], seen);
    let shared_lib = alloc_bytes(Path::new("/Library"), &[], seen);
    let brew: u64 = [PathBuf::from("/opt/homebrew"), PathBuf::from("/usr/local")]
        .iter()
        .map(|d| alloc_bytes(d, &[], seen))
        .sum();
    split_other(
        other,
        vec![
            ("앱 데이터·캐시 (~/Library)", user_lib),
            ("홈 폴더의 그 밖 파일", home_rest),
            ("공용 라이브러리 (/Library)", shared_lib),
            ("Homebrew·명령줄 도구", brew),
        ],
    )
}

#[derive(Serialize, Debug, Clone)]
pub struct DiskDetail {
    pub total: u64,
    pub free: u64,
    pub breakdown: Option<DiskBreakdown>,
    pub computing: bool,
    pub smart_ok: Option<bool>,
    pub temperature_c: Option<f32>,
    pub trash_bytes: Option<u64>,
}

// ---- 네트워크

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct WifiInfo {
    /// 위치 권한 없으면 macOS 가 가려서 None
    pub ssid: Option<String>,
    pub security: String,
    pub open: bool,
    pub phy_mode: Option<String>,
}

fn security_label(mode: &str) -> (String, bool) {
    let m = mode.trim_start_matches("spairport_security_mode_");
    let label = match m {
        "none" => "개방",
        "wep" => "WEP",
        "wpa_personal" => "WPA 개인용",
        "wpa2_personal" => "WPA2 개인용",
        "wpa3_personal" | "wpa3_sae" => "WPA3 개인용",
        "wpa2_wpa3_personal" | "wpa3_transition" => "WPA2/WPA3 개인용",
        "wpa_enterprise" => "WPA 엔터프라이즈",
        "wpa2_enterprise" => "WPA2 엔터프라이즈",
        "wpa3_enterprise" => "WPA3 엔터프라이즈",
        "owe" => "OWE",
        other => return (other.to_string(), false),
    };
    (label.to_string(), m == "none")
}

/// `system_profiler SPAirPortDataType -json` 의 현재 네트워크. 미연결이면 None
pub fn parse_wifi_json(json: &str) -> Option<WifiInfo> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let ifaces = v["SPAirPortDataType"][0]["spairport_airport_interfaces"].as_array()?;
    let cur = ifaces.iter().find_map(|i| i.get("spairport_current_network_information"))?;
    let name = cur["_name"].as_str().filter(|n| !n.starts_with('<')).map(str::to_string);
    let (security, open) = security_label(cur["spairport_security_mode"].as_str().unwrap_or(""));
    Some(WifiInfo {
        ssid: name,
        security,
        open,
        phy_mode: cur["spairport_network_phymode"].as_str().map(str::to_string),
    })
}

pub fn wifi_info() -> Option<WifiInfo> {
    run("system_profiler", &["SPAirPortDataType", "-json"]).and_then(|s| parse_wifi_json(&s))
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SpeedResult {
    /// 바이트/초
    pub down_bps: u64,
    pub up_bps: u64,
    /// 응답성 (RPM)
    pub rpm: Option<u32>,
    pub base_rtt_ms: Option<f32>,
}

/// `networkQuality -c` JSON. throughput 은 비트/초라 8 로 나눔
pub fn parse_network_quality(json: &str) -> Option<SpeedResult> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let dl = v["dl_throughput"].as_f64()?;
    let ul = v["ul_throughput"].as_f64()?;
    Some(SpeedResult {
        down_bps: (dl / 8.0) as u64,
        up_bps: (ul / 8.0) as u64,
        rpm: v["responsiveness"].as_f64().map(|r| r.round() as u32),
        base_rtt_ms: v["base_rtt"].as_f64().map(|r| r as f32),
    })
}

/// macOS 내장 `networkQuality` 실행 (최대 20초). 사용자 버튼으로만 호출
pub fn speed_test() -> Result<SpeedResult, String> {
    let out = Command::new("networkQuality")
        .args(["-c", "-M", "20"])
        .output()
        .map_err(|e| e.to_string())?;
    parse_network_quality(&String::from_utf8_lossy(&out.stdout)).ok_or_else(|| "속도 측정 실패".into())
}

const HISTORY_LEN: usize = 60;

#[derive(Serialize, Debug, Clone, Default)]
pub struct NetHistory {
    /// (up, down) 바이트/초
    pub samples: Vec<(u64, u64)>,
}

impl NetHistory {
    pub fn push(&mut self, up: u64, down: u64) {
        self.samples.push((up, down));
        if self.samples.len() > HISTORY_LEN {
            let extra = self.samples.len() - HISTORY_LEN;
            self.samples.drain(..extra);
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct NetworkDetail {
    pub rx_total: u64,
    pub tx_total: u64,
    pub up_bps: u64,
    pub down_bps: u64,
    pub history: Vec<(u64, u64)>,
    pub wifi: Option<WifiInfo>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const VM: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)
Pages free:                                    14126.
Pages active:                                 321705.
Pages inactive:                               300968.
Pages speculative:                             19160.
Pages wired down:                             322476.
Pages purgeable:                                3782.
Pages occupied by compressor:                 538463.
";

    #[test]
    fn parses_vm_stat_pages_and_page_size() {
        let v = parse_vm_stat(VM).unwrap();
        assert_eq!(v.page_size, 16384);
        assert_eq!(v.free, 14126);
        assert_eq!(v.active, 321705);
        assert_eq!(v.inactive, 300968);
        assert_eq!(v.speculative, 19160);
        assert_eq!(v.wired, 322476);
        assert_eq!(v.purgeable, 3782);
        assert_eq!(v.compressed, 538463);
    }

    #[test]
    fn memory_breakdown_in_bytes() {
        let v = parse_vm_stat(VM).unwrap();
        let m = memory_breakdown(&v, 25_769_803_776);
        let ps = 16384u64;
        assert_eq!(m.total, 25_769_803_776);
        assert_eq!(m.active, 321705 * ps);
        assert_eq!(m.wired, 322476 * ps);
        assert_eq!(m.compressed, 538463 * ps);
        assert_eq!(m.available, (14126 + 300968 + 19160 + 3782) * ps);
    }

    #[test]
    fn parses_swapusage_units() {
        assert_eq!(
            parse_swapusage("vm.swapusage: total = 1024.00M  used = 392.44M  free = 631.56M  (encrypted)"),
            Some((411_503_165, 1_073_741_824))
        );
        assert_eq!(parse_size("2.00G"), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(parse_size("1024.00M"), Some(1024 * 1024 * 1024));
        assert!(parse_swapusage("garbage").is_none());
    }

    #[test]
    fn pressure_is_100_minus_free_percentage() {
        assert_eq!(parse_pressure("The system has ...\nSystem-wide memory free percentage: 43%\n"), Some(57));
        assert_eq!(parse_pressure("nothing"), None);
    }

    #[test]
    fn groups_processes_by_outermost_app_bundle() {
        let procs = vec![
            ProcMem { pid: 1, exe: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(), name: "Google Chrome".into(), bytes: 100 },
            ProcMem { pid: 2, exe: "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers/Google Chrome Helper (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)".into(), name: "Google Chrome Helper (Renderer)".into(), bytes: 250 },
            ProcMem { pid: 3, exe: "/usr/libexec/WindowServer".into(), name: "WindowServer".into(), bytes: 300 },
            ProcMem { pid: 4, exe: "/Applications/Claude.app/Contents/MacOS/Claude".into(), name: "Claude".into(), bytes: 120 },
        ];
        let g = group_by_app(procs, 3);
        let names: Vec<(&str, u64)> = g.iter().map(|a| (a.name.as_str(), a.bytes)).collect();
        assert_eq!(names, vec![("Google Chrome", 350), ("WindowServer", 300), ("Claude", 120)]);
        assert_eq!(g[0].pids, vec![1, 2]);
        assert_eq!(g[0].app_path.as_deref(), Some("/Applications/Google Chrome.app"));
        assert_eq!(g[1].app_path, None);
    }

    const IOREG: &str = r#"
      "ExternalConnected" = No
      "NominalChargeCapacity" = 6158
      "DesignCycleCount9C" = 1000
      "MaxCapacity" = 100
      "Temperature" = 3054
      "IsCharging" = No
      "DesignCapacity" = 6249
      "CycleCount" = 46
      "AppleRawMaxCapacity" = 6006
"#;

    #[test]
    fn parses_battery_health_cycles_temperature() {
        let b = parse_ioreg_battery(IOREG).unwrap();
        assert_eq!(b.cycle_count, 46);
        assert_eq!(b.design_cycles, 1000);
        assert_eq!(b.health_pct, 96);
        assert!((b.temperature_c.unwrap() - 30.54).abs() < 0.01);
    }

    #[test]
    fn battery_temperature_missing_in_ioreg_is_none() {
        let b = parse_ioreg_battery(&IOREG.replace("\"Temperature\" = 3054", "")).unwrap();
        assert_eq!(b.temperature_c, None);
    }

    #[test]
    fn parses_charge_watts_only_while_charging() {
        let telemetry = r#""PowerTelemetryData" = {"SystemPowerInAccumulatorCount"=37073,"SystemPowerIn"=18837,"BatteryPower"=7691}"#;
        let charging = format!("\"IsCharging\" = Yes\n{telemetry}");
        assert!((parse_charge_watts(&charging).unwrap() - 18.837).abs() < 0.001);
        assert_eq!(parse_charge_watts(&format!("\"IsCharging\" = No\n{telemetry}")), None);
        assert_eq!(parse_charge_watts("\"IsCharging\" = Yes\n\"SystemPowerIn\"=0,"), None);
        assert_eq!(parse_charge_watts("\"IsCharging\" = Yes"), None);
    }

    #[test]
    fn battery_missing_on_desktop() {
        assert!(parse_ioreg_battery("").is_none());
    }

    #[test]
    fn parses_smart_status() {
        assert_eq!(parse_smart("   SMART Status:              Verified\n"), Some(true));
        assert_eq!(parse_smart("   SMART Status:              Failing\n"), Some(false));
        assert_eq!(parse_smart("   SMART Status:              Not Supported\n"), None);
        assert_eq!(parse_smart(""), None);
    }

    #[test]
    fn picks_max_plausible_temperature_by_prefix() {
        let t = vec![
            ("PMU tdie1".to_string(), 50.2f32),
            ("PMU tdie6".to_string(), 52.3),
            ("PMU tdev1".to_string(), -9202.0),
            ("PMU tdie9".to_string(), 999.0),
            ("NAND CH0 temp".to_string(), 40.0),
        ];
        assert_eq!(pick_temp(&t, "PMU tdie"), Some(52.3));
        assert_eq!(pick_temp(&t, "NAND"), Some(40.0));
        assert_eq!(pick_temp(&t, "GPU"), None);
        assert_eq!(pick_temp(&[("gas gauge battery".to_string(), 34.0)], BATTERY_SENSOR), Some(34.0));
    }

    #[test]
    fn disk_other_is_used_minus_categories() {
        let d = DiskBreakdown::from_parts(1000, 300, [100, 50, 30, 20, 10]);
        assert_eq!(d.other, 490);
        let d2 = DiskBreakdown::from_parts(100, 90, [100, 0, 0, 0, 0]);
        assert_eq!(d2.other, 0);
    }

    #[test]
    fn split_other_sorts_caps_and_keeps_remainder() {
        let p = split_other(100, vec![("a", 20), ("b", 50), ("c", 0)]);
        let got: Vec<(&str, u64)> = p.iter().map(|x| (x.label.as_str(), x.bytes)).collect();
        assert_eq!(got, vec![("b", 50), ("a", 20), ("macOS 시스템·스냅샷", 30)]);
        let p = split_other(60, vec![("a", 50), ("b", 40)]);
        let got: Vec<u64> = p.iter().map(|x| x.bytes).collect();
        assert_eq!(got, vec![50, 10, 0]);
    }

    #[test]
    fn alloc_bytes_skips_dirs_and_seen_inodes() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("skip")).unwrap();
        std::fs::write(d.path().join("a"), vec![1u8; 10_000]).unwrap();
        std::fs::write(d.path().join("skip/b"), vec![1u8; 10_000]).unwrap();
        let mut seen = std::collections::HashSet::new();
        let first = alloc_bytes(d.path(), &[d.path().join("skip")], &mut seen);
        assert!(first >= 10_000 && first < 20_000);
        assert_eq!(alloc_bytes(d.path(), &[d.path().join("skip")], &mut seen), 0);
    }

    #[test]
    fn parses_wifi_security_from_system_profiler() {
        let j = r#"{"SPAirPortDataType":[{"spairport_airport_interfaces":[
            {"_name":"en0","spairport_current_network_information":{"_name":"<redacted>","spairport_network_phymode":"802.11ac","spairport_security_mode":"spairport_security_mode_wpa2_personal"}},
            {"_name":"awdl0"}]}]}"#;
        let w = parse_wifi_json(j).unwrap();
        assert_eq!(w.ssid, None);
        assert_eq!(w.security, "WPA2 개인용");
        assert!(!w.open);
        assert_eq!(w.phy_mode.as_deref(), Some("802.11ac"));
        let open = r#"{"SPAirPortDataType":[{"spairport_airport_interfaces":[{"_name":"en0","spairport_current_network_information":{"_name":"Cafe","spairport_security_mode":"spairport_security_mode_none"}}]}]}"#;
        let w = parse_wifi_json(open).unwrap();
        assert!(w.open);
        assert_eq!(w.ssid.as_deref(), Some("Cafe"));
        assert!(parse_wifi_json(r#"{"SPAirPortDataType":[{"spairport_airport_interfaces":[{"_name":"en0"}]}]}"#).is_none());
    }

    #[test]
    fn parses_network_quality_json() {
        let r = parse_network_quality(r#"{"base_rtt":13.8,"dl_throughput":285272704,"ul_throughput":271847872,"responsiveness":957.9}"#).unwrap();
        assert_eq!(r.down_bps, 285272704 / 8);
        assert_eq!(r.up_bps, 271847872 / 8);
        assert_eq!(r.rpm, Some(958));
        assert!(parse_network_quality("{}").is_none());
    }

    #[test]
    fn history_keeps_last_60_samples() {
        let mut h = NetHistory::default();
        for i in 0..70u64 { h.push(i, i * 2); }
        assert_eq!(h.samples.len(), 60);
        assert_eq!(h.samples[0], (10, 20));
        assert_eq!(h.samples[59], (69, 138));
    }

    #[test]
    fn quit_is_refused_for_self_and_non_apps() {
        assert!(quit_allowed(Some("com.google.Chrome")));
        assert!(!quit_allowed(Some("io.github.shjung84.maccrumbs")));
        assert!(!quit_allowed(None));
    }
}
