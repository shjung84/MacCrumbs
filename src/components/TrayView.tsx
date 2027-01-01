import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { api } from "../lib/api";
import { chargingLabel, formatBytes } from "../lib/format";
import { formatRate, recommend, type Recommendation } from "../lib/recommend";
import { trayHeight } from "../lib/trayHeight";
import type { SystemStats, TraySummary } from "../lib/types";
import { Icon, type IconName } from "./icons";
import { DetailPane, type DetailKind } from "./tray/DetailPane";

const STALE_MS = 30 * 60 * 1000;
const STATS_INTERVAL_MS = 3000;

const batteryLabel = (b: NonNullable<SystemStats["battery"]>, watts: number | null) => {
  if (b.state === "charging") return chargingLabel(watts);
  if (b.state === "charged") return "충전 완료";
  if (b.remaining_min !== null) return `${Math.floor(b.remaining_min / 60)}시간 ${b.remaining_min % 60}분 남음`;
  return "방전 중";
};

export function TrayView() {
  const [summary, setSummary] = useState<TraySummary | null>(null);
  const [stats, setStats] = useState<SystemStats | null>(null);
  const [menu, setMenu] = useState(false);
  const [autostart, setAutostart] = useState(false);
  const [detail, setDetail] = useState<DetailKind | null>(null);

  const selectDetail = async (k: DetailKind) => {
    if (detail === k) {
      setDetail(null);
      await api.traySetExpanded(false).catch(() => {});
      return;
    }
    if (detail === null) await api.traySetExpanded(true).catch(() => {});
    setDetail(k);
  };

  const refreshSummary = useCallback(async () => {
    const s = await api.traySummary();
    setSummary(s);
    const stale = s.scanned_at === null || Date.now() - s.scanned_at * 1000 > STALE_MS;
    if (stale && !s.scanning) {
      api.scanQuick().then(() => api.traySummary().then(setSummary)).catch(() => {});
    }
  }, []);

  const refreshStats = useCallback(() => api.systemStats().then(setStats).catch(() => {}), []);

  useEffect(() => {
    refreshSummary();
    refreshStats();
    api.autostartGet().then(setAutostart).catch(() => {});
    const unlisteners: Array<() => void> = [];
    api.onTrayShown(() => {
      refreshSummary();
      refreshStats();
      setMenu(false);
      setDetail(null);
    }).then((u) => unlisteners.push(u));
    api.onBgScan(() => refreshSummary()).then((u) => unlisteners.push(u));
    const timer = setInterval(() => {
      if (document.visibilityState === "visible") refreshStats();
    }, STATS_INTERVAL_MS);
    return () => {
      clearInterval(timer);
      unlisteners.forEach((u) => u());
    };
  }, [refreshSummary, refreshStats]);

  const shellRef = useRef<HTMLDivElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const footRef = useRef<HTMLElement>(null);

  // 내용 높이에 맞춰 창 높이 조정
  useLayoutEffect(() => {
    const shell = shellRef.current;
    const body = bodyRef.current;
    const foot = footRef.current;
    if (!shell || !body || !foot || typeof ResizeObserver === "undefined") return;
    let last = "";
    const fit = () => {
      const gap = parseFloat(getComputedStyle(body).rowGap) || 0;
      const summaryH = Math.ceil(body.offsetTop + body.offsetHeight + gap + foot.offsetHeight);
      const panel = shell.querySelector<HTMLElement>(".dpanel");
      const height = trayHeight(summaryH, panel ? panel.offsetHeight : null);
      const key = `${height}/${summaryH}`;
      if (key === last) return;
      last = key;
      api.traySetHeight(height, summaryH).catch(() => {});
    };
    const sizes = new ResizeObserver(fit);
    const watch = () => {
      sizes.disconnect();
      [body, foot, shell.querySelector(".dpanel")].forEach((el) => el && sizes.observe(el));
    };
    // 상세 패널은 종류·로딩 상태에 따라 요소가 교체됨
    const swaps = new MutationObserver(watch);
    swaps.observe(shell, { childList: true, subtree: true });
    watch();
    return () => {
      sizes.disconnect();
      swaps.disconnect();
    };
  }, []);

  const recs: Recommendation[] = summary
    ? recommend({ trash_bytes: summary.trash_bytes, a_bytes: summary.a_bytes, permission_denied: summary.permission_denied })
    : [];

  const act = (r: Recommendation) => {
    api.showMainWindow();
    if (r.id === "permission") api.requestFdaGuide();
  };

  const toggleAutostart = async () => {
    try {
      await api.autostartSet(!autostart);
      setAutostart(!autostart);
    } catch {
      /* 실패 시 이전 상태 유지 */
    }
  };

  const used = stats ? stats.disk.total - stats.disk.free : 0;
  const diskPct = stats && stats.disk.total > 0 ? Math.round((used / stats.disk.total) * 100) : 0;
  const memPct = stats && stats.mem_total > 0 ? Math.round((stats.mem_used / stats.mem_total) * 100) : 0;

  return (
    <div className="tray-shell" ref={shellRef}>
      {detail && <DetailPane kind={detail} />}
    <div className="tray">
      <div className="tray-body" ref={bodyRef}>
      <section>
        <h2>권장사항</h2>
        {summary === null ? (
          <div className="tray-empty">불러오는 중…</div>
        ) : recs.length === 0 ? (
          <div className="tray-empty">{summary.scanning ? "스캔 중…" : "지금은 정리할 게 없음"}</div>
        ) : (
          <div className="tray-recs">
            {recs.map((r) => (
              <div className="tray-rec" key={r.id}>
                <div className="tray-rec-title">{r.title}</div>
                <button className="primary" onClick={() => act(r)}>
                  {r.action}
                </button>
              </div>
            ))}
          </div>
        )}
      </section>

      <section>
        <h2>Mac 개요</h2>
        <div className="tray-grid">
          <Tile kind="disk" icon="drive" label="Macintosh HD" active={detail} onSelect={selectDetail}
            value={stats ? `여유 ${formatBytes(stats.disk.free)}` : "—"} bar={diskPct} />
          <Tile kind="memory" icon="memory" label="메모리" active={detail} onSelect={selectDetail}
            value={stats ? `${formatBytes(stats.mem_used)} / ${formatBytes(stats.mem_total)}` : "—"} bar={memPct} />
          <div className="tray-stat">
            <div className="label"><Icon name="cpu" size={14} /> CPU</div>
            <div className="value">{stats ? `부하 ${Math.round(stats.cpu_load)}%` : "—"}</div>
            {stats?.cpu_temp != null && <div className="sub temp">{Math.round(stats.cpu_temp)}°C</div>}
          </div>
          {stats?.battery && (
            <Tile kind="battery" icon="battery" label="배터리" active={detail} onSelect={selectDetail}
              value={`${stats.battery.percent}%`} sub={batteryLabel(stats.battery, stats.charge_watts)} />
          )}
          <Tile kind="network" icon="wifi" label="네트워크" active={detail} onSelect={selectDetail}
            value={`↑ ${stats ? formatRate(stats.net_up_bps) : "—"}`} sub={`↓ ${stats ? formatRate(stats.net_down_bps) : "—"}`} />
        </div>
      </section>
      </div>

      <footer className="tray-foot" ref={footRef}>
        <div className="tray-cleanable">
          {summary?.scanning
            ? "스캔 중…"
            : summary && summary.cleanable_bytes > 0
              ? `최대 ${formatBytes(summary.cleanable_bytes)} 정리 가능`
              : "정리 가능한 정크 없음"}
        </div>
        <button className="primary" onClick={() => api.showMainWindow()}>
          대시보드 열기
        </button>
        <button className="ghost" aria-label="설정" onClick={() => setMenu((m) => !m)}>
          ⚙
        </button>
        {menu && (
          <div className="tray-menu">
            <label>
              <input type="checkbox" checked={autostart} onChange={toggleAutostart} /> 로그인 시 자동 시작
            </label>
            <button className="ghost" onClick={() => api.quitApp()}>
              MacCrumbs 종료
            </button>
          </div>
        )}
      </footer>
    </div>
    </div>
  );
}

interface TileProps {
  kind: DetailKind;
  icon: IconName;
  label: string;
  value: string;
  sub?: string;
  bar?: number;
  active: DetailKind | null;
  onSelect(k: DetailKind): void;
}

function Tile({ kind, icon, label, value, sub, bar, active, onSelect }: TileProps) {
  const on = active === kind;
  return (
    <button type="button" className={`tray-stat tile ${on ? "on" : ""}`} aria-pressed={on} onClick={() => onSelect(kind)}>
      <div className="label"><Icon name={icon} size={14} /> {label}</div>
      <div className="value">{value}</div>
      {sub && <div className="sub">{sub}</div>}
      {bar !== undefined && <div className="bar"><span style={{ width: `${bar}%` }} /></div>}
    </button>
  );
}

