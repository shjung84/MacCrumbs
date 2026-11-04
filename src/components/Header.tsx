import type { DiskUsage } from "../lib/types";
import { formatBytes } from "../lib/format";

export interface HeaderProps {
  disk: DiskUsage | null;
  scanning: boolean;
  gradeABytes: number;
  onRescan(): void;
  onSelectAllA(): void;
}

export function Header({ disk, scanning, gradeABytes, onRescan, onSelectAllA }: HeaderProps) {
  const used = disk ? disk.total - disk.free : 0;
  const pct = disk && disk.total > 0 ? Math.round((used / disk.total) * 100) : 0;
  return (
    <header className="header">
      <h1>CleanMac</h1>
      <div className="disk">
        <div className="disk-label">
          <span>{disk ? `${formatBytes(used)} 사용 중` : "디스크 확인 중"}</span>
          <span>{disk ? `${formatBytes(disk.free)} 여유` : ""}</span>
        </div>
        <div className="bar" aria-label="디스크 사용량">
          <span style={{ width: `${pct}%` }} />
        </div>
      </div>
      <div className="actions">
        <button onClick={onRescan} disabled={scanning}>
          {scanning ? "스캔 중…" : "다시 스캔"}
        </button>
        <button className="primary" onClick={onSelectAllA} disabled={scanning || gradeABytes === 0}>
          A 등급 전부 선택 ({formatBytes(gradeABytes)})
        </button>
      </div>
    </header>
  );
}
