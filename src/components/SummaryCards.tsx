import { formatBytes } from "../lib/format";
import { Icon } from "./icons";

export interface SummaryCardsProps {
  cleanableBytes: number;
  categoryCount: number;
  fileCount: number;
  selectedCount: number;
  scanning: boolean;
  onClean(): void;
}

export function SummaryCards(p: SummaryCardsProps) {
  return (
    <div className="summary-row">
      <div className="card cleanable-card">
        <div className="cleanable-icon"><Icon name="sparkles" size={28} /></div>
        <div className="cleanable-body">
          <div className="cleanable-label">지울 수 있는 항목</div>
          <div className="cleanable-value">{p.scanning ? "…" : formatBytes(p.cleanableBytes)}</div>
          <div className="cleanable-sub">총 {p.categoryCount}개 항목 · {p.fileCount}개 파일</div>
        </div>
        <button className="primary" onClick={p.onClean} disabled={p.scanning || p.selectedCount === 0}>
          <Icon name="broom" size={18} /> 선택 항목 정리
        </button>
      </div>
      <div className="promo-card">
        <Icon name="sparkles" size={18} className="promo-sparkle" style={{ top: 12, left: 16 }} />
        <Icon name="sparkles" size={12} className="promo-sparkle" style={{ bottom: 14, right: 110 }} />
        <div className="promo-text">
          지금 정리하면<br />
          <strong>최대 {formatBytes(p.cleanableBytes)}</strong>의<br />
          공간을 확보할 수 있어요!
        </div>
        <div className="promo-art"><img src="/art/macbook-isolated.png" alt="" width="1767" height="890" /></div>
      </div>
    </div>
  );
}
