export type Grade = "A" | "B" | "C";
export type Method = "rm" | "trash" | "none";

export interface Item {
  path: string;
  bytes: number;
  modified: number | null;
  note: string | null;
  bundle?: string | null;
}

export interface CategoryResult {
  id: string;
  name: string;
  grade: Grade;
  method: Method;
  total_bytes: number;
  items: Item[];
  permission_denied: number;
  skipped_running: string[];
}

export interface ScanResult {
  scanned_at: number;
  categories: CategoryResult[];
}

export interface Selection {
  category: string;
  paths: string[];
}

export interface Failure {
  path: string;
  reason: string;
}

export interface CleanResult {
  freed_bytes: number;
  trashed_bytes: number;
  failed: Failure[];
  skipped: Failure[];
}

export interface DiskUsage {
  total: number;
  free: number;
}

export interface ScanProgress {
  category: string;
  status: "running" | "done" | "error";
  bytes: number;
  count: number;
}

export interface CleanProgress {
  done: number;
  total: number;
  bytes_freed: number;
}

export interface Battery {
  percent: number;
  state: "charging" | "discharging" | "charged" | "unknown";
  remaining_min: number | null;
}

export interface SystemStats {
  disk: DiskUsage;
  mem_total: number;
  mem_used: number;
  cpu_load: number;
  battery: Battery | null;
  net_up_bps: number;
  net_down_bps: number;
}

export interface TraySummary {
  scanned_at: number | null;
  a_bytes: number;
  trash_bytes: number;
  cleanable_bytes: number;
  permission_denied: number;
  scanning: boolean;
}
