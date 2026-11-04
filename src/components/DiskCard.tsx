import type { DiskUsage } from "../lib/types";
import { formatBytes } from "../lib/format";
import { Icon } from "./icons";

export function DiskCard({ disk }: { disk: DiskUsage | null }) {
  const used = disk ? disk.total - disk.free : 0;
  const pct = disk && disk.total > 0 ? (used / disk.total) * 100 : 0;
  const freePct = disk && disk.total > 0 ? (disk.free / disk.total) * 100 : 0;
  return (
    <div className="card disk-card">
      <div className="disk-icon"><Icon name="drive" size={30} /></div>
      <div className="disk-body">
        <div className="disk-head">
          <div>
            <div className="disk-name">Macintosh HD</div>
            <div className="disk-sub">{disk ? `${formatBytes(used)} 사용 중 / ${formatBytes(disk.total)}` : "디스크 확인 중"}</div>
          </div>
          <div className="disk-free">{disk ? `${formatBytes(disk.free)} 여유 (${freePct.toFixed(1)}%)` : ""}</div>
        </div>
        <div className="bar" aria-label="디스크 사용량"><span style={{ width: `${pct}%` }} /></div>
      </div>
    </div>
  );
}
