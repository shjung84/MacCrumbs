import { expect, test } from "vitest";
import type { AppInfo } from "./types";
import { filterApps, filterCounts, sortApps, vendorGroups, type AppFilter } from "./appsFilter";

const NOW = 1_800_000_000;
const DAY = 86_400;
const app = (name: string, o: Partial<AppInfo> = {}): AppInfo => ({
  path: `/Applications/${name}.app`, name, alt_names: [name], bundle_id: `com.x.${name}`, version: "1", bytes: 100,
  last_used: NOW - DAY, app_store: false, vendor: null, team_id: null, sign: "signed", needs_admin: false, running: false, icon: null, members: [], uninstaller: null, ...o,
});

const apps = [
  app("Chrome", { vendor: "Google LLC", bytes: 900, last_used: NOW - 2 * DAY }),
  app("Keynote", { vendor: "Apple", app_store: true, bytes: 500, last_used: null }),
  app("Pages", { vendor: "Apple", app_store: true, bytes: 300, last_used: NOW - 200 * DAY }),
  app("veraport", { vendor: "WIZVERA Co., Ltd.", sign: "unsigned", bytes: 10 }),
  app("Tool", { sign: "adhoc", bytes: 50, last_used: NOW - 91 * DAY }),
];

const names = (xs: AppInfo[]) => xs.map((a) => a.name);
const f = (k: AppFilter) => names(filterApps(apps, k, "", NOW));

test("filters by kind", () => {
  expect(f({ kind: "all" })).toEqual(["Chrome", "Keynote", "Pages", "veraport", "Tool"]);
  expect(f({ kind: "unused" })).toEqual(["Keynote", "Pages", "Tool"]);
  expect(f({ kind: "review" })).toEqual(["veraport", "Tool"]);
  expect(f({ kind: "store" })).toEqual(["Keynote", "Pages"]);
  expect(f({ kind: "other" })).toEqual(["Chrome", "veraport", "Tool"]);
  expect(f({ kind: "vendor", vendor: "Apple" })).toEqual(["Keynote", "Pages"]);
  expect(f({ kind: "vendor", vendor: null })).toEqual(["Chrome", "veraport", "Tool"]);
});

test("search matches name or vendor case-insensitively", () => {
  expect(names(filterApps(apps, { kind: "all" }, "goo", NOW))).toEqual(["Chrome"]);
  expect(names(filterApps(apps, { kind: "all" }, "KEY", NOW))).toEqual(["Keynote"]);
});

test("vendor groups keep vendors with 2+ apps, rest go to 기타", () => {
  expect(vendorGroups(apps)).toEqual([
    { vendor: "Apple", count: 2 },
    { vendor: null, count: 3 },
  ]);
});

test("filter counts", () => {
  expect(filterCounts(apps, NOW)).toEqual({ all: 5, unused: 3, review: 2, store: 2, other: 3 });
});

test("sorts by name, size desc, last used (never used first)", () => {
  expect(names(sortApps(apps, "size"))).toEqual(["Chrome", "Keynote", "Pages", "Tool", "veraport"]);
  expect(names(sortApps(apps, "name"))).toEqual(["Chrome", "Keynote", "Pages", "Tool", "veraport"]);
  expect(names(sortApps(apps, "last_used"))).toEqual(["Keynote", "Pages", "Tool", "Chrome", "veraport"]);
});
