import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import type { CategoryResult, Grade } from "../lib/types";
import { CategoryGrid } from "./CategoryGrid";

const cat = (id: string, name: string, grade: Grade, bytes: number): CategoryResult => ({
  id, name, grade, method: "rm", total_bytes: bytes,
  items: [{ path: `/x/${id}`, bytes, modified: null, note: null }],
  permission_denied: 0, skipped_running: [],
});

const base = {
  progress: {}, scanning: false, checked: () => "none" as const, allSelected: false, sort: "size" as const,
  onSort: vi.fn(), onToggleAll: vi.fn(), onToggle: vi.fn(), onSelect: vi.fn(),
};

test("cards sorted by size; C card has no checkbox", () => {
  render(<CategoryGrid {...base} categories={[cat("logs", "로그", "A", 10), cat("dl", "다운로드", "C", 99)]} />);
  const cards = screen.getAllByRole("button", { name: /로그|다운로드/ });
  expect(cards.map((c) => c.getAttribute("aria-label"))).toEqual(["다운로드", "로그"]);
  expect(screen.queryByLabelText("다운로드 선택")).toBeNull();
  expect(screen.getByText("확인용")).toBeInTheDocument();
});

test("checkbox toggles without navigating; card click navigates", () => {
  const onToggle = vi.fn();
  const onSelect = vi.fn();
  render(<CategoryGrid {...base} onToggle={onToggle} onSelect={onSelect} categories={[cat("logs", "로그", "A", 10)]} />);
  fireEvent.click(screen.getByLabelText("로그 선택"));
  expect(onToggle).toHaveBeenCalled();
  expect(onSelect).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "로그" }));
  expect(onSelect).toHaveBeenCalledWith("logs");
});
