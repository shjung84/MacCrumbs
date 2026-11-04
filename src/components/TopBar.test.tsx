import { expect, test } from "vitest";
import { formatScanTime } from "./TopBar";

test("formatScanTime shows 오늘 for same day, date otherwise", () => {
  const now = new Date(2026, 10, 4, 23, 30);
  const today = Math.floor(new Date(2026, 10, 4, 23, 10).getTime() / 1000);
  const earlier = Math.floor(new Date(2026, 9, 22, 9, 5).getTime() / 1000);
  expect(formatScanTime(today, now)).toBe("오늘 23:10");
  expect(formatScanTime(earlier, now)).toBe("10. 22. 09:05");
});
