import { formatBytes } from "../lib/format";
import { Icon } from "./icons";

export type BusyPhase = "preparing" | "cleaning" | "rescanning";

export interface BusyOverlayProps {
  phase: BusyPhase;
  done: number;
  total: number;
  bytes: number;
}

const TITLE: Record<BusyPhase, string> = {
  preparing: "정리 준비 중",
  cleaning: "정리 중",
  rescanning: "결과 확인 중",
};

const HINT: Record<BusyPhase, string> = {
  preparing: "선택한 항목을 확인하고 있음",
  cleaning: "앱을 닫지 말고 잠시 기다려 줘",
  rescanning: "정리 후 남은 용량을 다시 재는 중",
};

export function BusyOverlay({ phase, done, total, bytes }: BusyOverlayProps) {
  const determinate = phase === "cleaning" && total > 0;
  const pct = determinate ? Math.round((done / total) * 100) : 0;
  return (
    <div className="busy-overlay" role="alertdialog" aria-busy="true" aria-live="polite" aria-label={TITLE[phase]}>
      <div className="busy-card">
        <div className="busy-orb">
          <span className="busy-ring" />
          <Icon name="broom" size={34} />
        </div>
        <div className="busy-title">{TITLE[phase]}</div>
        <div className="busy-sub">
          {determinate ? `${done} / ${total} 항목 · ${formatBytes(bytes)} 확보` : HINT[phase]}
        </div>
        <div
          className={`busy-bar ${determinate ? "" : "indeterminate"}`}
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          {...(determinate ? { "aria-valuenow": pct } : {})}
        >
          <span style={determinate ? { width: `${pct}%` } : undefined} />
        </div>
        {determinate && <div className="busy-pct">{pct}%</div>}
      </div>
    </div>
  );
}
