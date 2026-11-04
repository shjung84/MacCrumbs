# CleanMac 사용 설명서 (v0.1.0)

macOS 에 쌓인 캐시·로그·개발 산출물·휴지통 같은 정크를 카테고리별로 보여주고, 고른 것만 지우는 앱.
네트워크 통신 없음. 서버 없음. 더블클릭하면 바로 뜸.

## 1. 설치

1. `src-tauri/target/release/bundle/macos/CleanMac.app` 을 **응용 프로그램** 폴더로 드래그
2. 처음 실행하면 "확인되지 않은 개발자" 경고가 뜸. 코드 서명을 안 했기 때문임
   - 앱을 **우클릭 → 열기**, 또는
   - **시스템 설정 → 개인정보 보호 및 보안** 맨 아래 "CleanMac 은 차단되었습니다" 옆 **확인 없이 열기**
3. 다시 빌드하려면 `npm run tauri build` (Rust 툴체인 필요, 아래 "개발" 참고)

## 2. 화면 구성

```
┌──────────────────────────────────────────────────────────────┐
│ CleanMac   [■■■■■■□□□□ 310 GB 사용 중 / 190 GB 여유]           │
│                              [다시 스캔] [A 등급 전부 선택 (12 GB)] │
├──────────────────────────────────────────────────────────────┤
│ ☐ 유저 캐시  A    ☐ 로그  A        ☐ 개발 캐시  A              │
│   4.2 GB            310 MB           9.1 GB                   │
│   52 개 항목        339 개 항목      5 개 항목                  │
│   권한 필요 4 개 [설정 열기]                                    │
│   실행 중이라 건너뜀 5 개                        [항목 보기]     │
│                                                              │
│ ☐ Xcode 아카이브 B  ☐ 휴지통 A     ☐ 브라우저 캐시 A           │
│ ...                                                          │
├──────────────────────────────────────────────────────────────┤
│ 13.3 GB  7 개 선택                                  [ 정리 ]   │
└──────────────────────────────────────────────────────────────┘
```

- **헤더**: 디스크 사용량 바, 다시 스캔, A 등급 전부 선택
- **카드**: 카테고리 하나. 체크박스 · 이름 · 등급 배지 · 용량 · 항목 수 · 경고 · "항목 보기"
- **하단 바**: 선택한 항목 수와 합계 용량, 정리 버튼

## 3. 등급이 뭔지

| 등급 | 뜻 | 삭제 방식 | 선택 방법 |
|---|---|---|---|
| **A** | 지워도 앱이 다시 만드는 캐시류 | 즉시 삭제 (복구 불가) | 카드 체크박스 한 번 |
| **B** | 사용자 데이터일 수도 있는 것 | **휴지통 이동** (Finder 에서 되돌리기 가능) | 카드 펼쳐서 항목마다 체크. 카드 체크박스는 전체 선택/해제 |
| **C** | 보기 전용 | 삭제 안 함 | 체크박스 없음. 항목마다 "Finder 에서 보기" 만 있음 |

B 등급은 펼쳤을 때 **전부 해제** 상태로 시작함. 보지 않고 지우는 걸 막기 위한 거라, 카드 체크박스로 한 번에 전부 선택하는 건 본인 책임.

## 4. 카테고리별로 뭘 지우는지

| 카테고리 | 등급 | 대상 | 비고 |
|---|---|---|---|
| 유저 캐시 | A | `~/Library/Caches/*` | 개발 캐시·브라우저 캐시가 가져간 폴더는 제외. 실행 중인 앱 폴더는 건너뜀 |
| 로그 | A | `~/Library/Logs`, 각 앱 컨테이너의 Logs | |
| 개발 캐시 | A | npm · yarn · pnpm · pip · Gradle · CocoaPods · Xcode DerivedData · 시뮬레이터 캐시 · Homebrew 다운로드 | 지우면 다음 빌드/설치가 느려지는 것 외엔 영향 없음 |
| Xcode 아카이브 | B | `~/Library/Developer/Xcode/Archives` (날짜 폴더 단위) | 배포 빌드의 dSYM 포함. 복구 불가라 B |
| 휴지통 | A | `~/.Trash`, 외장 디스크의 `.Trashes` | |
| 브라우저 캐시 | A | Chrome · Whale · Arc · Edge · Brave · Safari · Firefox 의 Cache / Code Cache | 쿠키·로그인·북마크는 안 건드림. **브라우저가 켜져 있으면 건너뜀** |
| 메일 첨부 캐시 | B | Mail 앱이 내려받은 첨부 사본 | 원본은 서버/메일함에 있음. Full Disk Access 필요 |
| iOS 백업 | B | `~/Library/Application Support/MobileSync/Backup` (백업 단위) | 항목에 기기 이름 표시 |
| 오래된 다운로드 | B | `~/Downloads` 최상위 항목 중 수정·생성 모두 90일 지난 것 | 폴더는 안에 최근 파일이 하나라도 있으면 제외 |
| 앱 잔여물 | B | 삭제된 앱의 `Containers` · `Preferences` · `Saved Application State` | 설치 앱 번들 ID 와 대조. 같은 회사 앱이 하나라도 남아 있으면 안 잡음 (보수적) |
| 깨진 시작 항목 | B | `~/Library/LaunchAgents` 중 실행 파일이 없어진 plist | 상대경로 명령(`bash -c ...`)은 정상으로 봄 |
| 대용량 파일 | C | 홈 폴더 아래 1 GB 이상 파일 | 문서·사진·iCloud 폴더는 스캔 안 함 |

### 절대 건드리지 않는 곳
`/System` `/Library` `/usr` `/bin` `/sbin` `/private`, `~/Documents` `~/Desktop` `~/Pictures` `~/Movies` `~/Music`, iCloud Drive, 클라우드 스토리지 폴더, 사진 라이브러리, 키체인, `.git` 내부.
심볼릭 링크는 따라가지도, 지우지도 않음.

## 5. 기본 사용 흐름

1. **앱 실행** → 자동으로 전체 스캔 시작. 카드마다 스피너 → 용량으로 바뀜. 대용량 파일 카드가 가장 늦게 끝남 (홈 폴더 전체를 돎)
2. **고르기**
   - 빠르게: 헤더의 **A 등급 전부 선택** → 하단 정리
   - 꼼꼼하게: 카드 **항목 보기** 펼쳐서 확인, B 는 항목마다 체크
3. **정리** 버튼 → 확인 모달에 "즉시 삭제 X GB / 휴지통 이동 Y GB" 표시 → **정리 실행**
4. 진행률이 하단 바에 뜨고, 끝나면 **결과 화면**
   - **즉시 확보**: A 등급으로 실제 늘어난 여유 공간
   - **휴지통으로 이동**: B 등급. **휴지통을 비워야** 실제 공간이 늘어남
   - 실패·건너뜀 목록은 접혀 있음. 펼치면 경로와 이유
   - **이력 폴더 열기**: 뭘 지웠는지 jsonl 로그를 Finder 에서 봄
5. **대시보드로** 돌아오면 자동 재스캔

## 6. 카드에 뜨는 경고

| 문구 | 뜻 | 할 일 |
|---|---|---|
| **권한 필요 N 개** | Full Disk Access 가 없어서 못 읽은 폴더가 N 개 | **설정 열기** → 개인정보 보호 및 보안 → 전체 디스크 접근 권한에 CleanMac 추가 → 앱 재시작. 메일·휴지통·Safari 캐시가 보통 여기 걸림 |
| **실행 중이라 건너뜀 N 개** | 그 앱이 켜져 있어서 캐시를 지우면 깨질 수 있음 | 앱 끄고 **다시 스캔**. 정리 버튼 누르는 시점에도 한 번 더 확인해서, 스캔 후 켠 앱도 건너뜀 |
| **스캔 실패** | 그 카테고리 스캔 중 오류 | 다시 스캔. 반복되면 이슈 |

## 7. 안전장치 (알고 쓰면 좋은 것)

- **스캔은 읽기만** 함. 스캔 중엔 아무것도 안 지워짐
- **삭제는 마지막 스캔 결과에 있던 경로만** 가능. 목록에 없던 경로가 섞이면 요청 전체를 거부함
- B 등급은 `rm` 이 아니라 macOS 휴지통 API 로 이동. 실패해도 강제 삭제로 바꾸지 않음
- 모든 삭제가 `~/Library/Application Support/com.jsh.cleanmac/history/YYYY-MM-DD.jsonl` 에 한 줄씩 남음

  ```json
  {"time":1762243200,"category":"user_cache","path":"/Users/JSH/Library/Caches/Foo","bytes":1048576,"method":"rm","result":"ok"}
  ```

## 8. 자주 묻는 것

**정리했는데 여유 공간이 안 늘어남**
B 등급은 휴지통에 들어가 있음. 휴지통 카드(A) 를 체크해서 정리하거나 Finder 에서 휴지통 비우기.

**유저 캐시 안에 `com.apple.*` 폴더도 지워지는데 괜찮음?**
괜찮음. 캐시는 정의상 재생성됨. 다만 Spotlight·사진 썸네일 등은 다시 만들어지는 동안 느릴 수 있음.

**앱 잔여물에 쓰는 앱이 떴음**
App Store 의 iOS 앱, Homebrew cask, `~/Applications` 밖 경로에 설치한 앱은 못 찾을 수 있음. B 등급이고 휴지통으로 가니까 체크 안 하면 됨. 반복되면 설치 경로 알려주면 예외 처리 가능.

**Xcode 켜 놓고 개발 캐시 지워도 됨?**
빌드 중이면 깨질 수 있음. Xcode 끄고 하는 게 안전함. (현재 Xcode 실행 여부는 자동 감지 안 함)

**스캔이 오래 걸림**
대용량 파일 카테고리가 홈 전체를 돎. 다른 카드는 1~2초면 끝나니 먼저 정리하고 있어도 됨.

## 9. 재부팅 후 · 다른 Mac 에서

**재부팅 후**
`/Applications` 에 넣어뒀으면 Spotlight(⌘+Space → "CleanMac")·Launchpad·Dock 에서 켬. 권한 설정도 유지됨.
안 넣었으면 `src-tauri/target/release/bundle/macos/CleanMac.app` 을 다시 찾아 더블클릭해야 함.

```bash
cp -R src-tauri/target/release/bundle/macos/CleanMac.app /Applications/
```

**다른 Mac 에서**
dmg 하나만 옮기면 됨. Rust·Node·소스 필요 없음.
1. `src-tauri/target/release/bundle/dmg/CleanMac_<버전>_aarch64.dmg` 를 옮김 (약 2 MB)
2. dmg 열고 `CleanMac.app` 을 응용 프로그램 폴더로 드래그
3. 첫 실행은 우클릭 → 열기
4. "권한 필요" 뜨면 설정 열기 → 전체 디스크 접근 권한 추가

**제약**
- 기본 빌드는 Apple Silicon 전용 (`aarch64`). Intel 도 되는 유니버설 빌드는
  `rustup target add x86_64-apple-darwin` 후 `npm run tauri build -- --target universal-apple-darwin`
- 코드 서명·공증 없음. 본인 Mac 들 사이에서 쓰는 용도
- macOS 10.15 이상
- 이력 로그는 Mac 마다 따로 쌓이고 동기화되지 않음

## 10. 개발

```
npm install                     # 프론트 의존성
npm run tauri dev               # 개발 모드 (핫리로드)
npm run tauri build             # .app + .dmg 빌드
npm test                        # 프론트 테스트 (vitest)
cd src-tauri && cargo test      # 백엔드 테스트
cd src-tauri && cargo run --example scan   # 읽기 전용 실기기 스캔 점검
```

- Rust 는 rustup 으로 설치: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`. 설치 후 `~/.cargo/bin` 이 PATH 에 있어야 함
- 설계서 `docs/superpowers/specs/2026-11-04-cleanmac-design.md`, 구현 계획 `docs/superpowers/plans/2026-11-04-cleanmac.md`
- 카테고리 추가: `src-tauri/src/categories/` 에 파일 하나 만들고 `Category` 트레이트 구현 → `mod.rs` 의 `all_categories()` 에 등록. 프론트는 수정 없음
