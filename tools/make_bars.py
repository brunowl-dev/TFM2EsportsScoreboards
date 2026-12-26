"""Desenha as barras do topo (aseprite_resources/ui/bars) em pixel art, na ordem de themes.tsv.

Cada pixel da imagem vale 2 na tela, como os sprites do jogo. O símbolo do meio é colocado depois,
pelo make_logos.ps1.
"""
import json
import struct
import zlib
from pathlib import Path

MOD = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_scoreboards"
OUT = MOD / "aseprite_resources/ui"
ROW1, H, STEP = 20, 31, 32  # linha de cima, altura e distância entre as barras
PLATE = 44  # metade da largura da placa do meio
LOW = 92  # onde começa a linha de baixo, a partir da ponta
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
# Força da cor de cada time no fundo da barra.
GLOW = {"worlds": 0.22, "msi": 0.22, "lck": 0.5, "lpl": 0.16, "lec": 0.62, "lcs": 0.26, "lcp": 0.36, "cblol": 0.4}
GLOW_W = 110  # até onde ela chega

lines = (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines()
THEMES = [dict(zip(lines[0].split("\t"), line.split("\t"))) for line in lines[1:]]
BLACK, WHITE = (6, 7, 11), (255, 255, 255)


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def pixel(t, x, y, w):
    """Cor de um pixel, ou None se for transparente."""
    edge, mid = min(x, w - 1 - x), abs(x - (w - 1) / 2)
    side = rgb(t["side_r"] if x > w / 2 else t["side_b"])
    base, frame = rgb(t["panel"]), rgb(t["line"])
    if y >= ROW1:  # linha de baixo: mais curta, com a ponta em degraus
        d = edge - LOW - (y - ROW1) // 2
        if d < 0:
            return None
        if d == 0 or y == H - 1:
            return BLACK
        if d == 1 or y == H - 2:
            return mix(BLACK, frame, 0.7)
        return mix(base, BLACK, 0.35 if y > ROW1 + 1 else 0.6)
    if edge + min(y, ROW1 - 1 - y) < 1:  # canto recortado
        return None
    if y in (0, ROW1 - 1) or edge == 0:
        return BLACK
    if edge <= 2:  # faixa do time, com luz em cima e sombra embaixo
        return mix(side, WHITE, 0.35) if y == 1 else mix(side, BLACK, 0.35) if y == ROW1 - 2 else side
    if edge == 3:
        return BLACK
    slope = PLATE - min(y, ROW1 - 1 - y) // 3
    if mid < slope:  # placa do meio
        if mid > slope - 1.5 or y in (1, ROW1 - 2):
            return frame
        return mix(base, BLACK, 0.45)
    if mid < slope + 1:
        return BLACK
    if y == 1:
        return mix(frame, WHITE, 0.12)
    if y == ROW1 - 2:
        return mix(frame, BLACK, 0.35)
    # Cor do time sumindo em 6 degraus, com a transição pontilhada.
    level = max(0, 1 - edge / GLOW_W) * 6
    step = int(level) + (level % 1 > (BAYER[y % 4][x % 4] + 0.5) / 16)
    c = mix(base, side, GLOW[t["id"]] * step / 6)
    return mix(c, WHITE, 0.05) if y < 6 else mix(c, BLACK, 0.12) if y > 13 else c


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


sheet_w, sheet_h = max(int(t["width"]) for t in THEMES) // 2, STEP * len(THEMES)
raw, images = bytearray(), {}
for i, t in enumerate(THEMES):
    w = int(t["width"]) // 2
    images[t["id"]] = {"x": 0, "y": i * STEP / sheet_h, "w": w / sheet_w, "h": H / sheet_h}
    for y in range(STEP):
        raw.append(0)
        for x in range(sheet_w):
            c = pixel(t, x, y, w) if x < w and y < H else None
            raw += bytes((*(round(v) for v in c), 255)) if c else bytes(4)
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", sheet_w, sheet_h, 8, 6, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "bars#sheet.png").write_bytes(png)
(OUT / "bars#data.sprite_sheet").write_text(json.dumps({"images": images}, indent=1))
print(f"{sheet_w}x{sheet_h}, {len(png) // 1024} KB")
