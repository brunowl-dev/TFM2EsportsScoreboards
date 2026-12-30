"""Desenha em pixel art as barras do topo (aseprite_resources/ui/bars), na ordem de themes.tsv, os ícones
(ui/icons) e os logos dos visuais sem liga de verdade (tools/art), a partir do pixel_art.py.

Cada pixel da imagem vale 2 na tela, como os sprites do jogo. O símbolo do meio é colocado depois,
pelo make_logos.ps1.
"""
import json
import struct
import zlib
from pathlib import Path

import pixel_art

MOD = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_scoreboards"
OUT = MOD / "aseprite_resources/ui"
ROW1, H, STEP = 20, 33, 36  # linha de cima, altura e distância entre as barras
PLATE = 44  # metade da largura da placa do meio
LOW = 92  # onde começa a linha de baixo na barra de 900 px; nas maiores, acompanha os números do theme.rs
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
# Força da cor de cada time no fundo da barra.
GLOW = {"worlds": 0.22, "msi": 0.22, "lck": 0.5, "lpl": 0.16, "lec": 0.62, "lcs": 0.26, "lcp": 0.36, "cblol": 0.4, "circuitao": 0.34, "scrim": 0.3,
        "chwest": 0.3, "cheast": 0.3}
GLOW_W = 170  # até onde ela chega

lines = (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines()
THEMES = [dict(zip(lines[0].split("\t"), line.split("\t"))) for line in lines[1:]]
BLACK, WHITE = (6, 7, 11), (255, 255, 255)


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def glow(t, edge, x, y):
    """Força da cor do time: some em 6 degraus, com a transição pontilhada."""
    level = max(0, 1 - edge / GLOW_W) * 6
    step = int(level) + (level % 1 > (BAYER[y % 4][x % 4] + 0.5) / 16)
    return GLOW[t["id"]] * step / 6


def pixel(t, x, y, w):
    """Cor de um pixel, ou None se for transparente."""
    edge, mid = min(x, w - 1 - x), abs(x - (w - 1) / 2)
    side = rgb(t["side_r"] if x > w / 2 else t["side_b"])
    base, frame = rgb(t["panel"]), rgb(t["line"])
    if y >= ROW1:  # linha de baixo: mais curta, com a ponta em degraus
        low = LOW + (w - 450) * 3 // 8
        d = edge - low - (y - ROW1) // 2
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
    c = mix(base, side, glow(t, edge, x, y))
    return mix(c, WHITE, 0.05) if y < 6 else mix(c, BLACK, 0.12) if y > 13 else c


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def write_png(path, w, h, color_at):
    """color_at(x, y) devolve (r, g, b), (r, g, b, a) ou None para transparente."""
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        for x in range(w):
            c = color_at(x, y)
            raw += bytes((*(round(v) for v in c), 255)[:4]) if c else bytes(4)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b""))


def write_sheet(name, w, h, color_at, rects):
    """Imagem mais o índice que o jogo lê, com as posições de 0 a 1."""
    write_png(OUT / f"{name}#sheet.png", w, h, color_at)
    images = {k: {"x": x / w, "y": y / h, "w": rw / w, "h": rh / h} for k, (x, y, rw, rh) in rects.items()}
    lines = ",\n".join(f"{json.dumps(k)}: {json.dumps(v)}" for k, v in images.items())
    (OUT / f"{name}#data.sprite_sheet").write_text('{"images": {\n' + lines + "\n}}\n")


def bar_pixel(x, y, plain=False):
    t = THEMES[y // STEP]
    if plain:
        t = t | {"side_b": t["panel"], "side_r": t["panel"]}
    w = int(t["width"]) // 2
    return pixel(t, x, y % STEP, w) if x < w and y % STEP < H else None


widths = [int(t["width"]) // 2 for t in THEMES]
bars = ({t["id"]: (0, i * STEP, w, H) for i, (t, w) in enumerate(zip(THEMES, widths))}
            # A linha de cima do meio para fora, 5 pixels por passo, e a de baixo: a barra se formando (opening.rs).
            | {f'{t["id"]}_{n}': (w // 2 - 5 * n, i * STEP, 10 * n, ROW1)
               for i, (t, w) in enumerate(zip(THEMES, widths)) for n in range(1, w // 10 + 1)}
            | {f'{t["id"]}_low': (0, i * STEP + ROW1, w, H - ROW1) for i, (t, w) in enumerate(zip(THEMES, widths))})
write_sheet("bars", max(widths), STEP * len(THEMES), bar_pixel, bars)
# Para as cores dos times: a barra sem lados e, por cima, o degradê branco que o mod pinta (as posições estão no
# apply_header do theme.rs). O do lado vermelho é o espelho.
write_sheet("bars_plain", max(widths), STEP * len(THEMES), lambda x, y: bar_pixel(x, y, True), bars)
SHINE = (GLOW_W - 4, ROW1 - 4)


def glow_pixel(x, y):
    t, (w, h) = THEMES[y // (h_row := SHINE[1] + 1)], SHINE
    y %= h_row
    if y == h or x == w:
        return None
    edge = 4 + (x if x < w else 2 * w - x)
    return (*WHITE, 255 * glow(t, edge, edge, y + 2))


write_sheet("glow", 2 * SHINE[0] + 1, (SHINE[1] + 1) * len(THEMES), glow_pixel,
            {t["id"] + end: (x, i * (SHINE[1] + 1), *SHINE) for i, t in enumerate(THEMES) for end, x in (("", 0), ("_r", SHINE[0] + 1))})

icons = {k: (art.split(), pixel_art.MONO_COLORS) for k, art in pixel_art.MONO.items()}
icons |= {k: (art.split(), dict(zip("Lmd", map(rgb, colors)))) for k, (art, *colors) in pixel_art.STATS.items()}
dots, rects, top = {}, {}, 0
for name, (rows, colors) in icons.items():
    assert len({len(r) for r in rows}) == 1, f"linhas de tamanhos diferentes: {name}"
    rects[name] = (0, top, len(rows[0]), len(rows))
    dots |= {(x, top + y): colors[c] for y, row in enumerate(rows) for x, c in enumerate(row) if c != "."}
    top += len(rows) + 1
write_sheet("icons", 12, top, lambda x, y: dots.get((x, y)), rects)

# Ampliados, porque o make_logos.ps1 reduz os símbolos de todas as ligas do mesmo jeito.
own = [(n + end, art, k) for n, arts in pixel_art.OWN.items() for end, art, k in zip(("", "_logo"), arts, (8, 4))]
for name, art, k in own:
    w, h = (max(p[i] for p in art) + 1 for i in (0, 1))
    write_png(MOD.parent.parent / f"tools/art/{name}.png", w * k, h * k, lambda x, y: WHITE if (x // k, y // k) in art else None)
print(f"{len(THEMES)} barras, {len(icons)} icones")
