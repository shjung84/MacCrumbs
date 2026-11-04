"""핑크색 앱 로고로 macOS 컬러 상태바 아이콘을 생성합니다."""
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parent.parent
source = root / "public" / "art" / "cleanmac-pink-icon.png"
out = root / "src-tauri" / "icons"
for size, name in [(22, "tray.png"), (44, "tray@2x.png")]:
    subprocess.run([
        "sips", "-z", str(size), str(size), str(source), "--out", str(out / name)
    ], check=True)
