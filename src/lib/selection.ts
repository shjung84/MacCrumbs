import type { CategoryResult, Selection } from "./types";

export type SelectionState = Record<string, Set<string>>;

export type SelectionAction =
  | { type: "toggleCategory"; category: CategoryResult }
  | { type: "toggleItem"; category: CategoryResult; path: string }
  | { type: "selectAllGradeA"; categories: CategoryResult[] }
  | { type: "selectAll"; categories: CategoryResult[] }
  | { type: "clear" }
  | { type: "reconcile"; categories: CategoryResult[] };

const allPaths = (c: CategoryResult) => new Set(c.items.map((i) => i.path));
// 카테고리 체크·전체 선택 대상. manual 항목 제외, 전부 manual 이면 전체
const bulkPaths = (c: CategoryResult) => {
  const auto = c.items.filter((i) => !i.manual);
  return new Set((auto.length > 0 ? auto : c.items).map((i) => i.path));
};
const hasAll = (cur: Set<string> | undefined, paths: Set<string>) =>
  !!cur && paths.size > 0 && [...paths].every((p) => cur.has(p));

// 전체 선택에서 제외. 직접 골라야만 선택
export const MANUAL_ONLY = new Set(["large_files"]);
const bulkSelectable = (c: CategoryResult) => c.grade !== "C" && c.items.length > 0 && !MANUAL_ONLY.has(c.id);

function withCategory(s: SelectionState, id: string, paths: Set<string>): SelectionState {
  const next = { ...s };
  if (paths.size === 0) delete next[id];
  else next[id] = paths;
  return next;
}

export function selectionReducer(s: SelectionState, a: SelectionAction): SelectionState {
  switch (a.type) {
    case "toggleCategory": {
      const c = a.category;
      if (c.grade === "C") return s;
      return withCategory(s, c.id, hasAll(s[c.id], bulkPaths(c)) ? new Set() : bulkPaths(c));
    }
    case "toggleItem": {
      const c = a.category;
      if (c.grade !== "B") return s;
      const cur = new Set(s[c.id] ?? []);
      if (cur.has(a.path)) cur.delete(a.path);
      else cur.add(a.path);
      return withCategory(s, c.id, cur);
    }
    case "selectAllGradeA": {
      let next = s;
      for (const c of a.categories) {
        if (c.grade === "A" && c.items.length > 0) next = withCategory(next, c.id, allPaths(c));
      }
      return next;
    }
    case "selectAll": {
      let next = s;
      for (const c of a.categories) {
        if (bulkSelectable(c)) next = withCategory(next, c.id, bulkPaths(c));
      }
      return next;
    }
    case "clear":
      return {};
    case "reconcile": {
      let next: SelectionState = {};
      for (const c of a.categories) {
        const cur = s[c.id];
        if (!cur) continue;
        const live = allPaths(c);
        const kept = new Set([...cur].filter((p) => live.has(p)));
        next = withCategory(next, c.id, kept);
      }
      return next;
    }
  }
}

export function isCategoryChecked(s: SelectionState, c: CategoryResult): "all" | "some" | "none" {
  const cur = s[c.id];
  if (!cur || cur.size === 0 || c.items.length === 0) return "none";
  return cur.size >= c.items.length ? "all" : "some";
}

// A·B 전부 선택됐는지 (선택 가능한 항목이 하나도 없으면 false)
export function isAllSelected(s: SelectionState, categories: CategoryResult[]): boolean {
  const selectable = categories.filter(bulkSelectable);
  if (selectable.length === 0) return false;
  return selectable.every((c) => hasAll(s[c.id], bulkPaths(c)));
}

export function totals(s: SelectionState, categories: CategoryResult[]) {
  let count = 0;
  let bytes = 0;
  let rm = 0;
  let trash = 0;
  for (const c of categories) {
    const cur = s[c.id];
    if (!cur) continue;
    for (const i of c.items) {
      if (!cur.has(i.path)) continue;
      count++;
      bytes += i.bytes;
      if (c.method === "trash") trash += i.bytes;
      else rm += i.bytes;
    }
  }
  return { count, bytes, rm, trash };
}

export function toSelections(s: SelectionState): Selection[] {
  return Object.entries(s)
    .filter(([, paths]) => paths.size > 0)
    .map(([category, paths]) => ({ category, paths: [...paths] }));
}
