"""Desenhos feitos à mão, um caractere por pixel. O make_bars.py os transforma em imagem.

Cada pixel vale 2 na tela. "." é transparente.
"""

# Brancos, para o mod pintar com a cor do visual.
MONO = {
    "tower": """
##.###.##
#########
.+#####+.
..##.##..
..##.##..
..#####..
..+###+..
.#######.
#########""",
    "gold": """
..#####..
.#######.
###...###
##..#..##
##..#..##
##..#..##
###...###
.#######.
..#####..""",
    "serpen": """
#...###...#
##.#####.##
.#########.
###..#..###
####.#.####
.#########.
..#.#.#.#..
..#######..
...#####...""",
    "morgard": """
##.......##
###.###.###
.#########.
.#..###..#.
.##..#..##.
.#########.
.#.#.#.#.#.
.##.....##.
..#######..""",
    "up_blue": """
...#
..##
.###
####
.###
..##
...#""",
    "up_red": """
#...
##..
###.
####
###.
##..
#...""",
    "detail": """
###......###
#..........#
#...####...#
...######...
...######...
....####....
............
..########..
.##########.
.##########.
#..........#
###......###""",
}
MONO_COLORS = {"#": (255, 255, 255), "+": (170, 170, 170)}

# Atributos: L = luz, m = cor principal, d = sombra. Cada um com as suas três cores.
STATS = {
    "ad": ("""
......Lm
.....Lmm
....Lmm.
m..Lmm..
.mLmm...
..mm....
.mdmm...
md..m...""", "#ffd0a0", "#ff9340", "#b0521c"),
    "ap": ("""
....mmm.
...mLLmm
...mLmmm
...mmmmd
....mmd.
...dd...
..dd....
.dd.....""", "#ecd0ff", "#b06cf0", "#7440b0"),
    "armor": ("""
mmmmmmmm
mLLLmmmd
mLLmmmmd
mLmmmmdd
mLmmmmdd
.mmmmdd.
..mmdd..
...dd...""", "#ffeeb8", "#e0b050", "#946628"),
    "mr": ("""
..mmmm..
.mLLLmm.
mLLmmmmd
mLmLLmmd
mmmLLmmd
mmmmmmdd
.mmmmdd.
..dddd..""", "#cfeeff", "#58a8ee", "#2c64a8"),
    "as": ("""
dd....Lm
.....Lmm
ddd.Lmm.
...Lmm..
dd.mm...
.mmm....
..mmm...
.m..m...""", "#e4ffc8", "#8fdc5c", "#4c9440"),
    "speed": ("""
.LLmm...
.Lmmd...
.Lmmd...
.Lmmd...
.Lmmmm..
.Lmmmmmm
.mmmmmmm
.dd.dddd""", "#ffffff", "#d4d8e4", "#8488a0"),
}

LETTERS = {
    "T": "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..",
    "F": "##### #.... #.... ####. #.... #.... #....",
    "M": "#...# ##.## #.#.# #.#.# #...# #...# #...#",
    "2": "####. ....# ....# .###. #.... #.... #####",
    "S": ".#### #.... #.... .###. ....# ....# ####.",
    "C": ".#### #.... #.... #.... #.... #.... .####",
    "R": "####. #...# #...# ####. #.#.. #..#. #...#",
    "I": "##### ..#.. ..#.. ..#.. ..#.. ..#.. #####",
}


def swords():
    """Duas espadas cruzadas, 17x17: o símbolo do visual de treino."""
    one = {(i + a, i + b) for i in range(11) for a, b in ((0, 0), (1, 0), (0, 1))}
    one |= {(x, 22 - x) for x in range(8, 15)} | {(i, i) for i in range(11, 15)}
    one |= {(x, y) for x in (15, 16) for y in (15, 16)}
    return one | {(16 - x, y) for x, y in one}


def word(text, scale, step, x0, y0):
    return {
        (x0 + n * step + x * scale + i, y0 + y * scale + j)
        for n, letter in enumerate(text)
        for y, row in enumerate(LETTERS[letter].split())
        for x, c in enumerate(row) if c == "#"
        for i in range(scale) for j in range(scale)
    }


def scrim_logo():
    """Espadas no dobro, "TFM2" no triplo e "SCRIM" embaixo, na mesma largura: 113x34."""
    big = {(2 * x + i, 2 * y + j) for x, y in swords() for i in (0, 1) for j in (0, 1)}
    return big | word("TFM2", 3, 18, 44, 0) | word("SCRIM", 1, 16, 44, 27)
