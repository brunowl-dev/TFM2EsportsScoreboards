"""Centraliza a Bebas Neue: a original tem as maiúsculas 0,1 em mais altas na linha que as outras fontes do mod.
Muda só as medidas verticais (hhea, typo e win). Uso: python tools/fix_bebas.py original.ttf saida.ttf
"""
import struct
import sys

data = bytearray(open(sys.argv[1], "rb").read())
tables = {}
for i in range(struct.unpack_from(">H", data, 4)[0]):
    tag, _, at, size = struct.unpack_from(">4sLLL", data, 12 + 16 * i)
    tables[tag] = (12 + 16 * i, at, size)
em = struct.unpack_from(">H", data, tables[b"head"][1] + 18)[0]
up = em // 10


def add(at, kind, delta):
    struct.pack_into(kind, data, at, struct.unpack_from(kind, data, at)[0] + delta)


hhea, os2, head = (tables[t][1] for t in (b"hhea", b"OS/2", b"head"))
assert struct.unpack_from(">hh", data, hhea + 4) == (em * 9 // 10, -em * 3 // 10), "nao e a original"
for at in (hhea + 4, hhea + 6, os2 + 68, os2 + 70):  # subida e descida (negativa)
    add(at, ">h", up)
add(os2 + 74, ">H", up)
add(os2 + 76, ">H", -up)


def checksum(at, size):
    block = bytes(data[at:at + size]) + b"\0" * (-size % 4)
    return sum(struct.unpack(f">{len(block) // 4}L", block)) & 0xFFFFFFFF


struct.pack_into(">L", data, head + 8, 0)
for entry, at, size in tables.values():
    struct.pack_into(">L", data, entry + 4, checksum(at, size))
struct.pack_into(">L", data, head + 8, (0xB1B0AFBA - checksum(0, len(data))) & 0xFFFFFFFF)
open(sys.argv[2], "wb").write(data)
