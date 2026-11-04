"""상단바 아이콘 생성: 기울어진 빗자루 + 쓸기 궤적. 표준 라이브러리만 사용.
실행: python3 scripts/make_tray_icon.py
"""
import math
import struct
import zlib
from pathlib import Path

SIZE = 22
SS = 8  # 슈퍼샘플링 배율

HANDLE = (154, 154, 158, 255)
BRISTLE_TOP = (59, 130, 246, 255)
BRISTLE_BOTTOM = (250, 204, 21, 255)
BAND = (235, 235, 238, 255)
SWEEP = (154, 154, 158, 255)


def rot(p, deg):
    r = math.radians(deg)
    c, s = math.cos(r), math.sin(r)
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c)


def poly(points, deg, cx, cy, scale):
    return [(cx + x * scale, cy + y * scale) for x, y in (rot(p, deg) for p in points)]


def inside(poly_pts, x, y):
    n = len(poly_pts)
    hit = False
    for i in range(n):
        x1, y1 = poly_pts[i]
        x2, y2 = poly_pts[(i + 1) % n]
        if (y1 > y) != (y2 > y):
            xi = x1 + (y - y1) * (x2 - x1) / (y2 - y1)
            if x < xi:
                hit = not hit
    return hit


def dist_to_segment(p, a, b):
    ax, ay = a
    bx, by = b
    px, py = p
    dx, dy = bx - ax, by - ay
    if dx == 0 and dy == 0:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


# 로컬 좌표: 손잡이가 위(-y), 솔이 아래(+y). 전체를 -38° 돌려 오른쪽 위→왼쪽 아래로 눕힘
ANGLE = -38
CX, CY = 10.2, 10.6
SCALE = 0.98

SHAPES = [
    # (색, 다각형)
    (HANDLE, [(-1.1, -10.5), (1.1, -10.5), (1.1, 0.5), (-1.1, 0.5)]),
    (BAND, [(-3.2, 0.0), (3.2, 0.0), (3.6, 1.8), (-3.6, 1.8)]),
    (BRISTLE_TOP, [(-3.6, 1.8), (3.6, 1.8), (4.3, 4.6), (-4.3, 4.6)]),
    (BRISTLE_BOTTOM, [(-4.3, 4.6), (4.3, 4.6), (5.0, 7.6), (-5.0, 7.6)]),
]

# 쓸기 궤적: 솔 오른쪽에 호 두 개 (로컬 좌표, 폴리라인)
SWEEPS = [
    [(6.2, 3.0), (7.4, 4.8), (7.6, 7.0), (6.8, 8.9)],
    [(8.4, 2.2), (9.9, 4.6), (10.1, 7.4), (9.0, 9.9)],
]
SWEEP_W = 0.9


def render(scale_factor):
    size = SIZE * scale_factor
    world = [(c, poly(p, ANGLE, CX, CY, SCALE)) for c, p in SHAPES]
    sweeps = [poly(p, ANGLE, CX, CY, SCALE) for p in SWEEPS]
    rows = []
    for py in range(size):
        row = []
        for px in range(size):
            acc = [0.0, 0.0, 0.0, 0.0]
            for sy in range(SS):
                for sx in range(SS):
                    x = (px + (sx + 0.5) / SS) / scale_factor
                    y = (py + (sy + 0.5) / SS) / scale_factor
                    color = None
                    for c, pts in world:
                        if inside(pts, x, y):
                            color = c
                    if color is None:
                        for line in sweeps:
                            for i in range(len(line) - 1):
                                if dist_to_segment((x, y), line[i], line[i + 1]) <= SWEEP_W / 2:
                                    color = SWEEP
                                    break
                            if color:
                                break
                    if color:
                        for k in range(4):
                            acc[k] += color[k]
            n = SS * SS
            a = acc[3] / n
            if a > 0:
                row += [int(acc[0] / n * 255 / a), int(acc[1] / n * 255 / a), int(acc[2] / n * 255 / a), int(a)]
            else:
                row += [0, 0, 0, 0]
        rows.append(row)
    return png(size, size, rows)


def png(width, height, rgba_rows):
    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = b"".join(b"\x00" + bytes(row) for row in rgba_rows)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


out = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"
(out / "tray.png").write_bytes(render(1))
(out / "tray@2x.png").write_bytes(render(2))
# 미리보기가 필요하면: (out / "tray-preview.png").write_bytes(render(8))
print("wrote", out / "tray.png", out / "tray@2x.png")
