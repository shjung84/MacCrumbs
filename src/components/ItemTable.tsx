import { useState } from "react";
import type { CategoryResult } from "../lib/types";
import { formatBytes } from "../lib/format";

export interface ItemTableProps {
  category: CategoryResult;
  selected: Set<string>;
  onToggleItem(path: string): void;
  onReveal(path: string): void;
  pageSize?: number;
}

const shortPath = (p: string) => p.replace(/^\/Users\/[^/]+/, "~");

const fmtDate = (unix: number | null) =>
  unix === null ? "" : new Date(unix * 1000).toLocaleDateString("ko-KR");

export function ItemTable({ category: c, selected, onToggleItem, onReveal, pageSize = 200 }: ItemTableProps) {
  const [limit, setLimit] = useState(pageSize);
  if (c.items.length === 0) return <div className="empty">항목 없음</div>;
  const rows = c.items.slice(0, limit);
  const isB = c.grade === "B";

  return (
    <div className="items">
      <table>
        <thead>
          <tr>
            {isB && <th />}
            <th>경로</th>
            <th>용량</th>
            <th>수정일</th>
            {c.grade === "C" && <th />}
          </tr>
        </thead>
        <tbody>
          {rows.map((it) => (
            <tr key={it.path}>
              {isB && (
                <td>
                  <input
                    type="checkbox"
                    aria-label={`${shortPath(it.path)} 선택`}
                    checked={selected.has(it.path)}
                    onChange={() => onToggleItem(it.path)}
                  />
                </td>
              )}
              <td className="path" title={it.path}>
                <span>{shortPath(it.path)}</span>
                {it.note && <span className="note">({it.note})</span>}
              </td>
              <td className="num">{formatBytes(it.bytes)}</td>
              <td>{fmtDate(it.modified)}</td>
              {c.grade === "C" && (
                <td>
                  <button className="ghost" onClick={() => onReveal(it.path)}>
                    Finder 에서 보기
                  </button>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
      {c.items.length > limit && (
        <div className="more">
          <button className="ghost" onClick={() => setLimit(limit + pageSize)}>
            더 보기 ({c.items.length - limit} 개 남음)
          </button>
        </div>
      )}
    </div>
  );
}
