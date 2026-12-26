"""Desenha as barras do topo (aseprite_resources/ui/bars), uma por visual, na ordem de themes.tsv.

O símbolo do meio é colocado depois, pelo make_logos.ps1.
"""
import json
import math
import struct
import zlib
from pathlib import Path

MOD = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_scoreboards"
OUT = MOD / "aseprite_resources/ui"
S = 2  # pixels da imagem por pixel da tela
ROW1, HEIGHT = 40, 62  # iguais aos do lib.rs
GAP = 4  # separa as barras, para uma não vazar na outra

lines = (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines()
THEMES = [dict(zip(lines[0].split("\t"), line.split("\t"))) for line in lines[1:]]

# Linha de cima: cores da esquerda para a direita (posição de 0 a 1). Linha de baixo: cor com alfa.
ART = {
    "worlds": ([(0, "0c0d11"), (0.24, "14130f"), (0.5, "2a251d"), (0.76, "14130f"), (1, "0c0d11")], "1b1812e0"),
    "msi": ([(0, "0a0c11"), (0.3, "171a21"), (0.5, "20242d"), (0.7, "171a21"), (1, "0a0c11")], "12151ce0"),
    "lck": ([(0, "4a3fc4"), (0.2, "2c1f7a"), (0.38, "180c40"), (0.62, "1c0c42"), (0.8, "6a2470"), (1, "cf4488")], "180c40e0"),
    "lpl": ([(0, "050608"), (0.5, "14151a"), (1, "050608")], "101115e0"),
    "lec": ([(0, "35b5aa"), (0.2, "1d7f7c"), (0.42, "0c1430"), (0.56, "0c1030"), (0.78, "b0581c"), (1, "f08c34")], "0d1428e0"),
    "lcs": ([(0, "0b2238"), (0.25, "0a0e14"), (0.5, "10131a"), (0.75, "15110c"), (1, "3a2e1e")], "0d1016e0"),
    "lcp": ([(0, "131a24"), (0.25, "28384e"), (0.45, "121419"), (0.55, "141213"), (0.75, "4a2415"), (1, "1c100c")], "15171ce0"),
    "cblol": ([(0, "0b0b0c"), (0.5, "121316"), (1, "0b0b0c")], "101012e0"),
}


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def gradient(stops, t):
    for (p0, c0), (p1, c1) in zip(stops, stops[1:]):
        if t <= p1:
            return mix(rgb(c0), rgb(c1), (t - p0) / (p1 - p0))
    return rgb(stops[-1][1])


def bar(theme):
    name, width = theme["id"], int(theme["width"])
    stops, low = ART[name]
    side = [rgb(theme[k][1:]) for k in ("side_b", "side_r")]
    strip = [(255, 255, 255)] * 2 if name == "lec" else side
    w, h, split = width * S, HEIGHT * S, ROW1 * S
    top = [gradient(stops, x / (w - 1)) for x in range(w)]
    out = []
    for y in range(h):
        row = bytearray()
        for x in range(w):
            edge = min(x, w - 1 - x) / S
            right = x > w / 2
            if y >= split:
                c, a = rgb(low), int(low[6:], 16)
                a = int(a * (1 - 0.35 * (y - split) / (h - split)))
            else:
                c, a = mix(top[x], (0, 0, 0), 0.22 * y / split), 255
                if name == "cblol":  # brilho atrás de cada time
                    d = math.hypot((edge - 95) / 110, (y / S - 46) / 40)
                    c = mix(c, side[right], max(0, 1 - d) * (0.75 if right else 0.35))
                if edge < 5:
                    c = strip[right]
                elif edge < 7:
                    c = mix(c, (0, 0, 0), 0.6)
                elif y < S or y >= split - S:
                    c = mix(c, (255, 255, 255), 0.14)
                if name == "lck" and abs(edge - 262) < 0.6 and 8 * S < y < split - 8 * S:
                    c = mix(c, (255, 255, 255), 0.6)
            row += bytes((*(int(v) for v in c), a))
        out.append(row)
    return out


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


assert set(ART) == {t["id"] for t in THEMES}
sheet_w = max(int(t["width"]) for t in THEMES) * S
step = HEIGHT * S + GAP
sheet_h = step * len(THEMES)
rows, images = [], {}
for i, theme in enumerate(THEMES):
    w = int(theme["width"]) * S
    images[theme["id"]] = {"x": 0, "y": i * step / sheet_h, "w": w / sheet_w, "h": HEIGHT * S / sheet_h}
    rows += [bytes(r) + bytes((sheet_w - w) * 4) for r in bar(theme)] + [bytes(sheet_w * 4)] * GAP
raw = b"".join(b"\0" + r for r in rows)
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", sheet_w, sheet_h, 8, 6, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "bars#sheet.png").write_bytes(png)
(OUT / "bars#data.sprite_sheet").write_text(json.dumps({"images": images}, indent=1))
print(f"{sheet_w}x{sheet_h}, {len(png) // 1024} KB")
