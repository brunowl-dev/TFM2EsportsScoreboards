"""Desenha em pixel art o painel do aviso de Morgard e Serpen de cada placar (aseprite_resources/ui/notices). Cada pixel vale 2 na
tela. O notice.rs corta o painel em tiras, que é como cada liga tem a sua entrada, e pinta a camada `tint` na cor do time.

Imagens, para o lado azul e (com _r) espelhadas para o vermelho:
  <id>_<n>        tira n do painel, já com as cores da liga    <id>_tint_<n>  onde entra a cor do time, em branco
  <id>_line_<n>   só a moldura, em branco: a cor do time entra nela quando o raio passa
O src/notices.tsv tem o contorno de cada painel, por onde o raio corre. O Worlds não está aqui: usa o aviso original.
O `user` serve aos placares do jogador: `user_<n>` é pintado com a cor do painel dele, e `user_line_<n>`, com a da moldura.
"""
import json
import struct
import zlib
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
BLACK, WHITE = (6, 7, 11), (255, 255, 255)

rows = (MOD / "src/themes.tsv").read_text(encoding="utf-8").splitlines()
THEMES = {t["id"]: t for t in (dict(zip(rows[0].split("\t"), r.split("\t"))) for r in rows[1:])}


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


# ---- silhueta: quais pixels são do painel
def start(i):
    """Onde começa a janela."""
    return 122 if i in CORE else EDGE if i in MIDDLE else 0


SLANT = 0.45  # a mesma em tudo que é inclinado
# Cortes retos ou curvas simples, sem dentes: o autor quer o aviso limpo como o do Worlds.
SHAPE = {
    "msi": lambda x, y: x < 324 - y * SLANT,
    # Rabo de andorinha nas duas pontas.
    "lck": lambda x, y: abs(x - 162) < 141 + abs(max(y, LOW) - 30) * 0.7,
    # Lanternas, com degraus embaixo.
    "lpl": lambda x, y: any(a + 3 * max(0, (y - 33) // 5) <= x <= b - 3 * max(0, (y - 33) // 5) for a, b in CARDS),
    # O corte do MSI ao contrário.
    "lec": lambda x, y: x < 302 + y * SLANT,
    # Continua a inclinação da barra.
    "lcs": lambda x, y: abs(x - 162) < 154 - max(0, y - LOW) * SLANT,
    # Ponta redonda.
    "lcp": lambda x, y: x < 324 - ((y - 30) / 18) ** 2 * 12,
    # Ponta de flecha dos dois lados.
    "cblol": lambda x, y: abs(x - 162) < 154 - abs(max(y, LOW) - 30) * 0.7,
    # A ponta do losango do símbolo.
    "circuitao": lambda x, y: x < 324 - abs(max(y, 0) - 24) * 0.7,
    # Escudo.
    "chwest": lambda x, y: abs(x - 162) < 154 - max(0, y - 38),
    "cheast": lambda x, y: x < 324,
    "scrim": lambda x, y: x < 324 and not (x > 316 and y > 41),
}


FRAME = {"msi": (150, 162, 190), "lck": (132, 112, 232), "lpl": (206, 66, 56), "lec": (46, 208, 188), "lcs": (92, 150, 212),
         "lcp": (232, 128, 62), "cblol": (222, 206, 110), "circuitao": (255, 103, 19), "chwest": (224, 164, 88), "cheast": (229, 138, 168)}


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
    # Fundo liso: a janela do monstro é só um pouco mais escura, separada por uma divisória fina.
    c, at = rgb(t["panel"]), x - start(i)
    if 0 <= at < FACE:
        return c, 0.75
    if at in (FACE, FACE + 1) or i in CORE and at in (-1, -2):
        return (frame if at in (FACE, -1) else BLACK), 0
    return c, 0.95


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
    return 255, 0


# ---- folha: uma linha por imagem, o lado azul à esquerda e o vermelho espelhado à direita
def layer(paint):
    return [[paint(x, y) for x in range(W)] for y in range(H)]


layers = {}
for i in SHAPE:
    both = layer(lambda x, y: panel(i, x, y))
    layers[i] = [[p and (*p[0], 255) for p in r] for r in both]
    layers[f"{i}_tint"] = [[p and p[1] and (*WHITE, 255 * p[1]) for p in r] for r in both]
    edge = FRAME.get(i, rgb(THEMES[i]["line"]))
    layers[f"{i}_line"] = [[p and p[0] == edge and p[1] == 0 and (*WHITE, 255) or None for p in r] for r in both]
white = layer(user)
layers["user"] = [[p and (p[0],) * 3 + (255,) for p in r] for r in white]
layers["user_line"] = [[p and p[1] and (*WHITE, 255 * p[1]) for p in r] for r in white]
GAP = 1
width, total = 2 * W + GAP, (H + GAP) * len(layers)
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

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


raw = b"".join(b"\0" + b"".join(bytes(round(v) for v in c) if c else bytes(4) for c in r) for r in image)
(OUT / "notices#sheet.png").write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, total, 8, 6, 0, 0, 0))
                                        + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
(OUT / "notices#data.sprite_sheet").write_text(json.dumps({"images": tags}, indent=0) + "\n")
(MOD / "src/notices.tsv").write_text("".join(f"{ {'chwest': 'west', 'cheast': 'east'}.get(i, i)}\t{outline(i)}\n" for i in SHAPE), encoding="utf8", newline="\n")
print(f"{width}x{total}, {len(tags)} imagens")
