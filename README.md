# CleanMac

macOS 정크(캐시·로그·개발 산출물·휴지통 등)를 카테고리별로 스캔해 골라 지우는 개인용 Tauri 앱.

## 설치 (일반 사용자)
- **다운로드: [CleanMac_0.2.0_aarch64.dmg](https://github.com/shjung84/CleanMac/releases/download/v0.2.0/CleanMac_0.2.0_aarch64.dmg)** (Apple Silicon 전용, 약 7 MB)
- 전체 릴리즈 목록: https://github.com/shjung84/CleanMac/releases
- dmg 열고 `CleanMac.app` 을 응용 프로그램 폴더로 드래그 → 첫 실행은 우클릭 → 열기

## 실행 (개발)
- 처음 한 번: `bash scripts/setup_signing.sh` (로컬 고정 서명. 빌드해도 전체 디스크 접근 권한 유지)
- 개발: `npm install` 후 `npm run tauri dev` (Rust 툴체인 필요: `curl https://sh.rustup.rs -sSf | sh`)
- 빌드: `npm run tauri build` → `src-tauri/target/release/bundle/macos/CleanMac.app`
- 테스트: `npm test` (프론트), `cd src-tauri && cargo test` (백엔드)

## 처음 실행 시
- 코드 서명 안 됨. 더블클릭 시 "확인되지 않은 개발자" 경고가 뜨면 우클릭 → 열기, 또는 시스템 설정 → 개인정보 보호 및 보안 → "확인 없이 열기"
- 메일·컨테이너 등 일부 폴더는 Full Disk Access 필요. 카드에 "권한 필요 N 개" 가 뜨면 "설정 열기" 로 CleanMac 을 추가

## 등급
- A: 재생성 가능한 캐시. 즉시 삭제
- B: 사용자 데이터 가능성. 휴지통 이동, 항목 개별 선택
- C: 대용량 파일. 보기 전용

삭제 이력: `~/Library/Application Support/com.jsh.cleanmac/history/YYYY-MM-DD.jsonl`

사용 설명서: `docs/USAGE.md`
설계서: `docs/superpowers/specs/2026-11-04-cleanmac-design.md`
