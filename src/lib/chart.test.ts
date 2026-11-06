import { expect, test } from "vitest";
import { formatMinutes, ringSegments, sparkPath } from "./chart";

test("ringSegments splits 360 degrees by value with gaps", () => {
  const s = ringSegments([30, 10], 40, 4);
  expect(s).toHaveLength(2);
  expect(s[0].start).toBe(0);
  expect(s[0].end).toBeCloseTo(270 - 4 + 0, 5);
  expect(s[1].start).toBeCloseTo(270, 5);
  expect(s[1].end).toBeCloseTo(360 - 4, 5);
});

test("ringSegments skips zero values and leaves remainder empty", () => {
  const s = ringSegments([0, 50], 100, 0);
  expect(s).toHaveLength(1);
  expect(s[0]).toMatchObject({ index: 1, start: 0, end: 180 });
});

test("sparkPath maps values to an svg polyline within the box", () => {
  expect(sparkPath([], 100, 20)).toBe("");
  expect(sparkPath([0, 10], 100, 20)).toBe("M0,20 L100,0");
  expect(sparkPath([5, 5, 5], 100, 20)).toBe("M0,20 L50,20 L100,20");
});

test("formatMinutes", () => {
  expect(formatMinutes(276)).toBe("4시간 36분");
  expect(formatMinutes(45)).toBe("45분");
});
