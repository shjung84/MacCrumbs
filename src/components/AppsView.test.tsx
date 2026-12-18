import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import type { AppInfo } from "../lib/types";

const now = Math.floor(Date.now() / 1000);
const app = (name: string, o: Partial<AppInfo> = {}): AppInfo => ({
  path: `/Applications/${name}.app`, name, alt_names: [name], bundle_id: `com.x.${name}`, version: "1.0", bytes: 1024 * 1024,
  last_used: now - 86_400, app_store: false, vendor: null, team_id: null, sign: "signed", needs_admin: false, running: false, icon: null, members: [], uninstaller: null, ...o,
});
const apps = [app("Chrome", { vendor: "Google LLC" }), app("Keynote", { app_store: true, needs_admin: true, vendor: "Apple" })];

const uninstallApp = vi.fn();
const runUninstaller = vi.fn((_p: string) => Promise.resolve());
const finder = vi.fn((_p: string) => Promise.resolve());
vi.mock("../lib/api", () => ({
  api: {
    appsList: () => Promise.resolve({ apps, computing: false, done: 2, total: 2 }),
    onAppsProgress: () => Promise.resolve(() => {}),
    appRelated: (p: string) =>
      Promise.resolve(
        p.includes("Chrome")
          ? [
              { path: "/Users/t/Library/Caches/com.x.Chrome", bytes: 2048, system: false },
              { path: "/Library/LaunchDaemons/com.x.Chrome.plist", bytes: 10, system: true },
            ]
          : [],
      ),
    uninstallApp: (path: string, files: string[]) => uninstallApp(path, files),
    uninstallAppWithFinder: (p: string) => finder(p),
    runUninstaller: (p: string) => runUninstaller(p),
  },
}));

import { AppsView } from "./AppsView";

beforeEach(() => {
  uninstallApp.mockReset();
  finder.mockClear();
});

async function mount() {
  await act(async () => { render(<AppsView onShowLeftovers={vi.fn()} />); });
}

test("lists apps with filter counts and badges", async () => {
  await mount();
  expect(screen.getByRole("button", { name: /모든 응용 프로그램\s*2/ })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /App Store\s*1/ })).toBeInTheDocument();
  expect(screen.getByText("Chrome")).toBeInTheDocument();
  expect(screen.getByText("관리자")).toBeInTheDocument();
});

test("store filter narrows the list", async () => {
  await mount();
  fireEvent.click(screen.getByRole("button", { name: /App Store\s*1/ }));
  expect(screen.queryByText("Chrome")).toBeNull();
  expect(screen.getByText("Keynote")).toBeInTheDocument();
});

test("detail shows related files; system files are disabled", async () => {
  await mount();
  await act(async () => { fireEvent.click(screen.getByText("Chrome")); });
  const detail = screen.getByLabelText("앱 상세");
  expect(within(detail).getByText("~/Library/Caches/com.x.Chrome")).toBeInTheDocument();
  const sys = within(detail).getByLabelText("/Library/LaunchDaemons/com.x.Chrome.plist 선택");
  expect(sys).toBeDisabled();
  expect(within(detail).getByText("관리자 권한 필요 · 직접 삭제")).toBeInTheDocument();
});

test("uninstall sends app with only user files after confirmation", async () => {
  uninstallApp.mockResolvedValue({ app_removed: true, trashed_bytes: 3000, failed: [], needs_admin: false, still_running: false });
  await mount();
  await act(async () => { fireEvent.click(screen.getByLabelText("Chrome 선택")); });
  fireEvent.click(screen.getByRole("button", { name: /제거 \(1\)/ }));
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: "휴지통으로 이동" })); });
  expect(uninstallApp).toHaveBeenCalledWith("/Applications/Chrome.app", ["/Users/t/Library/Caches/com.x.Chrome"]);
  expect(await screen.findByText(/1개 앱을 휴지통으로 옮겼음/)).toBeInTheDocument();
});

test("admin-required failure offers Finder removal", async () => {
  uninstallApp.mockResolvedValue({ app_removed: false, trashed_bytes: 0, failed: [{ path: "/Applications/Keynote.app", reason: "permission" }], needs_admin: true, still_running: false });
  await mount();
  await act(async () => { fireEvent.click(screen.getByLabelText("Keynote 선택")); });
  fireEvent.click(screen.getByRole("button", { name: /제거 \(1\)/ }));
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: "휴지통으로 이동" })); });
  const btn = await screen.findByRole("button", { name: "Keynote Finder 로 삭제" });
  await act(async () => { fireEvent.click(btn); });
  expect(finder).toHaveBeenCalledWith("/Applications/Keynote.app");
});

test("unused preset opens with unused filter and oldest-first sort", async () => {
  await act(async () => { render(<AppsView preset="unused" onShowLeftovers={vi.fn()} />); });
  expect(screen.getByRole("button", { name: /사용 안 함/ })).toHaveClass("on");
  expect(screen.getByLabelText("정렬")).toHaveValue("last_used");
  expect(screen.queryByText("Chrome")).not.toBeInTheDocument();
});

test("suite shows as one folder with members and runs its uninstaller", async () => {
  apps.push(
    app("ASTx", {
      path: "/Applications/AhnLab",
      members: [
        { name: "astxAgent", path: "/Applications/AhnLab/ASTx/astxAgent.app", bundle_id: "a" },
        { name: "AhnReport", path: "/Applications/AhnLab/ASTx/system/AhnReport.app", bundle_id: "r" },
        { name: "Uninstaller", path: "/Applications/AhnLab/ASTx/Uninstaller.app", bundle_id: "u" },
      ],
      uninstaller: "/Applications/AhnLab/ASTx/Uninstaller.app",
    }),
  );
  try {
    await mount();
    expect(screen.getByText("묶음 · 앱 3개")).toBeInTheDocument();
    await act(async () => { fireEvent.click(screen.getByText("ASTx")); });
    expect(screen.getByText(/하나씩 지우면 안 됨/)).toBeInTheDocument();
    expect(screen.getByText("ASTx/system/AhnReport.app")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "언인스톨러 실행" }));
    expect(runUninstaller).toHaveBeenCalledWith("/Applications/AhnLab");
  } finally {
    apps.pop();
  }
});
