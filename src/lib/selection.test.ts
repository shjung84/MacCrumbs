import { describe, expect, test } from "vitest";
import type { CategoryResult, Grade, Item, Method } from "./types";
import {
  isAllSelected,
  isCategoryChecked,
  selectionReducer,
  toSelections,
  totals,
  type SelectionState,
} from "./selection";

const item = (path: string, bytes: number): Item => ({ path, bytes, modified: null, note: null });
const cat = (id: string, grade: Grade, method: Method, items: Item[]): CategoryResult => ({
  id,
  name: id,
  grade,
  method,
  total_bytes: items.reduce((s, i) => s + i.bytes, 0),
  items,
  permission_denied: 0,
  skipped_running: [],
});

const A = cat("user_cache", "A", "rm", [item("/c/x", 10), item("/c/y", 20)]);
const B = cat("ios_backups", "B", "trash", [item("/b/1", 100), item("/b/2", 200)]);
const C = cat("large_files", "C", "none", [item("/l/big", 5000)]);

describe("selectionReducer", () => {
  test("toggleCategory on A selects all items", () => {
    const s = selectionReducer({}, { type: "toggleCategory", category: A });
    expect(isCategoryChecked(s, A)).toBe("all");
    expect(totals(s, [A]).bytes).toBe(30);
  });

  test("toggleCategory on fully selected A clears it", () => {
    let s = selectionReducer({}, { type: "toggleCategory", category: A });
    s = selectionReducer(s, { type: "toggleCategory", category: A });
    expect(isCategoryChecked(s, A)).toBe("none");
  });

  test("B items start unselected; toggleItem selects one", () => {
    const s = selectionReducer({}, { type: "toggleItem", category: B, path: "/b/2" });
    expect(isCategoryChecked(s, B)).toBe("some");
    expect(totals(s, [B])).toEqual({ count: 1, bytes: 200, rm: 0, trash: 200 });
  });

  test("toggleCategory on partially selected B selects all, then none", () => {
    let s: SelectionState = selectionReducer({}, { type: "toggleItem", category: B, path: "/b/2" });
    s = selectionReducer(s, { type: "toggleCategory", category: B });
    expect(isCategoryChecked(s, B)).toBe("all");
    s = selectionReducer(s, { type: "toggleCategory", category: B });
    expect(isCategoryChecked(s, B)).toBe("none");
  });

  test("C is never selectable", () => {
    expect(selectionReducer({}, { type: "toggleCategory", category: C })).toEqual({});
    expect(selectionReducer({}, { type: "toggleItem", category: C, path: "/l/big" })).toEqual({});
  });

  test("selectAllGradeA ignores B and C", () => {
    const s = selectionReducer({}, { type: "selectAllGradeA", categories: [A, B, C] });
    expect(totals(s, [A, B, C])).toEqual({ count: 2, bytes: 30, rm: 30, trash: 0 });
  });

  test("selectAll selects A and B but not C", () => {
    const s = selectionReducer({}, { type: "selectAll", categories: [A, B, C] });
    expect(totals(s, [A, B, C])).toEqual({ count: 4, bytes: 330, rm: 30, trash: 300 });
    expect(isCategoryChecked(s, C)).toBe("none");
  });

  test("isAllSelected is true only when every A and B item is selected", () => {
    let s = selectionReducer({}, { type: "selectAll", categories: [A, B, C] });
    expect(isAllSelected(s, [A, B, C])).toBe(true);
    s = selectionReducer(s, { type: "toggleItem", category: B, path: "/b/1" });
    expect(isAllSelected(s, [A, B, C])).toBe(false);
    expect(isAllSelected({}, [C])).toBe(false);
  });

  test("large_files is excluded from selectAll but can be picked by hand", () => {
    const L = cat("large_files", "B", "trash", [item("/big/1", 5000)]);
    let s = selectionReducer({}, { type: "selectAll", categories: [A, B, L] });
    expect(isCategoryChecked(s, L)).toBe("none");
    expect(isAllSelected(s, [A, B, L])).toBe(true);
    s = selectionReducer(s, { type: "toggleItem", category: L, path: "/big/1" });
    expect(isCategoryChecked(s, L)).toBe("all");
  });

  test("manual items are skipped by category toggle and selectAll", () => {
    const M = cat("media_cache", "B", "trash", [item("/m/smart", 900), { ...item("/m/effect", 50), manual: true }]);
    let s = selectionReducer({}, { type: "toggleCategory", category: M });
    expect([...s.media_cache]).toEqual(["/m/smart"]);
    expect(isCategoryChecked(s, M)).toBe("some");
    s = selectionReducer(s, { type: "toggleCategory", category: M });
    expect(isCategoryChecked(s, M)).toBe("none");
    s = selectionReducer({}, { type: "selectAll", categories: [M] });
    expect(totals(s, [M]).bytes).toBe(900);
    expect(isAllSelected(s, [M])).toBe(true);
    s = selectionReducer(s, { type: "toggleItem", category: M, path: "/m/effect" });
    expect(isCategoryChecked(s, M)).toBe("all");
  });

  test("reconcile drops paths no longer present", () => {
    let s = selectionReducer({}, { type: "toggleCategory", category: A });
    const A2 = cat("user_cache", "A", "rm", [item("/c/x", 10)]);
    s = selectionReducer(s, { type: "reconcile", categories: [A2] });
    expect(totals(s, [A2]).count).toBe(1);
  });

  test("clear empties everything", () => {
    let s = selectionReducer({}, { type: "toggleCategory", category: A });
    s = selectionReducer(s, { type: "clear" });
    expect(totals(s, [A]).count).toBe(0);
  });

  test("toSelections groups by category and skips empty", () => {
    let s = selectionReducer({}, { type: "toggleCategory", category: A });
    s = selectionReducer(s, { type: "toggleItem", category: B, path: "/b/1" });
    expect(toSelections(s)).toEqual([
      { category: "user_cache", paths: ["/c/x", "/c/y"] },
      { category: "ios_backups", paths: ["/b/1"] },
    ]);
  });
});

test("toggleItem on A category is ignored", () => {
  const s = selectionReducer({}, { type: "toggleItem", category: A, path: "/c/x" });
  expect(s).toEqual({});
});
