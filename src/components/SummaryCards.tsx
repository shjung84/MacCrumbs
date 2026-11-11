import { formatBytes } from "../lib/format";
import type { SystemStats } from "../lib/types";
import { Icon, type IconName } from "./icons";

export interface SummaryCardsProps {
  cleanableBytes: number;
  categoryCount: number;
  fileCount: number;
  scanning: boolean;
  stats: SystemStats | null;
}

function Mini({ icon, label, value }: { icon: IconName; label: string; value: string }) {
  return (
    <div className="card mini-card">
      <div className="mini-label"><Icon name={icon} size={14} /> {label}</div>
      <div className="mini-value">{value}</div>
    </div>
  );
}

export function SummaryCards(p: SummaryCardsProps) {
  const s = p.stats;
  const cpu = s ? `${Math.round(s.cpu_load)}%${s.cpu_temp != null ? ` · ${Math.round(s.cpu_temp)}°` : ""}` : "—";
  const battery = s?.battery ? `${Math.round(s.battery.percent)}%` : "—";
  return (
    <div className="summary-row">
      <div className="card cleanable-card">
        <div className="cleanable-icon"><Icon name="sparkles" size={28} /></div>
        <div className="cleanable-body">
          <div className="cleanable-label">지울 수 있는 항목</div>
          <div className="cleanable-value">{p.scanning ? "…" : formatBytes(p.cleanableBytes)}</div>
          <div className="cleanable-sub">총 {p.categoryCount}개 항목 · {p.fileCount}개 파일</div>
        </div>
      </div>
      <div className="mini-row">
        <Mini icon="cpu" label="CPU" value={cpu} />
        <Mini icon="battery" label="배터리" value={battery} />
      </div>
    </div>
  );
}
