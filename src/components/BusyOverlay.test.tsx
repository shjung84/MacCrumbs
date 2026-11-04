import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { BusyOverlay } from "./BusyOverlay";

test("shows determinate progress with counts and freed bytes", () => {
  render(<BusyOverlay phase="cleaning" done={3} total={10} bytes={1536} />);
  const bar = screen.getByRole("progressbar");
  expect(bar).toHaveAttribute("aria-valuenow", "30");
  expect(screen.getByText("정리 중")).toBeInTheDocument();
  expect(screen.getByText("3 / 10 항목 · 1.5 KB 확보")).toBeInTheDocument();
});

test("preparing and rescanning are indeterminate", () => {
  const { rerender } = render(<BusyOverlay phase="preparing" done={0} total={0} bytes={0} />);
  expect(screen.getByRole("progressbar")).not.toHaveAttribute("aria-valuenow");
  expect(screen.getByText("정리 준비 중")).toBeInTheDocument();
  rerender(<BusyOverlay phase="rescanning" done={10} total={10} bytes={0} />);
  expect(screen.getByText("결과 확인 중")).toBeInTheDocument();
  expect(screen.getByRole("progressbar")).not.toHaveAttribute("aria-valuenow");
});

test("overlay blocks interaction and is announced", () => {
  render(<BusyOverlay phase="cleaning" done={1} total={2} bytes={0} />);
  const dlg = screen.getByRole("alertdialog");
  expect(dlg).toHaveAttribute("aria-busy", "true");
});
