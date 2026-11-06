import type { AppInfo } from "./types";

export const UNUSED_DAYS = 90;

export type AppFilter =
  | { kind: "all" }
  | { kind: "unused" }
  | { kind: "review" }
  | { kind: "store" }
  | { kind: "other" }
  | { kind: "vendor"; vendor: string | null };

export type AppSort = "name" | "size" | "last_used";

export const isUnused = (a: AppInfo, now: number) =>
  a.last_used === null || now - a.last_used > UNUSED_DAYS * 86_400;

const isReview = (a: AppInfo) => a.sign !== "signed";

/// 앱이 2개 이상인 제작사만 그룹, 나머지는 null(기타)
export function vendorGroups(apps: AppInfo[]): { vendor: string | null; count: number }[] {
  const counts = new Map<string, number>();
  for (const a of apps) if (a.vendor) counts.set(a.vendor, (counts.get(a.vendor) ?? 0) + 1);
  const big = [...counts.entries()].filter(([, n]) => n >= 2).sort((x, y) => y[1] - x[1] || x[0].localeCompare(y[0]));
  const bigSet = new Set(big.map(([v]) => v));
  const rest = apps.filter((a) => !a.vendor || !bigSet.has(a.vendor)).length;
  const out: { vendor: string | null; count: number }[] = big.map(([vendor, count]) => ({ vendor, count }));
  if (rest > 0) out.push({ vendor: null, count: rest });
  return out;
}

function matches(a: AppInfo, f: AppFilter, now: number, bigVendors: Set<string>) {
  switch (f.kind) {
    case "all": return true;
    case "unused": return isUnused(a, now);
    case "review": return isReview(a);
    case "store": return a.app_store;
    case "other": return !a.app_store;
    case "vendor":
      return f.vendor === null ? !a.vendor || !bigVendors.has(a.vendor) : a.vendor === f.vendor;
  }
}

export function filterApps(apps: AppInfo[], f: AppFilter, query: string, now: number): AppInfo[] {
  const big = new Set(vendorGroups(apps).flatMap((g) => (g.vendor ? [g.vendor] : [])));
  const q = query.trim().toLowerCase();
  return apps.filter(
    (a) => matches(a, f, now, big) && (!q || a.name.toLowerCase().includes(q) || (a.vendor ?? "").toLowerCase().includes(q)),
  );
}

export function filterCounts(apps: AppInfo[], now: number) {
  return {
    all: apps.length,
    unused: apps.filter((a) => isUnused(a, now)).length,
    review: apps.filter(isReview).length,
    store: apps.filter((a) => a.app_store).length,
    other: apps.filter((a) => !a.app_store).length,
  };
}

export function sortApps(apps: AppInfo[], key: AppSort): AppInfo[] {
  const arr = [...apps];
  if (key === "size") arr.sort((a, b) => b.bytes - a.bytes);
  else if (key === "last_used") arr.sort((a, b) => (a.last_used ?? -Infinity) - (b.last_used ?? -Infinity));
  else arr.sort((a, b) => a.name.localeCompare(b.name, "ko", { sensitivity: "base" }));
  return arr;
}

export const sameFilter = (a: AppFilter, b: AppFilter) =>
  a.kind === b.kind && (a.kind !== "vendor" || (b.kind === "vendor" && a.vendor === b.vendor));
