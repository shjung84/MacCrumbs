import { formatBytes } from "../lib/format";

export interface ConfirmModalProps {
  open: boolean;
  count: number;
  rmBytes: number;
  trashBytes: number;
  onCancel(): void;
  onConfirm(): void;
}

export function ConfirmModal({ open, count, rmBytes, trashBytes, onCancel, onConfirm }: ConfirmModalProps) {
  if (!open) return null;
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
        <div className="buttons">
          <button onClick={onCancel}>취소</button>
          <button className="danger" onClick={onConfirm}>
            정리 실행
          </button>
        </div>
      </div>
    </div>
  );
}
