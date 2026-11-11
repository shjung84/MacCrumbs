import { formatBytes } from "../lib/format";
import { Icon } from "./icons";

export interface ActionBarProps {
  count: number;
  rmBytes: number;
  trashBytes: number;
  disabled: boolean;
  onClear(): void;
  onClean(): void;
}

export function ActionBar(p: ActionBarProps) {
  const empty = p.count === 0;
  return (
    <div className="action-bar">
      {empty ? (
        <span className="action-muted">정리할 항목을 선택하세요</span>
      ) : (
        <>
          <span>선택됨 <strong>{p.count}개 파일</strong> · <strong>{formatBytes(p.rmBytes + p.trashBytes)}</strong></span>
          <span className="action-muted">삭제 {formatBytes(p.rmBytes)} · 휴지통 {formatBytes(p.trashBytes)}</span>
        </>
      )}
      <span className="action-spacer" />
      {!empty && <button className="ghost" onClick={p.onClear} disabled={p.disabled}>선택 해제</button>}
      <button className="primary" onClick={p.onClean} disabled={p.disabled || empty}>
        <Icon name="broom" size={16} /> 선택 항목 정리
      </button>
    </div>
  );
}
