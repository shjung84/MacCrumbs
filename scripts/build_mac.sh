#!/bin/bash
# macOS 배포용 빌드. Apple Silicon·Intel 공용(universal) .app 과 dmg 생성
# 서명 우선순위: APPLE_SIGNING_IDENTITY 환경변수 → "CleanMac Local Signing" 인증서(scripts/setup_signing.sh) → ad-hoc
# 실행: bash scripts/build_mac.sh
set -euo pipefail
cd "$(dirname "$0")/.."

LOCAL_ID="CleanMac Local Signing"
if [ -z "${APPLE_SIGNING_IDENTITY:-}" ]; then
  if security find-identity -p codesigning 2>/dev/null | grep -q "$LOCAL_ID"; then
    export APPLE_SIGNING_IDENTITY="$LOCAL_ID"
  else
    export APPLE_SIGNING_IDENTITY="-"
  fi
fi
echo "서명: $APPLE_SIGNING_IDENTITY"

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target list --installed | grep -qx "$t" || rustup target add "$t"
done

npm run tauri build -- --target universal-apple-darwin
echo "결과: src-tauri/target/universal-apple-darwin/release/bundle/"
