use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::Instant;

use sysinfo::{Networks, System};

use crate::details::{pick_temp, read_charge_watts, read_temps, NetHistory};
use crate::disk::disk_usage;
use crate::types::{Battery, SystemStats};

/// `pmset -g batt` 출력에서 내장 배터리 줄 파싱. 배터리 없으면 None
pub fn parse_pmset(output: &str) -> Option<Battery> {
    let line = output.lines().find(|l| l.contains("InternalBattery"))?;
    let after_tab = line.split('\t').nth(1).unwrap_or(line);
    let mut parts = after_tab.split(';').map(str::trim);
    let percent: u8 = parts.next()?.trim_end_matches('%').parse().ok()?;
    let state_raw = parts.next().unwrap_or("");
    let state = match state_raw {
        "charging" | "discharging" | "charged" => state_raw.to_string(),
        s if s.contains("charged") => "charged".to_string(),
        _ => "unknown".to_string(),
    };
    let remaining_min = parts.next().and_then(|rest| {
        let hm = rest.split_whitespace().next()?;
        let (h, m) = hm.split_once(':')?;
        Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
    });
    Some(Battery { percent, state, remaining_min })
}

fn battery() -> Option<Battery> {
    let out = Command::new("pmset").args(["-g", "batt"]).output().ok()?;
    parse_pmset(&String::from_utf8_lossy(&out.stdout))
}

#[derive(Clone, Copy, Debug)]
pub struct NetSample {
    pub rx: u64,
    pub tx: u64,
    pub at: Instant,
}

/// (up, down) 바이트/초. 이전 샘플 없거나 경과 0 이면 (0, 0)
pub fn net_rate(prev: Option<&NetSample>, cur: &NetSample) -> (u64, u64) {
    let Some(p) = prev else { return (0, 0) };
    let secs = cur.at.duration_since(p.at).as_secs_f64();
    if secs <= 0.0 {
        return (0, 0);
    }
    let up = (cur.tx.saturating_sub(p.tx) as f64 / secs) as u64;
    let down = (cur.rx.saturating_sub(p.rx) as f64 / secs) as u64;
    (up, down)
}

pub struct StatsState {
    sys: Mutex<System>,
    nets: Mutex<Networks>,
    last: Mutex<Option<NetSample>>,
    pub history: Mutex<NetHistory>,
}

impl Default for StatsState {
    fn default() -> Self {
        Self::new()
    }
}

impl StatsState {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        Self {
            sys: Mutex::new(sys),
            nets: Mutex::new(Networks::new_with_refreshed_list()),
            last: Mutex::new(None),
            history: Mutex::new(NetHistory::default()),
        }
    }

    pub fn collect(&self, home: &Path) -> SystemStats {
        let (mem_total, mem_used, cpu_load) = {
            let mut sys = self.sys.lock().unwrap();
            sys.refresh_memory();
            sys.refresh_cpu_usage();
            (sys.total_memory(), sys.used_memory(), sys.global_cpu_usage())
        };
        let cur = {
            let mut nets = self.nets.lock().unwrap();
            nets.refresh(true);
            let (rx, tx) = nets
                .iter()
                .filter(|(name, _)| !name.starts_with("lo"))
                .fold((0u64, 0u64), |(r, t), (_, n)| (r + n.total_received(), t + n.total_transmitted()));
            NetSample { rx, tx, at: Instant::now() }
        };
        let (net_up_bps, net_down_bps) = {
            let mut last = self.last.lock().unwrap();
            let rate = net_rate(last.as_ref(), &cur);
            if last.is_some() {
                self.history.lock().unwrap().push(rate.0, rate.1);
            }
            *last = Some(cur);
            rate
        };
        let battery = battery();
        let charge_watts = battery.as_ref().filter(|b| b.state == "charging").and_then(|_| read_charge_watts());
        SystemStats {
            disk: disk_usage(home),
            mem_total,
            mem_used,
            cpu_load,
            battery,
            net_up_bps,
            net_down_bps,
            cpu_temp: pick_temp(&read_temps(), "PMU tdie"),
            charge_watts,
        }
    }

    /// 마지막 샘플의 누적 송수신량 (rx, tx)
    pub fn totals(&self) -> (u64, u64) {
        self.last.lock().unwrap().map(|s| (s.rx, s.tx)).unwrap_or((0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::time::{Duration, Instant};

    #[test]
    fn parses_discharging_line() {
        let b = parse_pmset(
            "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t51%; discharging; 4:16 remaining present: true\n",
        )
        .unwrap();
        assert_eq!((b.percent, b.state.as_str(), b.remaining_min), (51, "discharging", Some(256)));
    }

    #[test]
    fn parses_charging_without_estimate() {
        let b = parse_pmset(" -InternalBattery-0\t97%; charging; (no estimate) present: true").unwrap();
        assert_eq!(b.remaining_min, None);
        assert_eq!(b.state, "charging");
        assert_eq!(b.percent, 97);
    }

    #[test]
    fn desktop_without_battery_is_none() {
        assert!(parse_pmset("Now drawing from 'AC Power'\n").is_none());
    }

    #[test]
    fn net_rate_without_prev_is_zero() {
        let s = NetSample { rx: 100, tx: 50, at: Instant::now() };
        assert_eq!(net_rate(None, &s), (0, 0));
    }

    #[test]
    fn net_rate_uses_delta_over_elapsed() {
        let now = Instant::now();
        let prev = NetSample { rx: 0, tx: 0, at: now - Duration::from_secs(2) };
        let cur = NetSample { rx: 2000, tx: 1000, at: now };
        let (up, down) = net_rate(Some(&prev), &cur);
        assert!((475..=525).contains(&up), "up {up}");
        assert!((950..=1050).contains(&down), "down {down}");
    }

    #[test]
    fn collect_returns_sane_values() {
        let s = StatsState::new().collect(Path::new("/"));
        assert!(s.mem_total > 0 && s.mem_used <= s.mem_total);
        assert!(s.disk.total > 0);
    }

    #[test]
    fn history_grows_from_second_sample() {
        let st = StatsState::new();
        st.collect(Path::new("/"));
        assert_eq!(st.history.lock().unwrap().samples.len(), 0);
        st.collect(Path::new("/"));
        assert_eq!(st.history.lock().unwrap().samples.len(), 1);
    }
}
