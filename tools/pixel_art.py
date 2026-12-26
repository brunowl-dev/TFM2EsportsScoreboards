"""Desenhos feitos à mão, um caractere por pixel. O make_bars.py os transforma em imagem.

Cada pixel vale 2 na tela. "." é transparente.
"""

# Brancos, para o mod pintar com a cor do visual.
MONO = {
    "tower": """
##.##.##
########
########
.######.
.##..##.
.##..##.
.######.
########
########""",
    "gold": """
..#####..
.#.....#.
#..###..#
#.#####.#
#.#####.#
#.#####.#
#..###..#
.#.....#.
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
MONO_COLORS = {"#": (255, 255, 255)}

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
    "W": "#...# #...# #...# #.#.# #.#.# ##.## #...#",
    "E": "##### #.... #.... ####. #.... #.... #####",
    "A": ".###. #...# #...# ##### #...# #...# #...#",
    "H": "#...# #...# #...# ##### #...# #...# #...#",
    "L": "#.... #.... #.... #.... #.... #.... #####",
    "N": "#...# ##..# ##..# #.#.# #..## #..## #...#",
    "G": ".#### #.... #.... #.### #...# #...# .####",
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


CUP = """
...###########...
#################
#..###########..#
#..###########..#
#..###########..#
.#.###########.#.
.##.#########.##.
...#.#######.#...
.....#######.....
......#####......
.......###.......
.......###.......
.......###.......
......#####......
.....#######.....
....#########....
....#########...."""
# Recortes no meio da taça, a partir da coluna 6 e da linha 2.
STAR = "..#.. ##### .###. ##.##"
SUN = ".###. ##### ##### ##### .###."


def cup(mark, small=False):
    """Taça da Challengers Cup, 17x17: estrela no Western e sol nascente no Eastern. A `small`, de 14 de altura, cabe no topo sem
    pisar na moldura: a base reta dela se confundia com a linha."""
    hole = {(6 + x, 2 + y) for y, row in enumerate(mark.split()) for x, c in enumerate(row) if c == "#"}
    return {(x, y) for y, row in enumerate(r for i, r in enumerate(CUP.split()) if not small or i not in (10, 11, 16)) for x, c in enumerate(row) if c == "#"} - hole


def logo(symbol, title, step, below, below_step):
    """Símbolo no dobro, título no triplo e a linha de baixo na mesma largura: 34 pixels de altura."""
    big = {(2 * x + i, 2 * y + j) for x, y in symbol for i in (0, 1) for j in (0, 1)}
    return big | word(title, 3, step, 44, 0) | word(below, 1, below_step, 44, 27)


# Visuais sem liga de verdade: símbolo do topo e logo do bloco.
OWN = {
    "scrim": (swords(), logo(swords(), "TFM2", 18, "SCRIM", 16)),
    "chwest": (cup(STAR, True), logo(cup(STAR), "WEST", 18, "CHALLENGERS", 6)),
    "cheast": (cup(SUN, True), logo(cup(SUN), "EAST", 18, "CHALLENGERS", 6)),
}
