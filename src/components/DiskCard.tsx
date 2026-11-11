import type { DiskUsage } from "../lib/types";
import { formatBytes } from "../lib/format";

export function DiskCard({ disk }: { disk: DiskUsage | null }) {
  const used = disk ? disk.total - disk.free : 0;
  const pct = disk && disk.total > 0 ? (used / disk.total) * 100 : 0;
  return (
    <div className="card disk-card">
      <img className="disk-icon" src="/art/disk.svg" alt="" width="28" height="28" />
      <div className="disk-name">Macintosh HD</div>
      <div className="bar" aria-label="디스크 사용량"><span style={{ width: `${pct}%` }} /></div>
      <div className="disk-sub">
        {disk ? <>{formatBytes(used)} 사용 / {formatBytes(disk.total)} · <strong>{formatBytes(disk.free)} 여유</strong></> : "디스크 확인 중"}
      </div>
    </div>
  );
}
