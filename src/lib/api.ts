import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  CategoryResult,
  CleanProgress,
  CleanResult,
  DiskUsage,
  ScanProgress,
  ScanResult,
  Selection,
  SystemStats,
  TraySummary,
} from "./types";

export const api = {
  scanAll: () => invoke<ScanResult>("scan_all"),
  scanQuick: () => invoke<ScanResult>("scan_quick"),
  traySummary: () => invoke<TraySummary>("tray_summary"),
  systemStats: () => invoke<SystemStats>("system_stats"),
  showMainWindow: () => invoke<void>("show_main_window"),
  hideTrayWindow: () => invoke<void>("hide_tray_window"),
  quitApp: () => invoke<void>("quit_app"),
  autostartGet: () => invoke<boolean>("autostart_get"),
  autostartSet: (enabled: boolean) => invoke<void>("autostart_set", { enabled }),
  onTrayShown: (cb: () => void) => listen("tray:shown", () => cb()),
  onBgScan: (cb: () => void) => listen("bg:scan", () => cb()),
  scanCategory: (id: string) => invoke<CategoryResult>("scan_category", { id }),
  clean: (selection: Selection[]) => invoke<CleanResult>("clean", { selection }),
  diskUsage: () => invoke<DiskUsage>("disk_usage_cmd"),
  revealInFinder: (path: string) => invoke<void>("reveal_in_finder", { path }),
  openHistoryFolder: () => invoke<void>("open_history_folder"),
  openFullDiskAccessSettings: () => invoke<void>("open_full_disk_access_settings"),
  onScanProgress: (cb: (p: ScanProgress) => void) =>
    listen<ScanProgress>("scan:progress", (e) => cb(e.payload)),
  onCleanProgress: (cb: (p: CleanProgress) => void) =>
    listen<CleanProgress>("clean:progress", (e) => cb(e.payload)),
};
