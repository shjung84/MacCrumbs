import { expect, test } from "vitest";
import { formatBytes } from "./format";

test("formatBytes", () => {
  expect(formatBytes(0)).toBe("0 B");
  expect(formatBytes(1536)).toBe("1.5 KB");
  expect(formatBytes(4509715660)).toBe("4.2 GB");
  expect(formatBytes(999)).toBe("999 B");
});
