# 상단바 요약 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 상단바 아이콘 + 클릭 시 뜨는 팝오버에 권장사항·Mac 개요·정리 가능 용량을 보여주고, 메인 창 없이도 앱이 상주하게 한다.

**Architecture:** Rust 에 `stats.rs`(sysinfo·pmset) 와 `tray.rs`(아이콘·팝오버 창·메뉴·백그라운드 스캔 타이머) 를 추가하고 기존 `AppState` 를 공유한다. React 는 창 라벨이 `tray` 이면 `TrayView` 를 렌더한다. `scan_all` 의 스캔 코어를 `scan_core(skip_large)` 로 빼서 `scan_quick` 과 공유한다.

**Tech Stack:** 기존 + `tauri` features `tray-icon`, `image-png` + `tauri-plugin-autostart`.

**Spec:** `docs/superpowers/specs/2026-11-04-cleanmac-design.md` 13장

## Global Constraints

- 기존 플랜의 Global Constraints 전부 유지
- 팝오버 창 라벨 `tray`, 360×560, decorations false, always_on_top, skip_taskbar, 포커스 잃으면 hide
- 메인 창 `CloseRequested` → `prevent_close` + hide
- 백그라운드 스캔은 `large_files` 제외, 시작 직후 1회 + 30분 주기
- 배터리 파싱 실패 시 `None` (크래시 금지). sysinfo 실패도 0 으로
- 커밋은 사용자 요청 시에만. Commit 단계 = 스테이징

## Review Focus

1. 팝오버가 열린 채 메인 창 "정리" 중 백그라운드 스캔이 돌아 스냅샷이 바뀜 → clean 은 요청 시점 스냅샷 clone 을 쓰므로 안전해야 함 → Task 2 에서 `scan_core` 가 `store()` 를 원자적으로 호출하는지 확인
2. 배터리 없는 Mac (데스크톱) → `pmset` 출력에 `InternalBattery` 없음 → `battery: None`, UI 섹션 숨김 → Task 1 테스트
3. 네트워크 첫 호출 (이전 샘플 없음) → 속도 0, 패닉 없음 → Task 1 테스트
4. 메인 창을 닫은 뒤 트레이 "대시보드 열기" → 숨긴 창을 show + focus → Task 2 수동 검증
5. 자동 시작 토글 실패 (권한) → 에러 문자열 반환, UI 는 이전 상태 유지 → Task 3 처리

---

### Task 1: 시스템 상태 모듈

**Files:**
- Create: `src-tauri/src/stats.rs`
- Modify: `src-tauri/src/types.rs`, `src-tauri/src/lib.rs`, `src/lib/types.ts`

**Interfaces:**
- Produces (types.rs):
  ```rust
  pub struct Battery { pub percent: u8, pub state: String /* "charging"|"discharging"|"charged"|"unknown" */, pub remaining_min: Option<u32> }
  pub struct SystemStats { pub disk: DiskUsage, pub mem_total: u64, pub mem_used: u64, pub cpu_load: f32, pub battery: Option<Battery>, pub net_up_bps: u64, pub net_down_bps: u64 }
  ```
- Produces (stats.rs):
  ```rust
  pub fn parse_pmset(output: &str) -> Option<Battery>;   // "51%; discharging; 4:16 remaining" → percent 51, state discharging, remaining 256
  pub struct NetSample { pub rx: u64, pub tx: u64, pub at: Instant }
  pub fn net_rate(prev: Option<&NetSample>, cur: &NetSample) -> (u64 /*up*/, u64 /*down*/);  // prev 없거나 경과 0 이면 (0,0)
  pub struct StatsState { sys: Mutex<sysinfo::System>, nets: Mutex<sysinfo::Networks>, last: Mutex<Option<NetSample>> }
  impl StatsState { pub fn new() -> Self; pub fn collect(&self, home: &Path) -> SystemStats; }
  ```
- TS: `Battery`, `SystemStats` 1:1

- [ ] **Step 1: Write the failing tests (stats.rs)**
```rust
#[test] fn parses_discharging_line() { let b = parse_pmset("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t51%; discharging; 4:16 remaining present: true\n").unwrap(); assert_eq!((b.percent, b.state.as_str(), b.remaining_min), (51, "discharging", Some(256))); }
#[test] fn parses_charging_without_estimate() { let b = parse_pmset(" -InternalBattery-0\t97%; charging; (no estimate) present: true").unwrap(); assert_eq!(b.remaining_min, None); assert_eq!(b.state, "charging"); }
#[test] fn desktop_without_battery_is_none() { assert!(parse_pmset("Now drawing from 'AC Power'\n").is_none()); }
#[test] fn net_rate_without_prev_is_zero() { let s = NetSample { rx: 100, tx: 50, at: Instant::now() }; assert_eq!(net_rate(None, &s), (0, 0)); }
#[test] fn net_rate_uses_delta_over_elapsed() { /* prev rx 0 tx 0 at now-2s, cur rx 2000 tx 1000 → (500, 1000) ±5% */ }
#[test] fn collect_returns_sane_values() { let s = StatsState::new().collect(Path::new("/")); assert!(s.mem_total > 0 && s.mem_used <= s.mem_total); assert!(s.disk.total > 0); }
```
- [ ] **Step 2: Run** `cargo test stats` → FAIL (컴파일)
- [ ] **Step 3: Implement**. `cpu_load` 는 `sys.refresh_cpu_usage()` 후 `global_cpu_usage()`. 배터리는 `Command::new("pmset").args(["-g","batt"])`
- [ ] **Step 4: Run** → PASS
- [ ] **Step 5: Stage**

---

### Task 2: 트레이·팝오버·백그라운드 스캔·자동 시작 (Rust)

**Files:**
- Create: `src-tauri/src/tray.rs`, `src-tauri/icons/tray.png`, `src-tauri/icons/tray@2x.png`
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`

**Interfaces:**
- Produces (commands.rs):
  ```rust
  pub fn scan_core(app: &AppHandle, skip_large: bool) -> ScanResult;   // scan_all 의 본문 추출, 진행 이벤트 emit 포함
  #[tauri::command] pub async fn scan_quick(app, state) -> Result<ScanResult, String>;
  #[tauri::command] pub fn system_stats(state: State<StatsState>) -> SystemStats;
  pub struct TraySummary { pub scanned_at: Option<i64>, pub a_bytes: u64, pub trash_bytes: u64, pub cleanable_bytes: u64 /* a_bytes(휴지통 포함) */, pub permission_denied: u32, pub scanning: bool }
  #[tauri::command] pub fn tray_summary(state) -> TraySummary;
  #[tauri::command] pub fn show_main_window(app) -> Result<(), String>;   // show + unminimize + set_focus, tray 창 hide
  #[tauri::command] pub fn hide_tray_window(app);
  #[tauri::command] pub fn quit_app(app);
  #[tauri::command] pub fn autostart_get(app) -> Result<bool, String>;
  #[tauri::command] pub fn autostart_set(app, enabled: bool) -> Result<(), String>;
  ```
- Produces (tray.rs):
  ```rust
  pub fn setup(app: &AppHandle) -> tauri::Result<()>;   // 아이콘·메뉴·팝오버 창 생성, 이벤트 연결, 백그라운드 타이머 스레드
  pub fn popover_position(icon_x: f64, icon_y: f64, icon_w: f64, icon_h: f64, win_w: f64) -> (f64, f64);  // (icon_x + icon_w/2 - win_w/2, icon_y + icon_h)
  ```
- `AppState` 에 `scanning: AtomicBool` 추가. `scan_core` 진입 시 true, 종료 시 false
- `tauri.conf.json`: `app.windows` 에 `{ "label": "tray", "url": "index.html", "width": 360, "height": 560, "decorations": false, "alwaysOnTop": true, "skipTaskbar": true, "visible": false, "resizable": false, "transparent": false }`
- Cargo: `tauri = { features = ["tray-icon", "image-png"] }`, `tauri-plugin-autostart = "2"`
- capabilities: `core:default`, `core:window:allow-hide`, `core:window:allow-show`, `autostart:default` (JS 호출 없으니 Rust 경유; 최소만)
- 아이콘: 22×22 / 44×44 PNG, 검정+알파 템플릿. Python 표준 라이브러리(zlib)로 생성하는 스크립트 `scripts/make_tray_icon.py` — 빗자루 대신 단순 "휴지통" 픽셀 글리프

- [ ] **Step 1: Write the failing test (tray.rs)**
```rust
#[test] fn popover_centers_under_icon() { assert_eq!(popover_position(1000.0, 0.0, 24.0, 22.0, 360.0), (832.0, 22.0)); }
```
- [ ] **Step 2: Run** → FAIL
- [ ] **Step 3: Implement tray.rs, commands 확장, lib.rs setup 훅 (`.setup(|app| tray::setup(app.handle()))`), 메인 창 CloseRequested → hide, tray 창 Focused(false) → hide**
- [ ] **Step 4: Run** `cargo test && cargo build` → PASS
- [ ] **Step 5: Stage**

---

### Task 3: 트레이 요약 화면 (React)

**Files:**
- Create: `src/components/TrayView.tsx`, `src/lib/recommend.ts`, `src/lib/recommend.test.ts`, `src/styles/tray.css`
- Modify: `src/main.tsx` (창 라벨 분기), `src/lib/api.ts`, `src/lib/types.ts`

**Interfaces:**
- Produces (recommend.ts):
  ```ts
  export interface Recommendation { id: "trash" | "gradeA" | "permission"; title: string; action: string }
  export function recommend(s: { trash_bytes: number; a_bytes: number; permission_denied: number }, threshold = 1 << 30): Recommendation[];
  // trash ≥ threshold → {id:"trash", title:"휴지통이 N GB 쌓였음", action:"휴지통 비우기"}
  // a_bytes - trash_bytes ≥ threshold → {id:"gradeA", title:"정리 가능한 캐시 N GB", action:"지금 정리"}
  // permission_denied > 0 → {id:"permission", title:"권한 없어 못 본 폴더 N 개", action:"권한 설정"}
  export function formatRate(bps: number): string;   // "951 B/s", "1.2 KB/s", "3.4 MB/s"
  ```
- api 추가: `scanQuick, systemStats, traySummary, showMainWindow, hideTrayWindow, quitApp, autostartGet, autostartSet`
- main.tsx: `getCurrentWindow().label === "tray" ? <TrayView/> : <App/>`
- TrayView: 마운트 시 `traySummary` + `systemStats`, 3초마다 `systemStats` 갱신(창 보일 때만: `document.visibilityState`), 요약 없거나 30분 이상 지났으면 `scanQuick`. 섹션: 권장사항 카드(없으면 "정리할 게 없음") / Mac 개요 6칸 / 하단 "최대 N GB 정리 가능" + 대시보드 열기 + 톱니(자동 시작 토글·종료)

- [ ] **Step 1: Write the failing tests (recommend.test.ts)**
```ts
test("trash over 1GB recommends emptying", ...)
test("gradeA excludes trash bytes", ...)   // a 1.5GB, trash 1GB → gradeA 없음(0.5GB)
test("permission denied recommends settings", ...)
test("nothing over threshold gives empty list", ...)
test("formatRate", () => { expect(formatRate(951)).toBe("951 B/s"); expect(formatRate(1229)).toBe("1.2 KB/s"); })
```
- [ ] **Step 2: Run** `npm test -- recommend` → FAIL
- [ ] **Step 3: Implement recommend.ts, api, TrayView, main.tsx 분기, tray.css**
- [ ] **Step 4: Run** `npm test && npm run build` → PASS
- [ ] **Step 5: Stage**

---

### Task 4: 통합 검증

- [ ] `npm run tauri build` → `.app` 실행 → 상단바 아이콘 보임, 클릭 시 팝오버, 우클릭 메뉴, 메인 창 닫아도 아이콘 유지, 대시보드 열기로 복귀 (화면 접근 불가 시 사용자 검증)
- [ ] `docs/USAGE.md` 에 "상단바 요약" 섹션 추가
- [ ] Stage
