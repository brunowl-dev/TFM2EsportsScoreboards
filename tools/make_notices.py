"""Desenha em pixel art o painel do aviso de Morgard e Serpen de cada placar (aseprite_resources/ui/notices). Cada pixel vale 2 na
tela. O notice.rs corta o painel em tiras, que é como cada liga tem a sua entrada, e pinta a camada `tint` na cor do time.

Imagens, para o lado azul e (com _r) espelhadas para o vermelho:
  <id>_<n>        tira n do painel, já com as cores da liga    <id>_tint_<n>  onde entra a cor do time, em branco
  <id>_line_<n>   só a moldura, em branco: a cor do time entra nela quando o raio passa
  <id>_over       moldura da janela do monstro, por cima dele    <id>_line_over  só o fio dela, em branco
O src/notices.tsv tem o contorno de cada painel, por onde o raio corre. O Worlds não está aqui: usa o aviso original.
O `user` serve aos placares do jogador: `user_<n>` é pintado com a cor do painel dele, e `user_line_<n>` e `user_over`, com a da moldura.
"""
import json
import struct
import zlib
from math import atan2, hypot, sin
from pathlib import Path

MOD = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_scoreboards"
OUT = MOD / "aseprite_resources/ui"
W, H, STRIPS = 325, 49, 25  # 650x98 na tela, a partir de y=40
STEP = W // STRIPS
FACE = 80  # largura da janela do monstro
CORE = ("lck", "cblol")  # simétricos, com a janela no meio
# Os do meio ficam pendurados na linha de baixo da barra, que afina: param onde ela acaba (EDGE) para não sobrar nada dos lados.
EDGE, LOW = 8, 13
MIDDLE = ("lcs", "chwest")
# O da LPL são dois cartões: tiras 0 a 12 e 13 a 24, um em cada ponta da barra.
CARDS = ((0, 167), (170, 324))
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
BLACK, WHITE = (6, 7, 11), (255, 255, 255)

rows = (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines()
THEMES = {t["id"]: t for t in (dict(zip(rows[0].split("\t"), r.split("\t"))) for r in rows[1:])}


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def dither(level, x, y, steps=6):
    """Degradê em degraus, com a transição pontilhada, como o da barra."""
    v = max(0, min(1, level)) * steps
    return min(steps, int(v) + (v % 1 > (BAYER[y % 4][x % 4] + 0.5) / 16)) / steps


# ---- silhueta: quais pixels são do painel
def start(i):
    """Onde começa a janela."""
    return 122 if i in CORE else EDGE if i in MIDDLE else 0


def spikes(x, period, height):
    p = x % period
    return height * (1 - abs(p - period / 2) / (period / 2))


SLANT = 0.45  # a mesma em tudo que é inclinado
SHAPE = {
    "msi": lambda x, y: x < 324 - y * SLANT,
    # Rabo de andorinha nas duas pontas.
    "lck": lambda x, y: abs(x - 162) < 141 + abs(max(y, LOW) - 30) * 0.7,
    # Lanternas, com degraus embaixo.
    "lpl": lambda x, y: any(a + 3 * max(0, (y - 33) // 5) <= x <= b - 3 * max(0, (y - 33) // 5) for a, b in CARDS),
    # Dentes embaixo.
    "lec": lambda x, y: y < 45 + spikes(x + 6, 13, 4) and x < 324 - spikes(y, 12, 7),
    # Continua a inclinação da barra.
    "lcs": lambda x, y: abs(x - 162) < 154 - max(0, y - LOW) * SLANT,
    # Onda.
    "lcp": lambda x, y: y < 47 + 1.6 * sin(x / 7.5) and x < 320 + 4 * sin(y / 4),
    # Labaredas nas duas pontas.
    "cblol": lambda x, y: abs(x - 162) < 154 - spikes(y + 2, 12, 10),
    # Escudo.
    "chwest": lambda x, y: abs(x - 162) < 154 - max(0, y - 38),
    "cheast": lambda x, y: x < 324,
    "scrim": lambda x, y: x < 324 and not (x > 316 and y > 41),
}


# ---- fundo: de 0 (cor do painel) para uma cor da liga
def sun(x, y, cx, cy, n):
    return sin(atan2(y - cy, x - cx) * n) > 0


def body(i, x, y, base, line):
    c = mix(base, BLACK, 0.25 * dither(y / H, x, y))
    if i == "msi":
        c = mix(c, line, 0.9 * dither(((x + y * SLANT) % 114) / 170, x, y))
        if (x + y) % 9 == 0:
            c = mix(c, WHITE, 0.05)
    elif i == "lck":  # chevrons
        x = abs(x - 162)
        p = (x - abs(y - 30)) % 26
        c = mix(c, (120, 84, 214), 0.42 * dither(p / 26, x, y) * (0.35 + 0.65 * x / 162))
    elif i == "lpl":  # treliça
        gx, gy = x % 12, (y + 3) % 12
        if gx in (0, 7) and gy < 8 or gy in (0, 7) and gx < 8:
            c = mix(c, (190, 52, 48), 0.3)
    elif i == "lec":
        c = mix(c, (30, 190, 170), 0.35 * dither((y - 12) / 40, x, y) + (0.12 if (x + 6) % 13 < 2 else 0))
    elif i == "lcs":  # listras em diagonal
        p = x + y * SLANT
        for a, b, k in ((286, 294, (196, 40, 52)), (296, 304, (236, 238, 242)), (306, 314, (44, 104, 196))):
            if a <= p < b:
                return mix(k, BLACK, 0.45)
        c = mix(c, line, 0.45 * dither(x / W, x, y))
    elif i == "lcp":  # escamas de onda
        r = y // 6
        d = hypot((x + (r % 2) * 7) % 14 - 7, y % 6 - 6)
        if 4.6 < d < 5.8 or 2 < d < 2.9:
            c = mix(c, (72, 168, 206), 0.3)
    elif i == "cblol":  # curvas de fogo
        m = abs(x - 162)
        for tall, k in ((25, (150, 74, 26)), (15, (214, 148, 44))):
            if H - y < tall * (0.45 + 0.35 * sin(m / 5.5 + tall) + 0.2 * sin(m / 2.3)):
                c = mix(c, k, 0.42)
    elif i == "chwest":  # chapas de metal com rebites
        c = mix(c, line, 0.3 * dither(1 - abs(y - 26) / 24, x, y))
        if x % 40 in (0, 1):
            c = mix(c, BLACK, 0.5)
        if x % 40 in (4, 5, 36, 37) and y in (17, 18, 42, 43):
            c = mix(line, WHITE, 0.35)
    elif i == "cheast":  # sol nascente na ponta
        c = mix(c, (226, 92, 128), 0.24 * sun(x, y, 300, 52, 14) * dither((x - 90) / 210, x, y))
        if hypot(x - 300, y - 52) < 20:
            c = mix(c, (238, 90, 110), 0.55)
    else:  # grade de monitor
        if x % 10 == 0 or y % 10 == 4:
            c = mix(c, line, 0.22)
        if y % 2:
            c = mix(c, BLACK, 0.18)
    return c


def team(i, x, y):
    """Quanto da cor do time entra em cada pixel: mais do lado dele, com o desenho da liga aparecendo na outra ponta."""
    k = 0.95 - 0.55 * (abs(x - 162) / 162 if i in CORE else 0.3 if i == "lpl" else max(0, x - FACE) / (W - FACE))
    if i == "msi":
        k = 0.95 - 0.5 * ((x + y * SLANT) % 114) / 114
    if i == "lcs" and x + y * SLANT >= 285:
        return 0
    if i == "cheast" and hypot(x - 300, y - 52) < 20:
        return 0
    return round(dither(k, x, y, 8), 2)


# ---- janela do monstro: o que fica descoberto. As bordas dela ficam por cima do sprite
WINDOW = {
    "msi": lambda x, y: 4 < x < 69 - (y - 24) * SLANT and y < 45,
    "lck": lambda x, y: 4 < x < 76 and y < 45 - abs(x - 40) * 0.38,
    "lpl": lambda x, y: hypot((x - 40) / 1.55, y - 23) < 21.5,
    "lec": lambda x, y: 4 < x < 76 and y < 45 - spikes(x + 2, 12, 5),
    "lcs": lambda x, y: abs(x - 40) < 35 - max(0, y - LOW) * SLANT and y < 45,
    "lcp": lambda x, y: 4 < x < 76 and y < 43 + 1.6 * sin(x / 6),
    "cblol": lambda x, y: 4 < x < 76 and y < 45 - spikes(x + 2, 12, 6),
    "chwest": lambda x, y: abs(x - 40) < 35 - max(0, y - 26) ** 1.3 * 0.3 and y < 45,
    "cheast": lambda x, y: hypot(x - 40, (y - 24) * 1.65) < 35,
    "scrim": lambda x, y: 4 < x < 76 and y < 45,
}
FRAME = {"msi": (150, 162, 190), "lck": (132, 112, 232), "lpl": (206, 66, 56), "lec": (46, 208, 188), "lcs": (92, 150, 212),
         "lcp": (232, 128, 62), "cblol": (222, 206, 110), "chwest": (224, 164, 88), "cheast": (229, 138, 168)}


def panel(i, x, y):
    """(cor, quanto da cor do time) de um pixel do painel, ou None fora dele. A borda de cima fica atrás da barra."""
    shape = SHAPE[i]
    inside = lambda a, b: a >= 0 and b < H and (b < 0 or shape(a, b))
    if not inside(x, y):
        return None
    t = THEMES[i]
    frame = FRAME.get(i, rgb(t["line"]))
    near = lambda d: not all(inside(x + a, y + b) for a, b in ((d, 0), (-d, 0), (0, d)))
    if near(1):
        return BLACK, 0
    if near(2):
        return frame, 0
    if i == "msi" and x > FACE + 3:  # as lâminas da ponta, longe dos textos
        edge = min(abs(x + y * SLANT - c) for c in (272, 289, 306))
        if edge < 3:
            return mix(frame, WHITE, 0.4) if edge < 1 else BLACK, 0
    c = body(i, x, y, rgb(t["panel"]), rgb(t["line"]))
    at = x - start(i) + ((y - 24) * SLANT + 5 if i == "msi" else 0)
    at = int(at) if at >= 0 else -9 if i == "msi" else at
    if 0 <= at < FACE:
        return mix(c, BLACK, 0.3), 0.55
    if at in (FACE, FACE + 1) or i in CORE and at in (-1, -2):
        return (frame if at in (FACE, -1) else BLACK), 0
    return c, team(i, x, y)


def outline(i):
    """O contorno, um ponto por pixel, em pixels da tela: desce pelo lado do time, corre embaixo e sobe do outro lado."""
    lines = []
    for a, b in CARDS if i == "lpl" else ((0, W - 1),):
        rows = {y: [x for x in range(a, b + 1) if panel(i, x, y)] for y in range(H)}
        rows = {y: r for y, r in rows.items() if r}
        low = {x: max(y for y, r in rows.items() if x in r) for x in range(a, b + 1) if any(x in r for r in rows.values())}
        first, last = min(low), max(low)
        # A parte de cima do contorno do meio fica atrás da barra.
        top = LOW if i in CORE + MIDDLE else 0
        left = [(rows[y][0], y) for y in rows if top <= y <= low[first]]
        right = [(rows[y][-1] - 1, y) for y in rows if (0 if i == "lpl" else LOW) <= y <= low[last]]
        path = left + [(x, low[x] - 1) for x in range(first, last)] + right[::-1]
        lines.append(" ".join(f"{x * 2},{min(y, H - 2) * 2}" for x, y in path))
    return "\t".join(lines)


def over(i, x, y):
    """Moldura da janela: o que o monstro não pode cobrir."""
    hole = WINDOW[i]
    if hole(x, y) or panel(i, x + start(i), y) is None:
        return None
    frame = FRAME.get(i, rgb(THEMES[i]["line"]))
    if any(0 <= y + b and hole(x + a, y + b) for a, b in ((1, 0), (-1, 0), (0, -1), (0, 1))):
        return frame
    if any(0 <= y + b and hole(x + a, y + b) for a, b in ((2, 0), (-2, 0), (0, -2), (0, 2), (1, 1), (-1, 1), (1, -1), (-1, -1))):
        return mix(frame, BLACK, 0.6)
    c, _ = panel(i, x + start(i), y)
    # Fora do buraco, a chapa: a cor da moldura bem escura, com o desenho da liga.
    return c if c in (BLACK, frame) else mix(mix(c, frame, 0.16), WHITE, 0.03 * ((x + y) % 4 == 0))


def user(x, y):
    """O do SCRIM em branco: (claridade do fundo, força da moldura)."""
    p = panel("scrim", x, y)
    if p is None:
        return None
    line = rgb(THEMES["scrim"]["line"])
    if p[0] == line:
        return 0, 1
    if p[0] == BLACK:
        return 12, 0
    return 255 if y % 2 else 215, 0.2 if x % 10 == 0 or y % 10 == 4 else 0


# ---- folha: uma linha por imagem, o lado azul à esquerda e o vermelho espelhado à direita
def layer(paint):
    return [[paint(x, y) for x in range(W)] for y in range(H)]


layers, overs = {}, {}
for i in SHAPE:
    both = layer(lambda x, y: panel(i, x, y))
    layers[i] = [[p and (*p[0], 255) for p in r] for r in both]
    layers[f"{i}_tint"] = [[p and p[1] and (*WHITE, 255 * p[1]) for p in r] for r in both]
    edge = FRAME.get(i, rgb(THEMES[i]["line"]))
    layers[f"{i}_line"] = [[p and p[0] == edge and p[1] == 0 and (*WHITE, 255) or None for p in r] for r in both]
    overs[f"{i}_line"] = [[over(i, x, y) == edge and (*WHITE, 255) or None for x in range(FACE)] for y in range(H)]
    overs[i] = [[(lambda c: c and (*c, 255))(over(i, x, y)) for x in range(FACE)] for y in range(H)]
white = layer(user)
layers["user"] = [[p and (p[0],) * 3 + (255,) for p in r] for r in white]
layers["user_line"] = [[p and p[1] and (*WHITE, 255 * p[1]) for p in r] for r in white]
line = rgb(THEMES["scrim"]["line"])
overs["user_line"] = overs["scrim_line"]
overs["user"] = [[(lambda c: c and ((*WHITE, 255) if c == line else (70, 70, 70, 255)))(over("scrim", x, y)) for x in range(FACE)] for y in range(H)]

GAP = 1
width, total = 2 * W + GAP, (H + GAP) * (len(layers) + (len(overs) + 3) // 4)
image, tags = [[None] * width for _ in range(total)], {}


def paste(art, left, top):
    for y, r in enumerate(art):
        image[top + y][left:left + len(r)] = r


def tag(name, x, y, w, h):
    tags[name] = {"x": x / width, "y": y / total, "w": w / width, "h": h / total}


y = 0
for name, art in layers.items():
    paste(art, 0, y)
    paste([r[::-1] for r in art], W + GAP, y)
    for n in range(STRIPS):
        tag(f"{name}_{n}", n * STEP, y, STEP, H)
        tag(f"{name}_r_{n}", W + GAP + W - (n + 1) * STEP, y, STEP, H)
    y += H + GAP
for n, (name, art) in enumerate(overs.items()):
    left, top = (n % 4) * 2 * (FACE + GAP), y + n // 4 * (H + GAP)
    paste(art, left, top)
    paste([r[::-1] for r in art], left + FACE + GAP, top)
    tag(f"{name}_over", left, top, FACE, H)
    tag(f"{name}_over_r", left + FACE + GAP, top, FACE, H)


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


raw = b"".join(b"\0" + b"".join(bytes(round(v) for v in c) if c else bytes(4) for c in r) for r in image)
(OUT / "notices#sheet.png").write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, total, 8, 6, 0, 0, 0))
                                        + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
(OUT / "notices#data.sprite_sheet").write_text(json.dumps({"images": tags}, indent=0) + "\n")
(MOD / "src/notices.tsv").write_text("".join(f"{ {'chwest': 'west', 'cheast': 'east'}.get(i, i)}\t{outline(i)}\n" for i in SHAPE), encoding="utf8", newline="\n")
print(f"{width}x{total}, {len(tags)} imagens")
