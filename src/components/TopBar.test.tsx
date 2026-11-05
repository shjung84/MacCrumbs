import { expect, test } from "vitest";
import { formatScanTime } from "./TopBar";

test("formatScanTime shows 오늘 for same day, date otherwise", () => {
  const now = new Date(2026, 10, 4, 23, 30);
  const today = Math.floor(new Date(2026, 10, 4, 23, 10).getTime() / 1000);
  const earlier = Math.floor(new Date(2026, 9, 22, 9, 5).getTime() / 1000);
  expect(formatScanTime(today, now)).toBe("오늘 23:10");
  expect(formatScanTime(earlier, now)).toBe("10. 22. 09:05");
});

import { render, screen } from "@testing-library/react";
import { TopBar } from "./TopBar";

const handlers = { onRescan: () => {}, onToggleAutostart: () => {}, onOpenHistory: () => {}, onOpenFDA: () => {} };

test("scanning shows prominent status with progress and busy button", () => {
  render(<TopBar scannedAt={null} scanning scanDone={3} scanTotal={12} autostart={false} {...handlers} />);
  const status = screen.getByRole("status");
  expect(status).toHaveTextContent("스캔 중 3/12");
  expect(status).toHaveClass("scanning");
  expect(screen.getByRole("button", { name: /스캔 중/ })).toBeDisabled();
  expect(screen.queryByRole("progressbar")).toBeNull();
});

test("idle shows last scan time and no progress line", () => {
  const t = Math.floor(Date.now() / 1000);
  render(<TopBar scannedAt={t} scanning={false} scanDone={0} scanTotal={12} autostart={false} {...handlers} />);
  expect(screen.getByRole("status")).toHaveTextContent(/마지막 스캔: 오늘/);
  expect(screen.queryByRole("progressbar")).toBeNull();
  expect(screen.getByRole("button", { name: "다시 스캔" })).toBeEnabled();
});
