import type { CategoryResult } from "../lib/types";
import { metaOf } from "../lib/categoryMeta";
import { Icon } from "./icons";

export interface SidebarProps {
  categories: CategoryResult[];
  scanning: boolean;
  selectedId: string | null;
  onHome(): void;
  onSelect(id: string): void;
}

export function Sidebar({ categories, scanning, selectedId, onHome, onSelect }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark"><img src="/art/cleanmac-pink-icon.png" alt="" width="52" height="52" /></div>
        <div className="brand-name">CleanMac</div>
      </div>
      <button className={`nav-item ${selectedId === null ? "active" : ""}`} onClick={onHome}>
        <span className="nav-icon"><Icon name="home" /></span>
        <span className="nav-label">개요</span>
      </button>
      <div className="nav-section">정리 항목</div>
      {categories.map((c) => (
        <button key={c.id} className={`nav-item ${selectedId === c.id ? "active" : ""}`} onClick={() => onSelect(c.id)}>
          <span className="nav-icon"><Icon name={metaOf(c.id).icon} /></span>
          <span className="nav-label">{c.name}</span>
          {scanning ? <span className="spinner" /> : c.items.length > 0 && <span className="count">{c.items.length}</span>}
        </button>
      ))}
    </aside>
  );
}
