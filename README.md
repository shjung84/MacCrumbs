# CleanMac

macOS 정크(캐시·로그·개발 산출물·휴지통 등)를 카테고리별로 스캔해 골라 지우는 개인용 Tauri 앱.

## 설치 (일반 사용자)
- **다운로드: [CleanMac_0.3.0_aarch64.dmg](https://github.com/shjung84/CleanMac/releases/download/v0.3.0/CleanMac_0.3.0_aarch64.dmg)** (약 7 MB)
- 전체 릴리즈 목록: https://github.com/shjung84/CleanMac/releases
- **지원**: Apple Silicon(M1 이상) Mac, macOS 11 이상. Intel Mac 은 안 됨
- 비공개 저장소라 링크는 저장소 계정으로 GitHub 에 로그인해야 열림. 번거로우면 dmg 를 AirDrop·USB 로 옮겨도 됨
- dmg 열고 `CleanMac.app` 을 **응용 프로그램** 폴더로 드래그

**처음 실행할 때** (애플 공증을 안 받은 앱이라 경고가 한 번 뜸)
- **macOS 15 이상**: 앱을 한 번 실행해 경고를 띄움 → **시스템 설정 → 개인정보 보호 및 보안** 맨 아래 **그래도 열기** → 암호 입력 → 다시 실행
- **macOS 14 이하**: 앱을 **우클릭 → 열기** → 열기
- 터미널을 쓸 수 있으면 아래 한 줄로 경고 없이 열림
  ```bash
  xattr -dr com.apple.quarantine /Applications/CleanMac.app
  ```

## 실행 (개발)
- 처음 한 번: `bash scripts/setup_signing.sh` (로컬 고정 서명. 빌드해도 전체 디스크 접근 권한 유지)
- 개발: `npm install` 후 `npm run tauri dev` (Rust 툴체인 필요: `curl https://sh.rustup.rs -sSf | sh`)
- 빌드: `npm run tauri build` → `src-tauri/target/release/bundle/macos/CleanMac.app`
- 테스트: `npm test` (프론트), `cd src-tauri && cargo test` (백엔드)

## 권한
- 휴지통·메일·다른 앱 컨테이너는 **전체 디스크 접근 권한**이 있어야 보임. 카드에 "권한 필요 N 개" 가 뜨면 **설정 열기** → CleanMac 추가 → 앱 재시작
- 목록에 CleanMac 이 없으면 **+** 로 `/Applications/CleanMac.app` 을 직접 추가

## 등급
- A: 재생성 가능한 캐시. 즉시 삭제
- B: 사용자 데이터 가능성. 휴지통 이동, 항목 개별 선택
- C: 보기 전용. 현재 해당 카테고리 없음
- 대용량 파일은 B 지만 전체 선택에서 빠짐. 직접 골라야 휴지통 이동

삭제 이력: `~/Library/Application Support/com.jsh.cleanmac/history/YYYY-MM-DD.jsonl`

사용 설명서: `docs/USAGE.md`
설계서: `docs/superpowers/specs/2026-11-04-cleanmac-design.md`
