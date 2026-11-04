import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import type { CategoryResult, Grade, Item, Method } from "../lib/types";
import { CategoryDetail } from "./CategoryDetail";

const item = (path: string, bytes: number): Item => ({ path, bytes, modified: 1760000000, note: null });
const cat = (id: string, name: string, grade: Grade, method: Method, items: Item[], extra: Partial<CategoryResult> = {}): CategoryResult => ({
  id, name, grade, method, total_bytes: items.reduce((s, i) => s + i.bytes, 0), items, permission_denied: 0, skipped_running: [], ...extra,
});

const noop = { onToggleCategory: vi.fn(), onToggleItem: vi.fn(), onReveal: vi.fn(), onOpenFDA: vi.fn() };

test("empty state when nothing selected", () => {
  render(<CategoryDetail category={null} checked="none" selected={new Set()} {...noop} />);
  expect(screen.getByText("왼쪽에서 항목을 선택하면 상세가 표시됨")).toBeInTheDocument();
});

test("A grade rows mirror category state and toggle the category", () => {
  const onToggleCategory = vi.fn();
  const A = cat("logs", "로그", "A", "rm", [item("/Users/t/Library/Logs/x", 10)]);
  render(<CategoryDetail category={A} checked="all" selected={new Set(["/Users/t/Library/Logs/x"])} {...noop} onToggleCategory={onToggleCategory} />);
  const boxes = screen.getAllByRole("checkbox");
  expect(boxes).toHaveLength(2);
  expect(boxes[1]).toBeChecked();
  fireEvent.click(boxes[1]);
  expect(onToggleCategory).toHaveBeenCalled();
  expect(screen.getByText("~/Library/Logs/x")).toBeInTheDocument();
});

test("B grade rows toggle individually", () => {
  const onToggleItem = vi.fn();
  const B = cat("ios_backups", "iOS 백업", "B", "trash", [item("/b/1", 100), item("/b/2", 200)]);
  render(<CategoryDetail category={B} checked="none" selected={new Set()} {...noop} onToggleItem={onToggleItem} />);
  fireEvent.click(screen.getAllByRole("checkbox")[2]);
  expect(onToggleItem).toHaveBeenCalledWith("/b/2");
});

test("C grade shows reveal buttons and no checkboxes", () => {
  const C = cat("large_files", "대용량 파일", "C", "none", [item("/big", 5000)]);
  render(<CategoryDetail category={C} checked="none" selected={new Set()} {...noop} />);
  expect(screen.queryByRole("checkbox")).toBeNull();
  expect(screen.getByRole("button", { name: "Finder 에서 보기" })).toBeInTheDocument();
});

test("permission denied and running warnings with settings button", () => {
  const onOpenFDA = vi.fn();
  const A = cat("user_cache", "유저 캐시", "A", "rm", [], { permission_denied: 3, skipped_running: ["/a", "/b"] });
  render(<CategoryDetail category={A} checked="none" selected={new Set()} {...noop} onOpenFDA={onOpenFDA} />);
  expect(screen.getByText("권한 필요 3 개")).toBeInTheDocument();
  expect(screen.getByText("실행 중이라 건너뜀 2 개")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "설정 열기" }));
  expect(onOpenFDA).toHaveBeenCalled();
});

test("loading state hides stale rows and shows spinner", () => {
  const A = cat("logs", "로그", "A", "rm", [item("/Users/t/Library/Logs/x", 10)]);
  render(<CategoryDetail category={A} loading checked="none" selected={new Set()} {...noop} />);
  expect(screen.getByRole("status")).toHaveTextContent("다시 스캔 중");
  expect(screen.queryByText("~/Library/Logs/x")).toBeNull();
  expect(screen.queryAllByRole("checkbox")).toHaveLength(0);
});
