import { act, fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

const calls: string[] = [];
const { stats } = vi.hoisted(() => ({
  stats: {
    disk: { total: 1000, free: 400 }, mem_total: 100, mem_used: 50, cpu_load: 20, cpu_temp: 58.4,
    battery: { percent: 72, state: "discharging", remaining_min: 100 }, net_up_bps: 10, net_down_bps: 20,
    charge_watts: null as number | null,
  },
}));
vi.mock("../lib/api", () => {
  const ok = <T,>(v: T) => () => Promise.resolve(v);
  return {
    api: {
      traySummary: ok({ scanned_at: Math.floor(Date.now() / 1000), a_bytes: 0, trash_bytes: 0, cleanable_bytes: 0, permission_denied: 0, scanning: false }),
      systemStats: ok(stats),
      autostartGet: ok(false),
      onTrayShown: ok(() => {}),
      onBgScan: ok(() => {}),
      scanQuick: ok(null),
      traySetExpanded: (e: boolean) => { calls.push(`expand:${e}`); return Promise.resolve(); },
      memoryDetail: ok({
        breakdown: { total: 100, available: 40, active: 30, wired: 20, compressed: 10 },
        pressure_pct: 10, swap_used: 0, swap_total: 0, top_apps: [],
      }),
      diskDetail: ok(null), batteryDetail: ok(null), networkDetail: ok(null),
      showMainWindow: ok(undefined), openFullDiskAccessSettings: ok(undefined),
    },
  };
});

import { TrayView } from "./TrayView";

beforeEach(() => { calls.length = 0; });

test("cpu tile shows temperature", async () => {
  await act(async () => { render(<TrayView />); });
  expect(screen.getByText("58°C")).toBeInTheDocument();
});

test("battery tile shows incoming watts while charging", async () => {
  const before = { ...stats };
  Object.assign(stats, { battery: { percent: 8, state: "charging", remaining_min: null }, charge_watts: 18.055 });
  await act(async () => { render(<TrayView />); });
  Object.assign(stats, before);
  expect(screen.getByText("충전 중 · 18.1W")).toBeInTheDocument();
});

test("clicking a tile expands window then shows detail; clicking again collapses", async () => {
  await act(async () => { render(<TrayView />); });
  const tile = screen.getByRole("button", { name: /메모리/ });
  await act(async () => { fireEvent.click(tile); });
  expect(calls).toEqual(["expand:true"]);
  expect(tile).toHaveAttribute("aria-pressed", "true");
  expect(await screen.findByText("전체 100 B")).toBeInTheDocument();
  await act(async () => { fireEvent.click(tile); });
  expect(calls).toEqual(["expand:true", "expand:false"]);
  expect(screen.queryByLabelText("상세")).toBeNull();
});

test("switching tiles keeps window expanded", async () => {
  await act(async () => { render(<TrayView />); });
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: /메모리/ })); });
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: /Macintosh HD/ })); });
  expect(calls).toEqual(["expand:true"]);
  expect(screen.getByRole("button", { name: /Macintosh HD/ })).toHaveAttribute("aria-pressed", "true");
});
