import { useState } from "react";
import type { CategoryResult } from "../lib/types";
import { formatBytes } from "../lib/format";
import { metaOf } from "../lib/categoryMeta";
import { Icon } from "./icons";

export interface CategoryDetailProps {
  category: CategoryResult | null;
  checked: "all" | "some" | "none";
  selected: Set<string>;
  loading?: boolean;
  pageSize?: number;
  onToggleCategory(): void;
  onToggleItem(path: string): void;
  onReveal(path: string): void;
  onOpenFDA(): void;
  onBack?(): void;
}

const shortPath = (p: string) => p.replace(/^\/Users\/[^/]+/, "~");
const fmtDate = (unix: number | null) => {
  if (unix === null) return "";
  const d = new Date(unix * 1000);
  return `${d.getFullYear()}. ${d.getMonth() + 1}. ${d.getDate()}.`;
};

export function CategoryDetail({ category: c, checked, selected, loading = false, pageSize = 200, ...h }: CategoryDetailProps) {
  const [limit, setLimit] = useState(pageSize);
  if (!c) {
    return (
      <div className="card detail">
        <div className="detail-empty"><span className="empty-art"><Icon name="folder" size={42} /></span><strong>정리할 항목을 살펴보세요</strong><span>왼쪽에서 항목을 선택하면 상세가 표시됨</span></div>
      </div>
    );
  }
  const meta = metaOf(c.id);
  const rows = c.items.slice(0, limit);
  const hasCheck = c.grade !== "C";
  const showReveal = c.grade === "C" || c.id === "large_files";

  return (
    <div className="card detail">
      {h.onBack && (
        <div className="detail-nav">
          <button className="back-btn" onClick={h.onBack}><Icon name="chevron" size={14} className="back-chevron" /> 개요</button>
        </div>
      )}
      <div className="detail-head">
        <div className="detail-icon"><Icon name={meta.icon} size={24} /></div>
        <div className="detail-title">
          <h2>{c.name}</h2>
          <div className="meta">{formatBytes(c.total_bytes)} · {c.items.length}개 항목</div>
          {meta.description && <div className="desc">{meta.description}</div>}
        </div>
        <span className={`badge ${c.grade}`}>{c.grade}</span>
      </div>
      {loading ? (
        <div className="detail-loading" role="status">
          <span className="spinner lg" />
          <span>다시 스캔 중…</span>
          <div className="skeleton-rows" aria-hidden="true">
            {Array.from({ length: 6 }, (_, i) => <span key={i} style={{ animationDelay: `${i * 0.08}s` }} />)}
          </div>
        </div>
      ) : <>
      {(c.permission_denied > 0 || c.skipped_running.length > 0) && (
        <div className="detail-warn">
          {c.permission_denied > 0 && (
            <>
              <span>권한 필요 {c.permission_denied} 개</span>
              <button onClick={h.onOpenFDA}>설정 열기</button>
            </>
          )}
          {c.skipped_running.length > 0 && <span>실행 중이라 건너뜀 {c.skipped_running.length} 개</span>}
        </div>
      )}
      {c.items.length === 0 ? (
        <div className="detail-empty">항목 없음</div>
      ) : (
        <div className="items">
          <table>
            <thead>
              <tr>
                {hasCheck && (
                  <th style={{ width: 36 }}>
                    <input
                      type="checkbox"
                      aria-label="항목 전체 선택"
                      checked={checked === "all"}
                      ref={(el) => { if (el) el.indeterminate = checked === "some"; }}
                      onChange={h.onToggleCategory}
                    />
                  </th>
                )}
                <th>경로</th>
                <th style={{ textAlign: "right" }}>용량 ↓</th>
                <th>수정일</th>
                {showReveal && <th />}
              </tr>
            </thead>
            <tbody>
              {rows.map((it) => (
                <tr key={it.path}>
                  {hasCheck && (
                    <td>
                      <input
                        type="checkbox"
                        aria-label={`${shortPath(it.path)} 선택`}
                        checked={c.grade === "A" ? checked === "all" : selected.has(it.path)}
                        onChange={() => (c.grade === "A" ? h.onToggleCategory() : h.onToggleItem(it.path))}
                      />
                    </td>
                  )}
                  <td className="path" title={it.path}>
                    <Icon name="folder" size={16} className="ficon" />
                    <span>{shortPath(it.path)}</span>
                    {it.note && <span className="note">({it.note})</span>}
                  </td>
                  <td className="num">{formatBytes(it.bytes)}</td>
                  <td className="date">{fmtDate(it.modified)}</td>
                  {showReveal && (
                    <td><button className="ghost" onClick={() => h.onReveal(it.path)}>Finder 에서 보기</button></td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
          {c.items.length > limit && (
            <div className="more">
              <button className="ghost" onClick={() => setLimit(limit + pageSize)}>더 보기 ({c.items.length - limit}개 남음)</button>
            </div>
          )}
        </div>
      )}
      </>}
    </div>
  );
}
