import type { CleanResult, DiskUsage } from "../lib/types";
import { formatBytes } from "../lib/format";

export interface ResultViewProps {
  result: CleanResult;
  before: DiskUsage;
  after: DiskUsage;
  onOpenHistory(): void;
  onClose(): void;
}

export function ResultView({ result, before, after, onOpenHistory, onClose }: ResultViewProps) {
  const delta = Math.max(0, after.free - before.free);
  return (
    <div className="result">
      <div className="hero">
        <div className="stat">
          <div className="label">즉시 확보</div>
          <div className="value">{formatBytes(result.freed_bytes)}</div>
          <div className="hint">
            여유 공간 {formatBytes(before.free)} → {formatBytes(after.free)} (+{formatBytes(delta)})
          </div>
        </div>
        <div className="stat">
          <div className="label">휴지통으로 이동</div>
          <div className="value">{formatBytes(result.trashed_bytes)}</div>
          <div className="hint">휴지통 비우기 후 확보됨</div>
        </div>
      </div>
      {result.failed.length > 0 && (
        <details>
          <summary>실패 {result.failed.length} 개</summary>
          <ul>
            {result.failed.map((f) => (
              <li key={f.path}>
                {f.path} — {f.reason}
              </li>
            ))}
          </ul>
        </details>
      )}
      {result.skipped.some((f) => f.reason === "running") && (
        <p className="running-warn">
          앱이 실행 중이라 {result.skipped.filter((f) => f.reason === "running").length} 개를 건너뜀. 해당 앱을 종료한 뒤 다시 정리
        </p>
      )}
      {result.skipped.length > 0 && (
        <details>
          <summary>건너뜀 {result.skipped.length} 개</summary>
          <ul>
            {result.skipped.map((f) => (
              <li key={f.path}>
                {f.path} — {f.reason}
              </li>
            ))}
          </ul>
        </details>
      )}
      <div className="buttons">
        <button className="primary" onClick={onClose}>
          대시보드로
        </button>
        <button onClick={onOpenHistory}>이력 폴더 열기</button>
      </div>
    </div>
  );
}
