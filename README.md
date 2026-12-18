# MacCrumbs

macOS 정크(캐시·로그·개발 산출물·휴지통 등)를 카테고리별로 스캔해 골라 지우는 Tauri 앱.

![대시보드](docs/screenshots/dashboard.png)

![카테고리 상세 — 영상 편집 캐시](docs/screenshots/category.png)

## 설치 (일반 사용자)
- **다운로드: [MacCrumbs_0.7.0_universal.dmg](https://github.com/shjung84/MacCrumbs/releases/download/v0.7.0/MacCrumbs_0.7.0_universal.dmg)** (약 10 MB)
- 전체 릴리즈 목록: https://github.com/shjung84/MacCrumbs/releases
- **지원**: macOS 11 이상. Apple Silicon·Intel Mac 모두 됨
- dmg 열고 `MacCrumbs.app` 을 **응용 프로그램** 폴더로 드래그

**처음 실행할 때** (애플 공증을 안 받은 앱이라 경고가 한 번 뜸)
- **macOS 15 이상**: 앱을 한 번 실행해 경고를 띄움 → **시스템 설정 → 개인정보 보호 및 보안** 맨 아래 **그래도 열기** → 암호 입력 → 다시 실행
- **macOS 14 이하**: 앱을 **우클릭 → 열기** → 열기
- 터미널을 쓸 수 있으면 아래 한 줄로 경고 없이 열림
  ```bash
  xattr -dr com.apple.quarantine /Applications/MacCrumbs.app
  ```

## 실행 (개발)
- (선택) 처음 한 번: `bash scripts/setup_signing.sh` (로컬 고정 서명 인증서 생성. 빌드해도 전체 디스크 접근 권한 유지. 없으면 ad-hoc 서명으로 빌드됨)
- 개발: `npm install` 후 `npm run tauri dev` (Rust 툴체인 필요: `curl https://sh.rustup.rs -sSf | sh`)
- 배포용 빌드: `npm run build:mac` → `src-tauri/target/universal-apple-darwin/release/bundle/` (Apple Silicon·Intel 공용 .app, dmg)
  - 서명은 `APPLE_SIGNING_IDENTITY` 환경변수 → 로컬 고정 서명 인증서 → ad-hoc 순서로 고름
- 현재 Mac 전용 빠른 빌드: `npm run tauri build` (서명 없음)
- 테스트: `npm test` (프론트), `cd src-tauri && cargo test` (백엔드)

## 권한
- 휴지통·메일·다른 앱 컨테이너는 **전체 디스크 접근 권한**이 있어야 보임. 카드에 "권한 필요 N 개" 가 뜨면 **설정 열기** → 앱 안 안내 창 순서대로 MacCrumbs 추가 → **MacCrumbs 다시 시작**
- 목록에 MacCrumbs 이 없으면 **+** 로 `/Applications/MacCrumbs.app` 을 직접 추가

## 등급
- A: 재생성 가능한 캐시. 즉시 삭제
- B: 사용자 데이터 가능성. 휴지통 이동, 항목 개별 선택
- C: 보기 전용. 현재 해당 카테고리 없음
- 대용량 파일은 B 지만 전체 선택에서 빠짐. 직접 골라야 휴지통 이동

삭제 이력: `~/Library/Application Support/io.github.shjung84.maccrumbs/history/YYYY-MM-DD.jsonl`

사용 설명서: `docs/USAGE.md`
설계서: `docs/superpowers/specs/2026-11-04-cleanmac-design.md`

라이선스: [MIT](LICENSE)
