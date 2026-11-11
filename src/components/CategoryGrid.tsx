import type { CategoryResult, ScanProgress } from "../lib/types";
import { formatBytes } from "../lib/format";
import { metaOf } from "../lib/categoryMeta";
import { sortCategories, type SortKey } from "./CategoryList";
import { Icon } from "./icons";

export interface CategoryGridProps {
  categories: CategoryResult[];
  progress: Record<string, ScanProgress["status"]>;
  scanning: boolean;
  checked(c: CategoryResult): "all" | "some" | "none";
  allSelected: boolean;
  sort: SortKey;
  onSort(k: SortKey): void;
  onToggleAll(): void;
  onToggle(c: CategoryResult): void;
  onSelect(id: string): void;
}

export function CategoryGrid(p: CategoryGridProps) {
  const rows = sortCategories(p.categories, p.sort);
  return (
    <section className="cat-section">
      <div className="cat-head">
        <label className="cat-all">
          <input type="checkbox" aria-label="전체 선택" checked={p.allSelected} disabled={p.scanning} onChange={p.onToggleAll} />
          <span>정리 항목 ({p.categories.length}개)</span>
        </label>
        <select value={p.sort} onChange={(e) => p.onSort(e.target.value as SortKey)} aria-label="정렬">
          <option value="size">크기순</option>
          <option value="name">이름순</option>
          <option value="grade">등급순</option>
        </select>
      </div>
      <div className="cat-grid">
        {rows.map((c) => {
          const state = p.checked(c);
          const running = p.scanning && p.progress[c.id] !== "done";
          const selectable = c.grade !== "C" && c.items.length > 0 && !running;
          return (
            <div
              key={c.id}
              role="button"
              tabIndex={0}
              aria-label={c.name}
              className={`card cat-card ${state !== "none" ? "checked" : ""}`}
              onClick={() => p.onSelect(c.id)}
              onKeyDown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); p.onSelect(c.id); } }}
            >
              <div className="cat-card-head">
                <span className="cat-icon"><Icon name={metaOf(c.id).icon} size={18} /></span>
                <span className="cat-name">{c.name}</span>
                {c.grade !== "C" && (
                  <input
                    type="checkbox"
                    aria-label={`${c.name} 선택`}
                    checked={state === "all"}
                    ref={(el) => { if (el) el.indeterminate = state === "some"; }}
                    disabled={!selectable}
                    onClick={(e) => e.stopPropagation()}
                    onChange={() => p.onToggle(c)}
                  />
                )}
              </div>
              <div className="cat-size">{running ? <span className="spinner" /> : formatBytes(c.total_bytes)}</div>
              <div className="cat-meta">
                <span>{running ? "스캔 중" : `${c.items.length}개 항목`}</span>
                <span className={`badge ${c.grade}`}>{c.grade}</span>
                {c.grade === "C" && <span className="cat-hint">확인용</span>}
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
