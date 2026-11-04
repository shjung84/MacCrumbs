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
} from "./types";

export const api = {
  scanAll: () => invoke<ScanResult>("scan_all"),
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
