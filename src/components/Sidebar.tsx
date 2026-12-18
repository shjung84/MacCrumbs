import type { CategoryResult } from "../lib/types";
import { metaOf } from "../lib/categoryMeta";
import { formatBytes } from "../lib/format";
import { Icon } from "./icons";

export interface SidebarProps {
  categories: CategoryResult[];
  scanning: boolean;
  selectedId: string | null;
  appsActive?: boolean;
  unusedActive?: boolean;
  onHome(): void;
  onSelect(id: string): void;
  onApps?(): void;
  onUnusedApps?(): void;
}

export function Sidebar({ categories, scanning, selectedId, appsActive = false, unusedActive = false, onHome, onSelect, onApps, onUnusedApps }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark"><img src="/art/cleanmac-pink-icon.png" alt="" width="52" height="52" /></div>
        <div className="brand-name">MacCrumbs</div>
      </div>
      <button className={`nav-item ${selectedId === null && !appsActive && !unusedActive ? "active" : ""}`} onClick={onHome}>
        <span className="nav-icon"><Icon name="home" /></span>
        <span className="nav-label">대시보드</span>
      </button>
      <div className="nav-section">정리 항목</div>
      {categories.map((c) => (
        <button key={c.id} className={`nav-item ${selectedId === c.id && !appsActive && !unusedActive ? "active" : ""}`} onClick={() => onSelect(c.id)}>
          <span className="nav-icon"><Icon name={metaOf(c.id).icon} /></span>
          <span className="nav-label">{c.name}</span>
          {scanning ? <span className="spinner" /> : c.total_bytes > 0 && <span className="count">{formatBytes(c.total_bytes)}</span>}
        </button>
      ))}
      {onApps && (
        <>
          <div className="nav-section">응용 프로그램</div>
          <button className={`nav-item ${appsActive ? "active" : ""}`} onClick={onApps}>
            <span className="nav-icon"><Icon name="archive" /></span>
            <span className="nav-label">앱 삭제</span>
          </button>
          {onUnusedApps && (
            <button className={`nav-item ${unusedActive ? "active" : ""}`} onClick={onUnusedApps}>
              <span className="nav-icon"><Icon name="clock" /></span>
              <span className="nav-label">오래 안 쓴 앱</span>
            </button>
          )}
        </>
      )}
    </aside>
  );
}
