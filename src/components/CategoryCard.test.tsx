import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import type { CategoryResult, Grade, Item, Method } from "../lib/types";
import { CategoryCard } from "./CategoryCard";

const item = (path: string, bytes: number): Item => ({ path, bytes, modified: null, note: null });
const cat = (id: string, grade: Grade, method: Method, items: Item[], extra: Partial<CategoryResult> = {}): CategoryResult => ({
  id,
  name: id,
  grade,
  method,
  total_bytes: items.reduce((s, i) => s + i.bytes, 0),
  items,
  permission_denied: 0,
  skipped_running: [],
  ...extra,
});

const noop = {
  onToggle: vi.fn(),
  onExpand: vi.fn(),
  onToggleItem: vi.fn(),
  onReveal: vi.fn(),
  onOpenFDA: vi.fn(),
};

test("grade C card has no checkbox and shows reveal buttons when expanded", () => {
  const C = cat("large_files", "C", "none", [item("/l/big", 5000)]);
  render(<CategoryCard category={C} progress="done" checked="none" expanded selected={new Set()} {...noop} />);
  expect(screen.queryByRole("checkbox")).toBeNull();
  expect(screen.getAllByRole("button", { name: "Finder 에서 보기" })).toHaveLength(1);
});

test("permission denied shows count and settings button", () => {
  const onOpenFDA = vi.fn();
  const A = cat("user_cache", "A", "rm", [], { permission_denied: 3 });
  render(<CategoryCard category={A} progress="done" checked="none" expanded={false} selected={new Set()} {...noop} onOpenFDA={onOpenFDA} />);
  expect(screen.getByText("권한 필요 3 개")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "설정 열기" }));
  expect(onOpenFDA).toHaveBeenCalled();
});

test("B card item checkbox toggles via onToggleItem", () => {
  const onToggleItem = vi.fn();
  const B = cat("ios_backups", "B", "trash", [item("/b/1", 100), item("/b/2", 200)]);
  render(<CategoryCard category={B} progress="done" checked="none" expanded selected={new Set()} {...noop} onToggleItem={onToggleItem} />);
  const boxes = screen.getAllByRole("checkbox");
  expect(boxes).toHaveLength(3);
  fireEvent.click(boxes[1]);
  expect(onToggleItem).toHaveBeenCalledWith("/b/1");
});

test("A card has one checkbox and no item checkboxes", () => {
  const A = cat("user_cache", "A", "rm", [item("/c/x", 10)]);
  render(<CategoryCard category={A} progress="done" checked="all" selected={new Set(["/c/x"])} expanded {...noop} />);
  expect(screen.getAllByRole("checkbox")).toHaveLength(1);
});

test("skipped running shows count", () => {
  const A = cat("browser_cache", "A", "rm", [], { skipped_running: ["/a", "/b"] });
  render(<CategoryCard category={A} progress="done" checked="none" expanded={false} selected={new Set()} {...noop} />);
  expect(screen.getByText("실행 중이라 건너뜀 2 개")).toBeInTheDocument();
});

test("running state shows spinner", () => {
  const A = cat("user_cache", "A", "rm", []);
  render(<CategoryCard category={A} progress="running" checked="none" expanded={false} selected={new Set()} {...noop} />);
  expect(screen.getByRole("status")).toBeInTheDocument();
});
