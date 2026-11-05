"""투명 배경 흰 빗자루로 macOS 템플릿 상태바 아이콘을 생성합니다."""
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parent.parent
source = root / "public" / "art" / "broom-app-icon.png"
out = root / "src-tauri" / "icons"
for size, name in [(22, "tray.png"), (44, "tray@2x.png")]:
    subprocess.run([
        "sips", "-z", str(size), str(size), str(source), "--out", str(out / name)
    ], check=True)
