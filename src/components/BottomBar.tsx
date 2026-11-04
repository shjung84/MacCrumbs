import { formatBytes } from "../lib/format";

export interface BottomBarProps {
  count: number;
  bytes: number;
  disabled: boolean;
  busyText?: string;
  onClean(): void;
}

export function BottomBar({ count, bytes, disabled, busyText, onClean }: BottomBarProps) {
  return (
    <div className="bottom">
      <div className="summary">
        {busyText ? (
          <span className="progress-text">{busyText}</span>
        ) : count === 0 ? (
          <span className="progress-text">정리할 항목을 선택하면 여기에 합계가 표시됨</span>
        ) : (
          <>
            <strong>{formatBytes(bytes)}</strong>
            <span className="muted">{count} 개 선택</span>
          </>
        )}
      </div>
      <button className="primary" disabled={disabled || count === 0} onClick={onClean}>
        정리
      </button>
    </div>
  );
}
