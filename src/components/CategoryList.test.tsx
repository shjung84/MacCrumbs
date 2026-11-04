import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import type { CategoryResult, Grade, Item, Method } from "../lib/types";
import { CategoryList } from "./CategoryList";

const item = (path: string, bytes: number): Item => ({ path, bytes, modified: null, note: null });
const cat = (id: string, name: string, grade: Grade, method: Method, items: Item[]): CategoryResult => ({
  id, name, grade, method, total_bytes: items.reduce((s, i) => s + i.bytes, 0), items, permission_denied: 0, skipped_running: [],
});
const A = cat("logs", "로그", "A", "rm", [item("/l/1", 10), item("/l/2", 20)]);
const B = cat("ios_backups", "iOS 백업", "B", "trash", [item("/b/1", 100)]);
const C = cat("large_files", "대용량 파일", "C", "none", [item("/big", 5000)]);

const base = {
  categories: [A, B, C],
  progress: {},
  scanning: false,
  checked: () => "none" as const,
  allSelected: false,
  selectedId: null,
  sort: "size" as const,
  onSort: vi.fn(),
  onToggleAll: vi.fn(),
  onToggle: vi.fn(),
  onSelect: vi.fn(),
};

test("rows sorted by size desc show grade badge and counts", () => {
  render(<CategoryList {...base} />);
  const names = screen.getAllByRole("row").slice(1).map((r) => r.getAttribute("data-id"));
  expect(names).toEqual(["large_files", "ios_backups", "logs"]);
  expect(screen.getByText("2개 항목")).toBeInTheDocument();
  expect(screen.getByText("C")).toBeInTheDocument();
});

test("C row has disabled checkbox, A row checkbox toggles category", () => {
  const onToggle = vi.fn();
  render(<CategoryList {...base} onToggle={onToggle} />);
  const cRow = screen.getByRole("row", { name: /대용량 파일/ });
  expect(cRow.querySelector("input")).toBeDisabled();
  const aRow = screen.getByRole("row", { name: /로그/ });
  fireEvent.click(aRow.querySelector("input")!);
  expect(onToggle).toHaveBeenCalledWith(A);
});

test("clicking a row name selects it; header checkbox toggles all", () => {
  const onSelect = vi.fn();
  const onToggleAll = vi.fn();
  render(<CategoryList {...base} onSelect={onSelect} onToggleAll={onToggleAll} />);
  fireEvent.click(screen.getByText("iOS 백업"));
  expect(onSelect).toHaveBeenCalledWith("ios_backups");
  fireEvent.click(screen.getByLabelText("전체 선택"));
  expect(onToggleAll).toHaveBeenCalled();
  expect(screen.getByText("전체 선택 (3개)")).toBeInTheDocument();
});

test("sort by name orders alphabetically", () => {
  render(<CategoryList {...base} sort="name" />);
  const names = screen.getAllByRole("row").slice(1).map((r) => r.getAttribute("data-id"));
  expect(names).toEqual(["large_files", "logs", "ios_backups"]);
});
