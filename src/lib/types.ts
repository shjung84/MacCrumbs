export type Grade = "A" | "B" | "C";
export type Method = "rm" | "trash" | "none";

export interface Item {
  path: string;
  bytes: number;
  modified: number | null;
  note: string | null;
  bundle?: string | null;
  // 일괄 선택 제외. 직접 골라야만 선택
  manual?: boolean;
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
  cpu_temp: number | null;
  charge_watts: number | null;
}

export interface TraySummary {
  scanned_at: number | null;
  a_bytes: number;
  trash_bytes: number;
  cleanable_bytes: number;
  permission_denied: number;
  scanning: boolean;
}

export interface AppMem {
  name: string;
  app_path: string | null;
  bundle_id: string | null;
  bytes: number;
  pids: number[];
}

export interface MemoryDetail {
  breakdown: { total: number; available: number; active: number; wired: number; compressed: number };
  pressure_pct: number | null;
  swap_used: number;
  swap_total: number;
  top_apps: AppMem[];
}

export interface BatteryDetail {
  status: Battery | null;
  health: { cycle_count: number; design_cycles: number; health_pct: number; temperature_c: number | null } | null;
  charge_watts: number | null;
}

export interface DiskBreakdown {
  video: number;
  apps: number;
  images: number;
  documents: number;
  audio: number;
  other: number;
  other_parts: OtherPart[];
  computed_at: number;
}

export interface OtherPart {
  label: string;
  bytes: number;
}

export interface DiskDetail {
  total: number;
  free: number;
  breakdown: DiskBreakdown | null;
  computing: boolean;
  smart_ok: boolean | null;
  temperature_c: number | null;
  trash_bytes: number | null;
}

export interface WifiInfo {
  ssid: string | null;
  security: string;
  open: boolean;
  phy_mode: string | null;
}

export interface NetworkDetail {
  rx_total: number;
  tx_total: number;
  up_bps: number;
  down_bps: number;
  history: [number, number][];
  wifi: WifiInfo | null;
}

export interface SpeedResult {
  down_bps: number;
  up_bps: number;
  rpm: number | null;
  base_rtt_ms: number | null;
}

export type SignState = "signed" | "adhoc" | "unsigned";

export interface AppInfo {
  path: string;
  name: string;
  alt_names: string[];
  bundle_id: string;
  version: string | null;
  bytes: number;
  last_used: number | null;
  app_store: boolean;
  vendor: string | null;
  team_id: string | null;
  sign: SignState;
  needs_admin: boolean;
  running: boolean;
  icon: string | null;
  members: SuiteMember[];
  uninstaller: string | null;
}

export interface SuiteMember {
  name: string;
  path: string;
  bundle_id: string;
}

export interface RelatedFile {
  path: string;
  bytes: number;
  system: boolean;
}

export interface AppsList {
  apps: AppInfo[];
  computing: boolean;
  done: number;
  total: number;
}

export interface UninstallResult {
  app_removed: boolean;
  trashed_bytes: number;
  failed: Failure[];
  needs_admin: boolean;
  still_running: boolean;
}

export interface RunningApp {
  bundle: string;
  name: string;
}
