import { formatBytes } from "../lib/format";
import type { RunningApp } from "../lib/types";

export interface ConfirmModalProps {
  open: boolean;
  count: number;
  rmBytes: number;
  trashBytes: number;
  running?: RunningApp[];
  onCancel(): void;
  onConfirm(): void;
  onQuitAndConfirm?(): void;
}

export function ConfirmModal({ open, count, rmBytes, trashBytes, running = [], onCancel, onConfirm, onQuitAndConfirm }: ConfirmModalProps) {
  if (!open) return null;
  const names = running.map((r) => r.name).join(", ");
  return (
    <div className="overlay" onClick={onCancel}>
      <div className="modal" role="dialog" aria-modal="true" onClick={(e) => e.stopPropagation()}>
        <h2>{count} 개 항목을 정리할까?</h2>
        <div className="row">
          <span>즉시 삭제 (A 등급, 복구 불가)</span>
          <strong>{formatBytes(rmBytes)}</strong>
        </div>
        <div className="row">
          <span>휴지통 이동 (B 등급, 복구 가능)</span>
          <strong>{formatBytes(trashBytes)}</strong>
        </div>
        {running.length > 0 && (
          <p className="running-warn">
            {names} 실행 중. 그대로 정리하면 {names} 항목은 건너뜀
          </p>
        )}
        <div className="buttons">
          <button onClick={onCancel}>취소</button>
          {running.length > 0 && onQuitAndConfirm ? (
            <>
              <button onClick={onConfirm}>실행 중인 건 빼고 정리</button>
              <button className="danger" onClick={onQuitAndConfirm}>
                {names} 종료하고 정리
              </button>
            </>
          ) : (
            <button className="danger" onClick={onConfirm}>
              정리 실행
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
