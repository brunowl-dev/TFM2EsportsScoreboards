"""Extrai os layouts originais da partida do bundle do jogo para original/.

Uso: python tools/extract_layout.py ["<caminho do bundle.game_data>"]
Rodar de novo a cada atualização do jogo e comparar com a versão anterior.
"""
import mmap
import re
import struct
import sys
from pathlib import Path

BUNDLE = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data"
OUT = Path(__file__).resolve().parent.parent / "original"
PREFIX = b"asset/base/ui/layout/"

# Entrada do bundle: u32 2, "ui", u32 tamanho do caminho, caminho, u32 tamanho do texto, texto.
ENTRY = re.compile(rb"\x02\0\0\0ui(.{4})(?=" + PREFIX + rb"ingame)", re.S)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else BUNDLE
    count = 0
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
        for hit in ENTRY.finditer(m):
            start = hit.end()
            end = start + struct.unpack("<I", hit.group(1))[0]
            name = m[start:end].decode("ascii")
            assert re.fullmatch(r"[a-z0-9_/]+", name), f"caminho inesperado: {name!r}"
            size = struct.unpack("<I", m[end:end + 4])[0]
            text = m[end + 4:end + 4 + size]
            assert text.count(b"{") == text.count(b"}") > 0, f"layout cortado: {name}"
            target = OUT / (name[len(PREFIX):] + ".ui")
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(text)
            print(f"{size:7}  {target.relative_to(OUT)}")
            count += 1
    assert count, "nenhum layout encontrado: o formato do bundle mudou?"


main()
