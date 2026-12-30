"""Prévias dos placares para divulgar o mod: previews/workshop/, montadas com as imagens, fontes, cores e medidas do mod.
Uma por placar, mais a dos avisos de todos e a capa quadrada. São montagens, e não prints do jogo. Os logos dos times vêm do save (%APPDATA%/TFM2EsportsScoreboards/teams), e os ícones de
habilidade, do bundle do jogo.

Uso: python tools/make_previews.py   (depois de abrir um save com o mod, que grava os logos)
"""
import base64
import csv
import json
import mmap
import os
import re
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from make_notice_preview import dump

ROOT = Path(__file__).resolve().parent.parent
MOD = ROOT / "mod/tfm2_esports_scoreboards"
UI = MOD / "aseprite_resources/ui"
DATA = Path(os.environ["APPDATA"]) / "TFM2EsportsScoreboards"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
W, H = 1600, 900
# Placar, times (nome, sigla), quem matou, monstro, jogador e campeão com as três habilidades, fonte 8-bit.
SCENES = [
    ("worlds", ("T1", "T1"), ("Bilibili Gaming", "BLG"), 0, "morgard", "Gunner", False),
    ("msi", ("Gen.G", "GEN"), ("G2 Esports", "G2"), 0, "morgard", "Gunner", False),
    ("lck", ("Gen.G", "GEN"), ("Hanwha Life Esports", "HLE"), 1, "morgard", "Gunner", False),
    ("lpl", ("Bilibili Gaming", "BLG"), ("Top Esports", "TES"), 0, "serpen", "Gunner", False),
    ("cblol", ("paiN Gaming", "PNG"), ("LOUD", "LOUD"), 1, "serpen", "Gunner", False),
    ("circuitao", ("KaBuM! IDL", "KBM"), ("Vivo Keyd Stars", "VKS"), 0, "morgard", "Gunner", False),
    ("lec", ("G2 Esports", "G2"), ("Fnatic", "FNC"), 1, "morgard", "Gunner", False),
    ("lcs", ("Cloud9", "C9"), ("FlyQuest", "FLY"), 0, "morgard", "Gunner", False),
    ("lcp", ("CTBC Flying Oyster", "CFO"), ("GAM Esports", "GAM"), 1, "serpen", "Gunner", False),
    ("chwest", ("Karmine Corp", "KC"), ("RED Canids", "RED"), 1, "morgard", "Gunner", False),
    ("cheast", ("KT Rolster", "KT"), ("Weibo Gaming", "WBG"), 0, "serpen", "Gunner", False),
    ("scrim", ("FURIA", "FUR"), ("Cloud9", "C9"), 0, "serpen", "Gunner", True),
]
SCALE = {"barlow": .92, "barlow_condensed": 1.05, "bebas_neue": 1.1, "encode_expanded": .7}
COLUMN = {"lck": 1, "lpl": 2, "cblol": 3, "circuitao": 3}

themes = {t["id"]: t for t in csv.DictReader(open(MOD / "src/themes.tsv", encoding="utf8"), delimiter="\t")}
sponsors = dict(l.split("\t") for l in (MOD / "src/sponsors.tsv").read_text(encoding="utf8").split("\n") if l.strip())
words = {w[0]: w for w in (re.findall(r'"([^"]*)"', l) for l in (MOD / "src/lang.rs").read_text(encoding="utf8").splitlines() if l.startswith('    ["'))}
teams = {l[0]: l[1:] for l in (r.split("\t") for r in (DATA / "teams.tsv").read_text(encoding="utf-8-sig").splitlines()) if len(l) == 3}


def uri(data, kind="image/png"):
    return f"data:{kind};base64,{base64.b64encode(data).decode()}"


def load(data, index):
    return uri(data), struct.unpack(">II", data[16:24]), {k: (v["x"], v["y"], v["w"], v["h"]) for k, v in index["images"].items()}


def sheet(name):
    return load((UI / f"{name}#sheet.png").read_bytes(), json.loads((UI / f"{name}#data.sprite_sheet").read_text(encoding="utf-8-sig")))


def skills():
    source = (ROOT / "tools/make_monsters.py").read_text(encoding="utf8").split("def read_png")[0]
    space = {"__file__": str(ROOT / "tools/make_monsters.py")}
    exec(source, space)
    path = b"asset/base/aseprite_resources/UI_aseprite/skill_icon"
    with open(space["BUNDLE"], "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
        return load(space["entry"](m, path + b"#sheet", b"\x89PNG"), json.loads(space["entry"](m, path + b"#data", b"{")))


sheets = {n: sheet(n) for n in ("bars_plain", "glow", "icons", "logos", "logos_hd", "symbols_hd", "monsters", "notices", "brands", "sponsors", "sponsors_hd")}
sheets["skills"] = skills()


def box(x, y, w, h, style="", inner=""):
    return f'<div style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;{style}">{inner}</div>'


def sprite(name, tag, x, y, w, h, tint=None, smooth=False):
    """Um pedaço da folha, esticado no retângulo. `tint` pinta as imagens brancas."""
    data, _, tags = sheets[name]
    sx, sy, sw, sh = tags[tag]
    bw, bh = w / sw, h / sh
    where = f"{-sx * bw}px {-sy * bh}px / {bw}px {bh}px"
    render = "" if smooth else "image-rendering:pixelated;"
    if tint:
        return box(x, y, w, h, f"{render}background:{tint};-webkit-mask:url({data}) {where} no-repeat;")
    return box(x, y, w, h, f"{render}background:url({data}) {where} no-repeat;")


def rgb(c):
    return [int(c[i:i + 2], 16) for i in (1, 3, 5)]


def mix(a, b, k):
    return "#" + "".join(f"{round(x + (y - x) * k):02x}" for x, y in zip(rgb(a), rgb(b)))


def scene(theme, blue, red, winner, monster, player, pixel, only=""):
    """A página de um placar; com `only`, só a barra ("bar") ou a barra com o aviso ("notice")."""
    t, col, sides = themes[theme], COLUMN.get(theme, 0), [blue, red]
    say = lambda w: words[w][col] if w in words else w
    color = [teams[s[0]][0] for s in sides]
    tone = lambda c: min(1, 125 / max(1, sum(k * v for k, v in zip((.299, .587, .114), rgb(c)))))
    panel, line = t["panel"][:7], t["line"][:7]
    hd = "" if pixel else "_hd"

    def text(s, x, y, w, h, size, align="center", c="#f4f4f4", title=False):
        name = ("pixel10" if size % 10 == 0 else "pixel12") if pixel else t["title" if title else "font"]
        px = size if pixel else max(10, round(size * SCALE[name]))
        return box(x, y, w, h, f"font:{px}px/{h}px {name},sc,kr;text-align:{align};color:{c};white-space:nowrap;", s)

    def logo(s, x, y, size):
        img = uri((DATA / "teams" / f"{teams[sides[s][0]][1]}.png").read_bytes())
        return box(x, y, size, size, f"background:url({img}) center/contain no-repeat;")

    # ---- topo, nas medidas do theme.rs
    e = 200
    bar = sprite("bars_plain", theme, 0, 0, 1300, 66)
    for s in (0, 1):
        at = lambda x, w: x if s == 0 else 1300 - x - w
        near = ("left", "right")[s]
        far = ("right", "left")[s]
        glow = sprite("glow", theme + ("_r" if s else ""), at(8, 332), 4, 332, 32, color[s])
        bar += f'<div style="opacity:{tone(color[s])}">{glow}</div>' + box(at(2, 4), 2, 4, 36, f"background:{color[s]};")
        tint = lambda own: mix(color[s], "#ffffff", .45) if t[own + "_b"] != t[own + "_r"] else t[own + "_b"][:7]
        bar += logo(s, at(26, 32), 4, 32) + text(sides[s][1], at(64, 278), 4, 278, 32, 24, near, tint("tag"), True)
        tower, gold = 204 + e * .75, 266 + e * .8
        for icon, x, y, w, value, size in (("tower", tower, 4, 16, "31"[s], 24), ("gold", gold - 14, 4, 18, ("38.0K", "35.2K")[s], 24),
                                           ("serpen", tower, 40, 22, "12"[s], 20), ("morgard", gold, 40, 22, "10"[s], 20)):
            bar += sprite("icons", icon, at(x, w), y + 2, w, 18, tint("icon")) + text(value, at(x + 28, 62), y, 62, 25, size, near, tint("num"), True)
        bar += text(("12", "9")[s], at(650 - 76 - 20, 50), 3, 50, 35, 36, far, title=True)
        for i in range(3):
            won = i < 2 - s
            bar += box(at(9, 8), 3 + i * 12, 6, 8, f"border:1px solid {mix(color[s], '#ffffff', .4) if won else '#ffffff4a'};background:{color[s] if won else 'none'};")
    if not pixel:
        bar += box(610, 2, 80, 36, f"background:{line};") + box(610, 4, 80, 32, f"background:{mix(panel, '#06070b', .45)};") + sprite("symbols_hd", theme, 610, 2, 80, 34, smooth=True)
    bar += box(266 + e * .8 - 14 + 92, 6, 56, 22, f"background:{mix(color[0], '#06070b', 1 - .7 * tone(color[0]))};") + text("+2.8K", 266 + e * .8 + 78, 6, 56, 22, 20, title=True)
    bar += text("24:18", 605, 40, 90, 25, 20, title=True)

    # ---- bloco do jogador em foco (focus.rs)
    f = box(0, 28, 350, 256, f"background:{panel};") + box(0, 0, 350, 28, f"background:{panel};border-top:2px solid {line};box-sizing:border-box;")
    f += text(say("PATCH") + " 26.24", 0, 2, 350, 27, 20, title=True)
    inner = box(0, 0, 350, 2, f"background:{line};") + box(0, 126, 350, 2, f"background:{line};") + box(0, 2, 4, 124, f"background:{color[0]};")
    inner += box(10, 10, 60, 60, f"background:{color[0]};") + box(12, 12, 56, 56, "background:#0a0b11c0;") + logo(0, 18, 14, 44)
    inner += box(46, 48, 24, 22, "background:#0a0b11;") + text("16", 46, 48, 24, 23, 20, c="#ffd35a")
    inner += text(player, 76, 6, 170, 27, 24, "left") + text("5/1/7", 240, 6, 100, 27, 20, "right", "#ffd35a")
    inner += box(76, 34, 264, 22, "background:#1c2a22;") + box(76, 34, 218, 22, "background:linear-gradient(#8fe08a 2px,#3fae55 2px 18px,#2b7f45 18px);") + text("1820 / 2200", 76, 34, 264, 22, 20)
    inner += box(76, 58, 264, 14, "background:linear-gradient(#8fc4ff 2px,#3f7fe0 2px 10px,#2b58a8 10px);") + text(say("ULT READY"), 82, 58, 252, 14, 10, "left")
    for i in range(3):
        inner += box(10 + 52 * i, 76, 48, 48, "background:#0a0b11;") + sprite("skills", f"gunner_{i}", 10 + 52 * i, 76, 48, 48)
        if i == 1:
            inner += box(62, 76, 48, 26, "background:#06070bb8;") + text("4", 62, 76, 48, 49, 24)
        inner += box(10 + 52 * i, 76, 44, 44, f"border:2px solid {line};")
    for i, (icon, v) in enumerate(zip(("ad", "ap", "armor", "mr", "as", "speed"), (310, 0, 96, 58, 172, 1135))):
        x, y = 166 + 60 * (i // 2), 77 + 24 * (i % 2)
        inner += sprite("icons", icon, x, y + 2, 16, 16) + text(v, x + 20, y, 40, 23, 20, "left", "#e6e8f0")
    inner += sprite("logos" + hd, theme, 0, 128, 350, 128, smooth=not pixel)
    f += box(0, 28, 350, 256, inner=inner)

    # ---- aviso: um quadro do mod (notice.rs), com o monstro ou já com o logo do time
    def notice(at):
        out = ""
        for node, x, y, w, h, c, tag, s, size, name, align in frames[theme][round(at * 30)]:
            x, tint = 1300 - x - w if winner else x, None if c.startswith("#ffffff") else c[:7]
            if s:
                out += box(x, y, w, h, f"font:{size}px/{h}px {name},sc,kr;text-align:{align};color:{c};white-space:nowrap;", s)
            elif node.startswith("logo"):
                out += logo(winner, x, y, w)
            elif node == "brand":
                out += f'<div style="opacity:{int(c[7:] or "ff", 16) / 255}">{sprite("brands", theme + "_0", x, y, w, h, smooth=True)}</div>'
            elif not tag:
                out += box(x, y, w, h, f"background:{c};")
            else:
                name = {"face": "monsters", "icon": "icons"}.get(node, "notices")
                out += sprite(name, tag, x, y, w, h) if not tint else f'<div style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;isolation:isolate">{sprite(name, tag, 0, 0, w, h, tint)}</div>'
        return box(0, 40, 1300, 98, inner=out)

    if only:
        return bar if only == "bar" else notice(1.57) + bar

    # ---- Power Play e relógio. Embaixo, a escala das barras deixa cada tira do aviso com um número inteiro de pixels.
    c = color[winner]
    frame = lambda w, h, edge, back: box(0, 0, w, h, "background:#06070b;") + box(2, 2, w - 4, h - 4, f"background:{edge};") + box(4, 4, w - 8, h - 8, f"background:{back};")
    p = frame(210, 62, c, "#14131f") + box(4, 4, 36, 36, "background:#2a1a48;") + sprite("icons", "morgard", 11, 13, 22, 18, "#c08cff")
    p += sprite("icons", "gold", 50, 7, 18, 18, "#ffd35a") + text("+3,400", 74, 4, 128, 25, 24, "left")
    p += box(46, 31, 124, 6, "background:#2a1a3c;") + box(46, 31, 78, 6, "background:#9a3df2;") + text("1:14", 170, 27, 34, 12, 12, "right")
    p += box(4, 38, 202, 20, "background:#2a1a48;") + text(say("MORGARD POWER PLAY"), 4, 38, 202, 20, 12)
    sponsor = "" if f"{theme}_1" not in sheets["brands"][2] else frame(210, 62, "#7a3fc0", "#14131f") + text(say("POWERED BY"), 4, 7, 202, 14, 12, c="#d8d4e6") + sprite("brands", theme + "_1", 53, 21, 104, 34, smooth=True)
    clocks = ""
    for i, (who, edge, back, light) in enumerate((("morgard", "#7a3fc0", "#17102a", "#c08cff"), ("serpen", "#8fe08a", "#1f4a29", "#8fe08a"))):
        k = frame(136, 48, edge, back) + sprite("icons", who, 8, 10, 33, 27, light)
        k += text("1:42", 42, 8, 90, 32, 36) if i == 0 else text(say("SERPEN"), 44, 7, 88, 21, 20, c=light) + text(say("HAS SPAWNED"), 44, 28, 88, 14, 12, c=light)
        clocks += box(i * 138, 0, 136, 48, inner=k)

    big = lambda x, y, k, inner: f'<div style="left:{x}px;top:{y}px;transform:scale({k});transform-origin:0 0">{inner}</div>'
    brands = sponsors.get(theme, "").split(",") if theme in sponsors else []
    tiles, wide = "", 794 / max(3, len(brands)) - 10
    tall = wide * 64 / 175
    for i in range(len(brands)):
        x, y = 766 + i * (wide + 10), 665 - tall / 2
        tiles += box(x, y, wide, tall, f"background:{panel};") + sprite("sponsors" + hd, f"{theme}_{i}", x, y, wide, tall, smooth=not pixel) + box(x, y, wide - 4, tall - 4, f"border:2px solid {line};")
    top = 0 if brands else 60
    sponsor = big(766, 505, 1.62, sponsor) if len(brands) > 1 else ""
    return f"""<body style="background:radial-gradient(circle at 50% 0,{mix(panel, line, .45)},{panel} 60%,#07080c)">
{big(0, 0, 32 / 26, notice(4.5) + bar)}{big(40, 210, 1.95, f)}{big(766, 210 + top, 16 / 26, notice(1.57) + bar)}
{big(766, 385 + top, 1.62, p)}{big(1132, 395 + top, 1.56, clocks)}{sponsor}{tiles}
<div style="left:0;top:{H - 92}px;width:{W}px;text-align:center;font:600 34px barlow_condensed;color:#fff">ESPORTS SCOREBOARDS &nbsp;·&nbsp; {t['event']}</div>
<div style="left:0;top:{H - 46}px;width:{W}px;text-align:center;font:18px barlow;color:#ffffff90">Prévia montada com a arte do mod · Mock-up made with the mod's art</div>"""


def face(name, file):
    return f"@font-face{{font-family:{name};src:url({uri((MOD / 'font' / file).read_bytes(), 'font/ttf')})}}"


FONTS = "".join([face("pixel10", "fusion_pixel_10.ttf"), face("pixel12", "fusion_pixel_12.ttf")] + [face(n, n + ".ttf") for n in SCALE])
FONTS += '@font-face{font-family:sc;src:local("Microsoft YaHei Bold"),local("Microsoft YaHei")}@font-face{font-family:kr;src:local("Malgun Gothic Bold"),local("Malgun Gothic")}'
frames = {}
for pixel in (False, True):
    frames |= dump([(t, w, int(m == "serpen"), (a, b)[w][0], teams[(a, b)[w][0]][0]) for t, a, b, w, m, _, p in SCENES if p == pixel], pixel)


def page(w, h, body):
    return f"<!doctype html><meta charset=utf8><style>{FONTS}body{{margin:0;width:{w}px;height:{h}px;overflow:hidden}}div{{position:absolute}}</style>{body}"


def heading(w, y, size, text, font="barlow_condensed", color="#fff"):
    return f'<div style="left:0;top:{y}px;width:{w}px;text-align:center;font:{400 if font == "pixel12" else 600} {size}px {font};color:{color}">{text}</div>'


def pages():
    back = '<body style="background:radial-gradient(circle at 50% 0,#2a3350,#11141f 60%,#07080c)">'
    big = lambda x, y, k, inner: f'<div style="left:{x}px;top:{y}px;transform:scale({k});transform-origin:0 0">{inner}</div>'
    bars = "".join(big(0, 206 + n * 67, 1024 / 1300, scene(*s, "bar")) for n, s in enumerate(SCENES))
    yield "capa", 1024, 1024, back + heading(1024, 36, 84, "ESPORTS SCOREBOARDS", "pixel12") + heading(1024, 134, 48, "Teamfight Manager 2", "pixel12", "#8ff0d8") + bars
    # 8/13 = 800 px por coluna, e cada tira do aviso com um número inteiro de pixels.
    grid = "".join(big(n % 2 * 800, 84 + n // 2 * 128, 8 / 13, scene(*s, "notice")) for n, s in enumerate(SCENES))
    note = heading(W, H - 34, 18, "Prévia montada com a arte do mod · Mock-up made with the mod's art", "barlow", "#ffffff90")
    yield "01_avisos", W, H, back + heading(W, 14, 40, "12 PLACARES, 12 AVISOS &nbsp;·&nbsp; 12 SCOREBOARDS, 12 ALERTS") + grid + note
    for n, s in enumerate(SCENES, 2):
        yield f"{n:02}_{s[0]}", W, H, scene(*s)


out = ROOT / "previews/workshop"
out.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    def shot(p):
        name, w, h, body = p
        html, png = Path(tmp) / f"{name}.html", out / f"{name}.png"
        html.write_text(page(w, h, body), encoding="utf8")
        subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--user-data-dir={tmp}/{name}", f"--window-size={w},{h}", f"--screenshot={png}", html.as_uri()], check=True, capture_output=True, timeout=60)
        print(png.name, png.stat().st_size // 1024, "KB")

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(shot, pages()))
