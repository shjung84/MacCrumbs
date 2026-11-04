import type { CategoryResult, ScanProgress } from "../lib/types";
import { formatBytes } from "../lib/format";
import { ItemTable } from "./ItemTable";

export interface CategoryCardProps {
  category: CategoryResult;
  progress: ScanProgress["status"] | "idle";
  checked: "all" | "some" | "none";
  expanded: boolean;
  selected: Set<string>;
  onToggle(): void;
  onExpand(): void;
  onToggleItem(path: string): void;
  onReveal(path: string): void;
  onOpenFDA(): void;
}

export function CategoryCard(p: CategoryCardProps) {
  const c = p.category;
  const running = p.progress === "running";
  const selectable = c.grade !== "C" && c.items.length > 0;
  const cls = ["card", p.checked !== "none" && "checked", p.expanded && "expanded"].filter(Boolean).join(" ");

  return (
    <section className={cls}>
      <div className="card-head">
        {c.grade !== "C" && (
          <input
            type="checkbox"
            aria-label={`${c.name} 선택`}
            checked={p.checked === "all"}
            ref={(el) => {
              if (el) el.indeterminate = p.checked === "some";
            }}
            disabled={!selectable || running}
            onChange={p.onToggle}
          />
        )}
        <span className="name">{c.name}</span>
        <span className={`badge ${c.grade}`}>{c.grade}</span>
      </div>
      <div className="card-body">
        {running ? (
          <div className="meta">
            <span className="spinner" role="status" aria-label="스캔 중" />
            <span>스캔 중</span>
          </div>
        ) : (
          <>
            <div className="size">{formatBytes(c.total_bytes)}</div>
            <div className="meta">
              <span>{c.items.length} 개 항목</span>
              {c.permission_denied > 0 && (
                <>
                  <span className="warn">권한 필요 {c.permission_denied} 개</span>
                  <button onClick={p.onOpenFDA}>설정 열기</button>
                </>
              )}
              {c.skipped_running.length > 0 && (
                <span className="warn">실행 중이라 건너뜀 {c.skipped_running.length} 개</span>
              )}
              {p.progress === "error" && <span className="warn">스캔 실패</span>}
            </div>
          </>
        )}
      </div>
      {!running && c.items.length > 0 && (
        <div className="card-foot">
          <button className="ghost" onClick={p.onExpand}>
            {p.expanded ? "접기" : "항목 보기"}
          </button>
        </div>
      )}
      {p.expanded && !running && (
        <ItemTable category={c} selected={p.selected} onToggleItem={p.onToggleItem} onReveal={p.onReveal} />
      )}
    </section>
  );
}
