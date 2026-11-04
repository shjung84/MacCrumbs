import { expect, test } from "vitest";
import { formatRate, recommend } from "./recommend";

const GB = 1 << 30;

test("trash over 1GB recommends emptying", () => {
  const r = recommend({ trash_bytes: 2 * GB, a_bytes: 2 * GB, permission_denied: 0 });
  expect(r.map((x) => x.id)).toEqual(["trash"]);
  expect(r[0].title).toContain("2.0 GB");
});

test("gradeA excludes trash bytes", () => {
  const r = recommend({ trash_bytes: 1 * GB, a_bytes: 1.5 * GB, permission_denied: 0 });
  expect(r.map((x) => x.id)).toEqual(["trash"]);
  const r2 = recommend({ trash_bytes: 0, a_bytes: 3 * GB, permission_denied: 0 });
  expect(r2.map((x) => x.id)).toEqual(["gradeA"]);
});

test("permission denied recommends settings", () => {
  const r = recommend({ trash_bytes: 0, a_bytes: 0, permission_denied: 4 });
  expect(r).toEqual([{ id: "permission", title: "권한 없어 못 본 폴더 4 개", action: "권한 설정" }]);
});

test("nothing over threshold gives empty list", () => {
  expect(recommend({ trash_bytes: 100, a_bytes: 100, permission_denied: 0 })).toEqual([]);
});

test("formatRate", () => {
  expect(formatRate(951)).toBe("951 B/s");
  expect(formatRate(1229)).toBe("1.2 KB/s");
  expect(formatRate(3.4 * 1024 * 1024)).toBe("3.4 MB/s");
});
