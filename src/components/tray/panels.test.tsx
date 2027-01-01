import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import type { BatteryDetail, DiskDetail, MemoryDetail, NetworkDetail } from "../../lib/types";
import { BatteryPanel } from "./BatteryPanel";
import { DiskPanel } from "./DiskPanel";
import { MemoryPanel } from "./MemoryPanel";
import { NetworkPanel } from "./NetworkPanel";

const GB = 1024 ** 3;

const mem: MemoryDetail = {
  breakdown: { total: 24 * GB, available: 6 * GB, active: 5 * GB, wired: 4 * GB, compressed: 8 * GB },
  pressure_pct: 52,
  swap_used: 392 * 1024 * 1024,
  swap_total: GB,
  top_apps: [
    { name: "CapCut", app_path: "/Applications/CapCut.app", bundle_id: "com.lemon.lvoverseas", bytes: 4 * GB, pids: [1] },
    { name: "WindowServer", app_path: null, bundle_id: null, bytes: GB, pids: [2] },
  ],
};

test("memory panel shows available, legend, pressure and swap", () => {
  render(<MemoryPanel data={mem} onQuit={vi.fn()} />);
  expect(screen.getByText("6.0 GB")).toBeInTheDocument();
  expect(screen.getByText("전체 24.0 GB")).toBeInTheDocument();
  expect(screen.getByText("활성화")).toBeInTheDocument();
  expect(screen.getByText("압축됨")).toBeInTheDocument();
  expect(screen.getByText("52%")).toBeInTheDocument();
  expect(screen.getByText("392.0 MB")).toBeInTheDocument();
});

test("quit needs confirmation and only for apps with bundle id", () => {
  const onQuit = vi.fn();
  render(<MemoryPanel data={mem} onQuit={onQuit} />);
  expect(screen.getAllByRole("button", { name: /종료/ })).toHaveLength(1);
  fireEvent.click(screen.getByRole("button", { name: "CapCut 종료" }));
  expect(onQuit).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "CapCut 종료 확인" }));
  expect(onQuit).toHaveBeenCalledWith("com.lemon.lvoverseas");
});

test("battery panel shows cycles, health and temperature", () => {
  const b: BatteryDetail = {
    status: { percent: 72, state: "discharging", remaining_min: 276 },
    health: { cycle_count: 46, design_cycles: 1000, health_pct: 96, temperature_c: 30.4 },
    charge_watts: null,
  };
  render(<BatteryPanel data={b} />);
  expect(screen.getByText("72")).toBeInTheDocument();
  expect(screen.getByText("방전 중")).toBeInTheDocument();
  expect(screen.getByText("완전 방전까지 4시간 36분 남음")).toBeInTheDocument();
  expect(screen.getByText("46 / 1000")).toBeInTheDocument();
  expect(screen.getByText("96%")).toBeInTheDocument();
  expect(screen.getByText("30°C")).toBeInTheDocument();
});

test("battery panel shows incoming watts only while charging", () => {
  const b: BatteryDetail = { status: { percent: 12, state: "charging", remaining_min: null }, health: null, charge_watts: 18.837 };
  const { rerender } = render(<BatteryPanel data={b} />);
  expect(screen.getByText("충전 중 · 18.8W")).toBeInTheDocument();
  rerender(<BatteryPanel data={{ ...b, charge_watts: null }} />);
  expect(screen.getByText("충전 중")).toBeInTheDocument();
  rerender(<BatteryPanel data={{ ...b, status: { percent: 12, state: "discharging", remaining_min: null } }} />);
  expect(screen.getByText("방전 중")).toBeInTheDocument();
});

test("battery panel does not call a missing temperature normal", () => {
  render(<BatteryPanel data={{ status: null, health: { cycle_count: 1, design_cycles: 1000, health_pct: 100, temperature_c: null }, charge_watts: null }} />);
  expect(screen.getByText("온도 정보 없음")).toBeInTheDocument();
  expect(screen.queryByText("정상 작동 범위")).not.toBeInTheDocument();
});

test("battery panel on desktop says no battery", () => {
  render(<BatteryPanel data={{ status: null, health: null, charge_watts: null }} />);
  expect(screen.getByText("이 Mac 에는 배터리가 없음")).toBeInTheDocument();
});

test("disk panel shows computing state then legend", () => {
  const base: DiskDetail = { total: 994e9, free: 188e9, breakdown: null, computing: true, smart_ok: true, temperature_c: 40, trash_bytes: 2e9 };
  const { rerender } = render(<DiskPanel data={base} />);
  expect(screen.getByText("파일 종류 분석 중…")).toBeInTheDocument();
  expect(screen.getByText("정상")).toBeInTheDocument();
  expect(screen.getByText("40°C")).toBeInTheDocument();
  rerender(
    <DiskPanel data={{ ...base, computing: false, breakdown: { video: 300e9, apps: 39e9, images: 5e9, documents: 4e9, audio: 1e9, other: 400e9, other_parts: [{ label: "앱 데이터·캐시 (~/Library)", bytes: 300e9 }, { label: "macOS 시스템·스냅샷", bytes: 100e9 }], computed_at: 0 } }} />,
  );
  expect(screen.getByText("동영상")).toBeInTheDocument();
  expect(screen.getByText("응용 프로그램")).toBeInTheDocument();
  expect(screen.getByText("기타 세부")).toBeInTheDocument();
  expect(screen.getByText("앱 데이터·캐시 (~/Library)")).toBeInTheDocument();
  expect(screen.getByText("macOS 시스템·스냅샷")).toBeInTheDocument();
});

test("network panel warns on open wifi and runs speed test", () => {
  const onSpeedTest = vi.fn();
  const n: NetworkDetail = {
    rx_total: 3.69e9, tx_total: 700e6, up_bps: 39 * 1024, down_bps: 14.9 * 1024 * 1024,
    history: [[1, 2], [3, 4]], wifi: { ssid: null, security: "개방", open: true, phy_mode: "802.11ac" },
  };
  const { rerender } = render(<NetworkPanel data={n} speed={null} testing={false} onSpeedTest={onSpeedTest} />);
  expect(screen.getByText(/개방 Wi-Fi/)).toBeInTheDocument();
  expect(screen.getByText("Wi-Fi 연결")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "속도 테스트" }));
  expect(onSpeedTest).toHaveBeenCalled();
  rerender(<NetworkPanel data={n} speed={null} testing onSpeedTest={onSpeedTest} />);
  expect(screen.getByRole("button", { name: /측정 중/ })).toBeDisabled();
  rerender(<NetworkPanel data={n} speed={{ down_bps: 35e6, up_bps: 34e6, rpm: 958, base_rtt_ms: 13.8 }} testing={false} onSpeedTest={onSpeedTest} />);
  expect(screen.getByText("958 RPM")).toBeInTheDocument();
});
