import type { CategoryResult, ScanProgress } from "../lib/types";
import { formatBytes } from "../lib/format";
import { metaOf } from "../lib/categoryMeta";
import { Icon } from "./icons";

export type SortKey = "size" | "name" | "grade";

export interface CategoryListProps {
  categories: CategoryResult[];
  progress: Record<string, ScanProgress["status"]>;
  scanning: boolean;
  checked(c: CategoryResult): "all" | "some" | "none";
  allSelected: boolean;
  selectedId: string | null;
  sort: SortKey;
  onSort(k: SortKey): void;
  onToggleAll(): void;
  onToggle(c: CategoryResult): void;
  onSelect(id: string): void;
}

export function sortCategories(cs: CategoryResult[], key: SortKey): CategoryResult[] {
  const arr = [...cs];
  if (key === "size") arr.sort((a, b) => b.total_bytes - a.total_bytes);
  else if (key === "name") arr.sort((a, b) => a.name.localeCompare(b.name, "ko"));
  else arr.sort((a, b) => a.grade.localeCompare(b.grade) || b.total_bytes - a.total_bytes);
  return arr;
}

export function CategoryList(p: CategoryListProps) {
  const rows = sortCategories(p.categories, p.sort);
  return (
    <div className="card list">
      <div className="list-head">
        <input type="checkbox" aria-label="전체 선택" checked={p.allSelected} disabled={p.scanning} onChange={p.onToggleAll} />
        <span className="title">전체 선택 ({p.categories.length}개)</span>
        <select value={p.sort} onChange={(e) => p.onSort(e.target.value as SortKey)} aria-label="정렬">
          <option value="size">크기순</option>
          <option value="name">이름순</option>
          <option value="grade">등급순</option>
        </select>
      </div>
      <table>
        <thead className="sr-only"><tr><th>선택</th><th>항목</th></tr></thead>
        <tbody>
          {rows.map((c) => {
            const state = p.checked(c);
            const running = p.scanning && p.progress[c.id] !== "done";
            const selectable = c.grade !== "C" && c.items.length > 0 && !running;
            return (
              <tr
                key={c.id}
                data-id={c.id}
                aria-label={c.name}
                className={p.selectedId === c.id ? "selected" : ""}
                onClick={() => p.onSelect(c.id)}
              >
                <td className="check" onClick={(e) => e.stopPropagation()}>
                  <input
                    type="checkbox"
                    aria-label={`${c.name} 선택`}
                    checked={state === "all"}
                    ref={(el) => { if (el) el.indeterminate = state === "some"; }}
                    disabled={!selectable}
                    onChange={() => p.onToggle(c)}
                  />
                </td>
                <td className="cicon"><Icon name={metaOf(c.id).icon} /></td>
                <td className="cname">{c.name}</td>
                <td className="cmeta">
                  {running ? <span className="spinner" /> : <>{formatBytes(c.total_bytes)} · <span>{c.items.length}개 항목</span></>}
                </td>
                <td className="cgrade"><span className={`badge ${c.grade}`}>{c.grade}</span></td>
                <td className="cchev"><Icon name="chevron" size={16} /></td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
