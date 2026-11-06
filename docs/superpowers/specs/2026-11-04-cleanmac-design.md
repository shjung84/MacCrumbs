# CleanMac 설계서

작성: 2026-11-04

## 1. 의도

CleanMyMac 같은 유료 정리 앱 없이 macOS 의 정크(캐시, 로그, 개발 도구 산출물, 휴지통 등)를 한눈에 보고 골라서 지우는 개인용 데스크톱 앱. 사용자가 더블클릭으로 켜고, 카테고리별 용량을 보고, 체크해서 지우고, 확보된 용량을 확인하는 흐름이 전부.

## 2. 목표 / 비목표 / 안티목표

**목표**
- 더블클릭 한 번으로 실행되는 `.app` (서버 수동 실행 없음)
- 카테고리별 삭제 후보와 용량을 대시보드로 표시
- 선택 삭제, 안전등급 A 일괄 삭제
- 정리 전/후 디스크 여유 공간 비교
- 삭제 이력 로그

**비목표 (1차 범위 제외)**
- 멀웨어 검사
- 중복 파일 탐색
- 메뉴바 상주 / 백그라운드 실시간 감시
- 앱 완전 삭제(uninstaller) — 2차 후보
- 코드 서명 / 공증 / 배포

**안티목표 (이러면 실패)**
- 사용자 문서·사진·iCloud·시스템 영역을 건드리는 것
- 스캔만 했는데 뭔가 지워지는 것
- 실행 중인 앱의 캐시를 지워 앱이 깨지는 것

## 3. 기술 결정

| 항목 | 결정 | 비고 |
|---|---|---|
| 프레임워크 | Tauri 2 | 사용자 승인 |
| 프론트 | React 18 + TypeScript + Vite | 사용자 주력 스택 |
| 백엔드 | Rust (Tauri command) | 스캔·삭제 로직 전부 |
| 스타일 | 바닐라 CSS (CSS 변수 기반) — **내 결정** | 의존성 최소화. 라이트/다크 시스템 설정 따름 |
| 상태 관리 | React 내장(useState/useReducer) — **내 결정** | 화면 하나, 외부 라이브러리 불필요 |
| 패키지 매니저 | npm | 기존 환경 |
| Rust 설치 | rustup (공식 설치 스크립트) | Intel brew(/usr/local)는 CLT 문제로 실패 |
| 프로젝트 경로 | `~/Desktop/CleanMac` | |

## 4. 사용 흐름

1. 앱 실행 → 자동으로 전체 스캔 시작 (카테고리별 진행 상태 표시)
2. 대시보드에 카테고리 카드 나열: 이름, 용량, 안전등급, 항목 수
3. 사용자가 카드 체크 → 하단 바에 "선택 N 개 · X GB 정리" 버튼 활성화
4. B 등급 카드는 펼치면 개별 항목 목록 + 개별 체크박스 (기본 전체 선택)
5. C 등급 카드는 펼쳐서 보기만. 각 항목에 "Finder 에서 보기" 버튼
6. "정리" 클릭 → 확인 모달 (삭제 방식 명시: 즉시 삭제 / 휴지통 이동) → 실행
7. 진행률 표시 → 완료 후 전/후 여유 공간, 확보 용량, 스킵/실패 항목 표시
8. "A 등급 전부 정리" 단축 버튼 상단에 상시 노출

## 5. 카테고리

| id | 이름 | 대상 경로 | 등급 | 삭제 방식 |
|---|---|---|---|---|
| `user_cache` | 유저 캐시 | `~/Library/Caches/*` | A | rm |
| `logs` | 로그 | `~/Library/Logs/*`, `~/Library/Containers/*/Data/Library/Logs/*` | A | rm |
| `dev_cache` | 개발 캐시 | npm(`~/.npm/_cacache`), yarn(`~/Library/Caches/Yarn`), pnpm(`~/Library/pnpm/store`), pip(`~/Library/Caches/pip`), Gradle(`~/.gradle/caches`), CocoaPods(`~/Library/Caches/CocoaPods`), Xcode DerivedData(`~/Library/Developer/Xcode/DerivedData`), 시뮬레이터 캐시(`~/Library/Developer/CoreSimulator/Caches`), Homebrew 다운로드 캐시(`~/Library/Caches/Homebrew`) | A | rm |
| `xcode_archives` | Xcode 아카이브 | `~/Library/Developer/Xcode/Archives/*` (날짜 폴더 단위) | B | 휴지통 |
| `trash` | 휴지통 | `~/.Trash/*`, `/Volumes/*/.Trashes/<uid>/*` | A | rm |
| `browser_cache` | 브라우저 캐시 | Chrome/Arc/Edge/Brave: `~/Library/Caches/<bundle>`, `~/Library/Application Support/<app>/Default/Cache`, `.../Code Cache`; Safari: `~/Library/Caches/com.apple.Safari`; Firefox: `~/Library/Caches/Firefox/Profiles/*/cache2` | A | rm |
| `mail_attachments` | 메일 첨부 캐시 | `~/Library/Mail/V*/MailData/Attachments`, `~/Library/Containers/com.apple.mail/Data/Library/Mail Downloads` | B | 휴지통 |
| `ios_backups` | iOS 백업 | `~/Library/Application Support/MobileSync/Backup/*` (백업 단위) | B | 휴지통 |
| `old_downloads` | 오래된 다운로드 | `~/Downloads/*` 최상위 항목 중 90일 초과 (판정 규칙 아래) | B | 휴지통 |
| `app_leftovers` | 앱 잔여물 | `~/Library/Containers/<bundleId>`, `~/Library/Preferences/<bundleId>.plist`, `~/Library/Saved Application State/<bundleId>.savedState` 중 대응 앱이 설치돼 있지 않은 것 (매칭 규칙 아래) | B | 휴지통 |
| `launch_agents` | 깨진 시작 항목 | `~/Library/LaunchAgents/*.plist` 중 `Program`/`ProgramArguments[0]` 경로가 존재하지 않는 것 | B | 휴지통 |
| `large_files` | 대용량 파일 | `~` 하위 1GB 이상 파일 (블랙리스트 경로 제외) | C | 삭제 없음 |

- 등급 A: 재생성 가능. "A 등급 전부 정리" 에 포함. 즉시 `rm`
- 등급 B: 사용자 데이터 가능성 있음. 휴지통 이동 (Finder 의 "되돌리기" 가능)
- 등급 C: 보기 전용. 삭제 버튼 없음

**카테고리 간 경로 겹침 — 내 결정**: 전용 카테고리가 우선. `user_cache` 는 `~/Library/Caches/*` 를 돌 때 다른 카테고리(`dev_cache`, `browser_cache`)가 소유하는 경로를 제외한다. 소유 경로 목록은 각 카테고리 모듈이 `owned_paths()` 로 선언하고, `user_cache` 스캐너가 그 합집합을 제외 목록으로 받음. 같은 경로가 두 카드에 뜨는 일은 구조적으로 없음.

**B 등급 선택 동작 — 내 결정**: B 카드는 펼치면 항목이 **전부 해제** 상태. 카드 체크박스는 "전체 선택/해제" 토글. 카드 체크 한 번으로 전부 선택되는 건 허용하되 기본값은 해제라서, 펼쳐보지 않고 체크하는 건 사용자의 명시적 행동이 됨. A 카드는 항목 개별 선택 없음(카드 단위만).

**앱 잔여물 매칭 규칙 — 내 결정**: 번들 ID 기준만 사용. `Application Support` 는 폴더명이 앱과 1:1 대응이 안 돼 1차 범위에서 **제외**. 설치 앱 수집 범위는 `/Applications/**`, `~/Applications/**`, `/System/Applications/**`, `/System/Library/CoreServices/**` 의 `*.app/Contents/Info.plist` `CFBundleIdentifier` + 각 앱 번들 안의 헬퍼(`Contents/Library/LoginItems/*.app`, `Contents/XPCServices/*.xpc`, `Contents/PlugIns/*.appex`) 번들 ID. `com.apple.*` 는 전부 제외. 수집 결과에 없는 번들 ID 의 `Containers/`, `Preferences/*.plist`, `Saved Application State/` 만 후보. `Group Containers` 제외.

**오래된 다운로드 판정 — 내 결정**: `~/Downloads` 최상위 항목 단위. `fs::metadata` 만 사용 (Spotlight 미사용). 파일: mtime 과 birthtime 둘 다 90일 초과. 폴더: 하위 전체 재귀 max(mtime) 과 폴더 birthtime 둘 다 90일 초과. 하나라도 최근이면 후보 아님. 보수적으로 잡는 대신 B 등급 + 기본 해제라 안전.

**Homebrew — 내 결정**: `brew cleanup` 실행 안 함. `~/Library/Caches/Homebrew` 하위를 `dev_cache` 가 소유해서 `rm`. 설치된 포뮬러 구버전 정리는 범위 밖.

## 6. 안전장치

- **화이트리스트**: 스캔 대상은 5장 표에 적힌 경로 패턴만. 패턴 밖은 코드상 접근 불가 구조 (삭제 함수가 카테고리 id + 스캔 결과에 포함된 경로만 받음. 임의 경로 삭제 커맨드 없음)
- **블랙리스트** (대용량 파일 스캔 시 제외, 다른 카테고리도 경로가 여기 걸리면 스킵): `/System`, `/Library`, `/usr`, `/bin`, `/sbin`, `/private`, `~/Documents`, `~/Desktop`, `~/Pictures`, `~/Movies`, `~/Music`, `~/Library/Mobile Documents`(iCloud), `~/Library/CloudStorage`, `~/Library/Photos`, `~/Library/Keychains`, `~/Library/Application Support/MobileSync`(백업 카테고리 외), `.git` 디렉토리 내부
- **심볼릭 링크** 따라가지 않음 (링크 자체도 삭제 안 함)
- **실행 중 앱 스킵**: 브라우저 캐시, 유저 캐시 하위 번들 폴더는 해당 번들 ID 프로세스가 실행 중이면 스킵하고 결과에 "실행 중이라 건너뜀" 표시. 판별은 `NSRunningApplication` 대신 `ps -axo comm` 과 `.app` 경로 매칭 — **내 결정** (의존성 없이 처리)
- **스캔은 읽기 전용**: 스캔 커맨드는 `fs::metadata`/`read_dir` 만 사용
- **삭제 2단계**: 프론트에서 확인 모달 → 백엔드 삭제 커맨드. 백엔드는 스캔 결과에 없던 경로를 받으면 거부
- **휴지통 이동**: `trash` crate 사용 — **내 결정**. 실패 시 해당 항목 실패로 기록, rm 으로 폴백하지 않음
- **삭제 로그**: `~/Library/Application Support/CleanMac/history/YYYY-MM-DD.jsonl` 에 항목별 `{time, category, path, bytes, method, result}` 기록
- **권한**: Full Disk Access 없으면 접근 실패 경로는 카드에 "권한 필요 N 개" 로 표시. 설정 열기 버튼 → `x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles`

## 7. 백엔드 인터페이스 (Tauri command)

```
scan_all() -> emits event "scan:progress" {category, status: "running"|"done"|"error", bytes, count}
            -> returns ScanResult
scan_category(id) -> CategoryResult
clean(selection: [{category, paths: [String]}]) -> emits "clean:progress" {done, total, bytes_freed}
                                                 -> returns CleanResult {freed_bytes, trashed_bytes, failed: [{path, reason}], skipped: [{path, reason}]}
disk_usage() -> {total, free}
reveal_in_finder(path)
open_history_folder()         # 이력 폴더를 Finder 로 — 내 결정 (앱 내 이력 화면 없음)
open_full_disk_access_settings()
```

```
CategoryResult {
  id, name, grade: "A"|"B"|"C", method: "rm"|"trash"|"none",
  total_bytes, items: [{ path, bytes, modified, note? }],
  permission_denied: number,
  skipped_running: [String]
}
```

- 용량 계산: 디렉토리는 재귀 합산. `du` 호출 대신 Rust 로 walk — **내 결정** (심볼릭 링크 제어, 블랙리스트 적용 일관성)
- 스캔은 카테고리별 병렬 (`tokio` 또는 `std::thread`). 대용량 파일 스캔이 가장 느리므로 마지막 순서, 다른 카드는 먼저 뜸

## 8. 화면 구성

단일 창, 최소 900×640.

- **헤더**: 앱 이름, 디스크 여유 공간 바(전체 대비 사용량), "다시 스캔" 버튼, "A 등급 전부 정리" 버튼
- **카드 그리드**: 카테고리 카드 2~3열. 카드 = 체크박스 + 이름 + 등급 배지 + 용량(큰 글씨) + 항목 수 + 펼치기 토글. 스캔 중엔 스켈레톤/스피너
- **펼친 카드**: 항목 테이블 (경로 끝부분 / 용량 / 수정일 / 체크박스 또는 Finder 버튼). 200 개 초과 시 가상 스크롤 없이 "더 보기" 페이지네이션 — **내 결정**
- **하단 고정 바**: 선택 항목 수, 합계 용량, "정리" 버튼
- **확인 모달**: 카테고리별 삭제 방식(즉시 삭제/휴지통) 명시, 취소/실행
- **결과 뷰**: "즉시 확보" 용량(A, 실제 여유 공간 증가분)과 "휴지통으로 이동" 용량(B) 을 분리 표시. 휴지통 쪽엔 "휴지통 비우기 후 확보됨" 안내. 전/후 여유 공간 비교는 즉시 확보 기준. 실패·스킵 목록 접힘 상태. "이력 폴더 열기" 버튼(Finder)
- 다크/라이트: 시스템 설정 따름. 색은 CSS 변수로만 정의

## 9. 프로젝트 구조

```
CleanMac/
  src/                  React
    App.tsx
    components/         Header, CategoryCard, ItemTable, BottomBar, ConfirmModal, ResultView
    lib/api.ts          invoke 래퍼 + 타입
    lib/format.ts       바이트 포맷 등
    styles/
  src-tauri/
    src/
      main.rs
      commands.rs       Tauri command 진입
      categories/       카테고리별 스캐너 모듈 (mod.rs + 파일 하나씩)
      safety.rs         블랙리스트, 심볼릭 링크 검사, 실행 중 앱 판별
      cleaner.rs        rm / trash / brew cleanup 실행
      history.rs        jsonl 로그
      disk.rs           여유 공간
    Cargo.toml
    tauri.conf.json
  docs/superpowers/specs/
```

## 10. 빌더에게 맡기는 것

- 카드 그리드의 정확한 간격, 폰트 크기, 색 값
- Rust 측 에러 타입 설계, 병렬 처리 방식(tokio vs thread) 선택
- Tauri capability/permission 설정 세부
- 테스트 전략: Rust 스캐너는 임시 디렉토리 픽스처로 단위 테스트, 삭제 함수는 픽스처 경로 밖 거부 테스트 필수. 프론트는 Vitest 로 포맷 유틸·선택 상태 리듀서 테스트

## 11. 제약

- macOS 전용. 다른 OS 빌드 고려 안 함
- 코드 서명 안 함. 첫 실행 시 Gatekeeper 우회는 사용자가 수동
- 외부 네트워크 통신 없음
- 빌드 환경: Rust 툴체인(rustup) + 최신 Command Line Tools 필요. 2026-11-04 기준 이 PC 의 CLT(clang 12)는 macOS 26 미지원 → 업데이트 필요

## 12. 리뷰 반영 (2026-11-04)

빌더 체크에서 나온 8개 질문은 전부 내 결정으로 처리하고 본문에 **내 결정** 으로 표기함: 카테고리 겹침, B 등급 기본 해제, 앱 잔여물 범위 축소, 다운로드 판정 규칙, Xcode Archives → B 분리, brew cleanup 제거, 확보/휴지통 용량 분리, 이력 보기 = Finder.

## 13. 상단바(트레이) 요약 — 2026-11-04 추가

**의도**: 메인 창을 열지 않고도 상단바 아이콘 클릭 한 번으로 "지금 정리할 게 얼마나 있는지" 와 Mac 상태를 보고, 바로 정리로 넘어감.

**구성**
- 상단바 아이콘 (템플릿 이미지, 라이트/다크 자동). 좌클릭 → 팝오버, 우클릭 → 메뉴(대시보드 열기 / 로그인 시 자동 시작 토글 / 종료)
- 팝오버: 테두리 없는 창 `tray` (360×560), 아이콘 바로 아래, 항상 위, 포커스 잃으면 숨김. 같은 React 번들에서 창 라벨로 분기
- 메인 창 닫기 = 숨기기. 앱은 트레이에 상주. Dock 아이콘은 유지 — **내 결정** (Accessory 정책으로 숨기면 메인 창 전환이 어색함)
- 백그라운드 스캔: 앱 시작 직후 1회 + 30분마다, `large_files` 제외(빠른 카테고리만). 결과는 메인 창과 같은 `AppState` 에 저장 — **내 결정**

**팝오버 내용 (위→아래)**
1. 권장사항 카드 (해당될 때만): 휴지통 ≥ 1 GB, A 등급 합계 ≥ 1 GB, 권한 필요 폴더 있음. 각 카드 버튼 → 메인 창 열고 해당 카테고리 선택된 상태로 — **내 결정**: 1차는 "대시보드 열기" 로 통일, 선택 연동은 2차
2. Mac 개요: 디스크(여유/전체 바), 메모리(사용/전체), CPU 부하(%), 배터리(%, 충전 중/남은 시간), 네트워크(↑↓ 바이트/초)
3. 하단: "최대 N GB 정리 가능" (A 등급 합계 + 휴지통) · 대시보드 열기 · 설정(자동 시작 토글, 종료)

**데이터 소스**
- 디스크·메모리·CPU·네트워크: `sysinfo`. 네트워크 속도는 호출 간 델타 / 경과 시간 (상태에 이전 샘플 보관)
- 배터리: `pmset -g batt` 파싱 (`NN%; charging|discharging|charged; H:MM remaining`). 파싱 실패·데스크톱이면 배터리 섹션 숨김
- CPU 온도·연결 기기 배터리: **범위 밖** (M 시리즈에서 신뢰성 없음)

**자동 시작**: `tauri-plugin-autostart` (LaunchAgent). 기본 꺼짐

**인터페이스 추가**
```
system_stats() -> { disk: DiskUsage, mem_total, mem_used, cpu_load: f32, battery: Option<{percent, state, remaining_min}>, net_up_bps, net_down_bps }
tray_summary() -> { last_scan: Option<ScanResult 요약: {scanned_at, a_bytes, trash_bytes, permission_denied}>, scanning: bool }
scan_quick() -> ScanResult   // large_files 제외, 백그라운드 타이머와 공유
show_main_window(), hide_tray_window(), quit_app()
autostart_get() -> bool, autostart_set(enabled: bool)
```

## 14. 상단바 상세 패널 — 2026-11-05 추가

**의도**: 팝오버의 디스크·메모리·배터리·네트워크 타일을 누르면 팝오버 왼쪽에 상세 패널이 펼쳐짐 (CleanMyMac 메뉴 방식). 다시 누르거나 팝오버가 닫히면 접힘.

**창 동작**: 팝오버 창 폭 360 → 800 으로 넓히고 오른쪽 끝은 고정 (왼쪽으로 확장). 선택된 타일은 핑크 테두리.

| 패널 | 내용 | 소스 |
|---|---|---|
| 메모리 | 사용 가능 / 전체, 링(활성화·와이어드·압축됨), 압력 %, 스왑 사용량, 최대 소비 앱 5개 + 종료 | `vm_stat`, `hw.memsize`, `memory_pressure -Q`, `vm.swapusage`, sysinfo 프로세스를 `.app` 단위로 합산 |
| 디스크 | 여유 / 전체, 링(동영상·응용 프로그램·이미지·문서·오디오·기타), SMART 상태(정상/이상), SSD 온도, 휴지통 사용량 | Spotlight(`mdfind -onlyin ~`) + `/Applications` 용량, `diskutil info /`, sysinfo `NAND` 센서, 마지막 스캔의 trash |
| 배터리 | %, 충전 상태, 남은 시간, 충전 사이클 N/설계값, 건강 %(AppleRawMaxCapacity ÷ DesignCapacity), 온도 | `pmset -g batt`, `ioreg -rn AppleSmartBattery` |
| 네트워크 | 다운로드/업로드 누적·실시간 속도, 최근 60 샘플 그래프, Wi-Fi 보안 방식(개방이면 경고), 속도 테스트 | sysinfo Networks, `system_profiler SPAirPortDataType -json`(10초 걸려 60초 캐시), `networkQuality -c` |

- CPU 타일에 온도 추가: sysinfo Components 중 `PMU tdie*` 최댓값 (0~130℃ 범위만). 없으면 숨김
- 앱 종료: 번들 ID 가 있는 앱만, `osascript` 로 정상 종료 요청. 확인 창 거침. CleanMac 자신은 제외 — **내 결정**
- 디스크 분류는 홈 폴더 기준 + 응용 프로그램. 시작 시 백그라운드 계산 후 1시간 캐시. "기타" = 사용량 − 분류 합계 — **내 결정**
- 디스크 건강 %·연결 기기·보안 솔루션·Dropbox 는 범위 밖 (전용 도구나 외부 서비스 필요)
- **원칙 예외**: 속도 테스트는 사용자가 버튼을 누를 때만 macOS 내장 `networkQuality` 로 Apple 서버와 통신함. 그 외 외부 통신 없음 유지

## 15. 영상 편집 캐시 — 2026-11-06 추가

- 카테고리 `media_cache` "영상 편집 캐시", **B 등급(휴지통)** — **내 결정**: 재생성 가능하지만 SmartCrop 결과를 쓰는 프로젝트는 재처리가 오래 걸림
- 대상: `~/Movies/CapCut/User Data/Cache` 직계 하위 폴더. 앱 실행 중(`com.lemon.lvoverseas`)이면 전체 건너뜀
- 블랙리스트에 정확한 경로 예외(allowlist) 추가: 위 Cache 폴더만 허용, `~/Movies` 의 다른 영상·CapCut 프로젝트는 계속 차단
- 발견 경위: 디스크 상세 분석 중 이 Mac 에서 SmartCrop 캐시 194 GB 확인

## 16. 응용 프로그램 삭제 — 2026-11-06 추가

**의도**: 설치된 앱을 크기·마지막 사용일·출처·제작사로 보고, 앱과 관련 파일을 한 번에 휴지통으로 옮김.

- **대상**: `/Applications` 하위 4단계, `~/Applications` 하위 3단계의 `.app` (번들 안으로는 내려가지 않음). CleanMac 자신 제외. `/System/Applications` 는 macOS 보호라 제외
- **수집 항목**: 이름·번들 ID·버전·크기·마지막 사용일(Spotlight `kMDItemLastUsedDate`)·App Store 여부(`Contents/_MASReceipt`)·제작사/팀 ID(`codesign -dv` 의 Developer ID)·서명 상태(서명됨/임시 서명/서명 없음)·관리자 필요 여부(앱 폴더 쓰기 권한)·아이콘(`.icns` → 64px PNG data URL)·실행 중 여부
- 수집은 백그라운드 1회 후 캐시, 다시 스캔 시 갱신. 진행 이벤트 `apps:progress`
- **필터**: 모든 앱 / 사용 안 함(90일 이상 미사용 또는 기록 없음) / 확인 필요(서명 없음·임시 서명) / App Store / 기타 / 제작사별. "불필요한 파일" 은 기존 `app_leftovers` 카테고리로 연결 — **내 결정**
- **관련 파일**: `~/Library` 의 Containers, Group Containers(같은 팀의 다른 앱이 없을 때만), Application Support(번들 ID·앱 이름), Caches, Preferences(`<id>.plist`, `<id>.*.plist`), Saved Application State, HTTPStorages, WebKit, Logs(앱 이름), LaunchAgents(`<id>*`), Application Scripts, Cookies. 시스템 영역(`/Library/LaunchDaemons`, `/Library/LaunchAgents`, `/Library/PrivilegedHelperTools`, `/Library/Application Support/<이름>`) 은 **표시만**, 자동 삭제 안 함
- **삭제**: 마지막 수집 결과에 있는 앱과 그 앱의 관련 파일 목록에 있는 경로만 허용. 실행 중이면 종료 요청 후 최대 5초 대기, 그래도 실행 중이면 건너뜀. 전부 휴지통(NSFileManager). 권한 부족으로 실패한 앱은 "관리자 권한 필요" 로 보고하고, 사용자가 누르면 Finder 를 통해 휴지통으로 옮김(macOS 가 관리자 암호를 물음) — **내 결정**
- 삭제 이력은 기존 jsonl 이력에 category `app_uninstall` 로 기록
