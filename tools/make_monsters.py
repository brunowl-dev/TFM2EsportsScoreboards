"""Monta aseprite_resources/ui/monsters: o Morgard e o Serpen do jogo parados (<nome>_idle_<n>) e morrendo (<nome>_dead_<n>), em quadros
do mesmo tamanho, cortados na altura das janelas do notice.rs. A arte vem do bundle do jogo.

Uso: python tools/make_monsters.py ["<caminho do bundle.game_data>"]
"""
import json
import mmap
import struct
import sys
import zlib
from pathlib import Path

BUNDLE = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data"
OUT = Path(__file__).resolve().parent.parent / "mod/tfm2_esports_scoreboards/aseprite_resources/ui"
PATH = b"asset/base/aseprite_resources/ingame/"
W, H = 150, 94
BOX = 100, 42  # o aviso original, no Worlds: <nome>_box_..., sem ampliar
BOX_UP = {"morgard": 34, "serpen": 37}
LOW = 68  # os avisos do centro ficam embaixo da barra, onde há menos altura: <nome>_low_...
# Nome, arquivo no jogo, ampliação e quanto do quadro fica acima do centro do sprite, no inteiro e no baixo.
MONSTERS = [("morgard", b"epic", 1, (74, 60)), ("serpen", b"serpen", 2, (82, 72))]


def entry(m, name, magic):
    """Conteúdo de um arquivo do bundle: u32 tamanho do nome, nome, u32 tamanho, dados."""
    at = -1
    while (at := m.find(struct.pack("<I", len(name)) + name, at + 1)) >= 0:
        start = at + 4 + len(name)
        size = struct.unpack("<I", m[start:start + 4])[0]
        if m[start + 4:start + 4 + len(magic)] == magic:
            return m[start + 4:start + 4 + size]
    raise SystemExit(f"nao achei {name.decode()}: o jogo mudou?")


def read_png(data):
    at, idat = 8, b""
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        body = data[at + 8:at + 8 + size]
        if kind == b"IHDR":
            w, h, depth, color, _, _, lace = struct.unpack(">IIBBBBB", body)
            assert (depth, color, lace) == (8, 6, 0), "formato de PNG inesperado"
        elif kind == b"IDAT":
            idat += body
        at += size + 12
    raw, rows, last, n = zlib.decompress(idat), [], bytes(w * 4), w * 4 + 1
    for y in range(h):
        kind, row = raw[y * n], bytearray(raw[y * n + 1:(y + 1) * n])
        for i in range(w * 4):
            a, b, c = row[i - 4] if i > 3 else 0, last[i], last[i - 4] if i > 3 else 0
            if kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                add = a if pa <= pb and pa <= pc else b if pb <= pc else c
            else:
                add = (0, a, b, (a + b) // 2)[kind]
            row[i] = (row[i] + add) & 255
        rows.append(row)
        last = row
    return rows


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


with open(sys.argv[1] if len(sys.argv) > 1 else BUNDLE, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
    found = [(who, zoom, up, read_png(entry(m, PATH + name + b"#sheet", b"\x89PNG")), json.loads(entry(m, PATH + name + b"#anim", b"{"))["anims"])
             for who, name, zoom, up in MONSTERS]

frames = [(f"{who}_{a}_{i}", zoom, up, sheet, f["data"]) for who, zoom, up, sheet, anims in found
          for a in ("idle", "dead") for i, f in enumerate(anims[a]["frames"])]
total, WIDTH = H * len(frames), 2 * W + BOX[0]
image, images = [bytearray(WIDTH * 4) for _ in range(total)], {}
for i, (tag, zoom, ups, sheet, r) in enumerate(frames):
    x, y, w, h = (int(r[k]) for k in "xywh")
    sizes = [(ups[0], H, W, zoom), (ups[1], LOW, W, zoom), (BOX_UP[tag.split("_")[0]], *BOX[::-1], 1)]
    for column, (up, tall, wide, zoom) in enumerate(sizes):
        left, top = (wide - w * zoom) // 2, up - h * zoom // 2  # os quadros do jogo têm o mesmo centro
        for row in range(max(0, top), min(tall, top + h * zoom)):
            source = sheet[y + (row - top) // zoom]
            art = b"".join(source[c * 4:c * 4 + 4] * zoom for c in range(x, x + w))[max(0, -left) * 4:]
            art = art[:(wide - max(0, left)) * 4]  # os cacos voam para fora do quadro
            at = (column * W + max(0, left)) * 4
            image[i * H + row][at:at + len(art)] = art
        name = tag.replace("_", ("_", "_low_", "_box_")[column], 1)
        images[name] = {"x": column * W / WIDTH, "y": i * H / total, "w": wide / WIDTH, "h": tall / total}
out = b"".join(b"\0" + line for line in image)
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, total, 8, 6, 0, 0, 0))
(OUT / "monsters#sheet.png").write_bytes(png + chunk(b"IDAT", zlib.compress(bytes(out), 9)) + chunk(b"IEND", b""))
(OUT / "monsters#data.sprite_sheet").write_text(json.dumps({"images": images}, indent=1) + "\n")
print(len(frames), "quadros")
