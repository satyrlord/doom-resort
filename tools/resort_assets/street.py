"""Street furniture on the routes into Piscu Roșu."""

import math

from .geometry import TintedBuilder
from .materials import vertex_material


CREAM = "#fff1cc"
INK = "#162331"
RED = "#bf3028"
BLUE = "#14508b"


def newsstand(m):
    b = TintedBuilder("newsstand", m)
    blue, cream, ink = b.paint("#145f6c"), b.paint(CREAM), b.paint(INK)
    b.box((4.04, 2.92, 0.26), (0, 0, 0.13), b.paint("#66615a"))
    b.box((3.86, 2.74, 2.65), (0, 0, 1.53), blue, bevel=0.07, segs=1)
    b.box((3.60, 0.14, 1.45), (0, -1.38, 1.9), ink)
    b.box((1.29, 0.06, 1.19), (0, -1.47, 1.94), b.paint("#b4602e"))
    b.box((3.85, 0.69, 0.12), (0, -1.59, 1.16), cream)
    # Coloured magazine covers on each side of the hatch.
    inks = (RED, "#e1a32c", BLUE, "#e9c69e", "#8c3151", "#459772")
    for side in (-1, 1):
        for row in range(3):
            z = 1.44 + row * 0.42
            for col in range(3):
                x = side * (0.86 + col * 0.34)
                color = inks[(row * 2 + col + side) % len(inks)]
                b.box((0.31, 0.075, 0.38), (x, -1.50, z), b.paint(color))
                b.box((0.24, 0.02, 0.06), (x, -1.55, z + 0.12), cream)
        b.box((0.08, 0.21, 1.41), (side * 0.68, -1.47, 1.92), cream)
        b.box((0.16, 2.42, 1.22), (side * 1.91, 0, 1.96), ink)
        for col in range(4):
            y = -0.85 + col * 0.56
            b.box((0.07, 0.49, 0.94), (side * 2.0, y, 1.94), b.paint(inks[col]))
            b.box((0.05, 0.35, 0.18), (side * 2.05, y, 2.21), cream)
    # Bundled papers on the counter and ribbed panels below.
    for i, x in enumerate((-1.37, -0.55, 1.16)):
        h = 0.08 + i * 0.045
        b.box((0.64, 0.37, h), (x, -1.72, 1.22 + h / 2), cream)
        b.box((0.075, 0.38, h + 0.01), (x, -1.72, 1.22 + h / 2), ink)
    for x in range(-4, 5):
        b.box((0.06, 0.06, 0.86), (x * 0.42, -1.39, 0.68), b.paint("#408790"))
    b.box((4.47, 3.86, 0.23), (0, -0.23, 2.86), ink, bevel=0.05, segs=1)
    b.box((4.48, 3.79, 0.16), (0, -0.19, 3.02), b.paint("#e6eced"), bevel=0.06, segs=1)
    b.box((4.22, 0.22, 1.06), (0, -2.04, 3.32), cream)
    b.box((4.04, 0.09, 0.90), (0, -2.19, 3.32), b.paint(RED))
    b.lettering("ZIARE", (0, -2.26, 3.32), 3.52, 0.68, CREAM)
    b.export("newsstand.glb")


def phone_booth(m):
    b = TintedBuilder("phone_booth", m)
    blue, cream, ink = b.paint(BLUE), b.paint(CREAM), b.paint(INK)
    b.box((1.64, 1.56, 0.16), (0, 0, 0.08), ink)
    b.box((1.42, 0.12, 2.32), (0, 0.66, 1.32), blue)
    # Open entry, frosted lower panes and a high enamel header.
    for x in (-0.68, 0.68):
        for y in (-0.65, 0.65):
            b.box((0.14, 0.14, 2.30), (x, y, 1.31), blue)
        b.box((0.10, 1.23, 0.94), (x, 0, 0.63), b.paint("#86c5d0"))
        for z in (0.28, 1.09, 2.07):
            b.box((0.125, 1.38, 0.09), (x, 0, z), blue)
    b.box((1.66, 1.61, 0.48), (0, 0, 2.54), blue, bevel=0.04, segs=1)
    b.box((1.76, 1.74, 0.16), (0, 0, 2.84), b.paint("#f2f4ef"), bevel=0.06, segs=1)
    b.lettering("TELEFON", (0, -0.825, 2.54), 1.50, 0.31, CREAM)
    # Yellow coin telephone, rotary dial, handset and trailing cord.
    b.box((1.16, 0.38, 0.10), (0, 0.35, 1.03), cream)
    b.box((0.64, 0.34, 0.88), (0.04, 0.40, 1.60), b.paint("#ffb71c"), bevel=0.05, segs=1)
    b.box((0.17, 0.035, 0.06), (0.10, 0.22, 1.89), ink)
    for y, r, mat in [(0.23, 0.18, ink), (0.18, 0.10, cream)]:
        b.cyl(r, r, 0.06, (0.1, y, 1.52), mat, rot=(math.pi / 2, 0, 0), segs=10)
    b.box((0.10, 0.10, 0.56), (-0.35, 0.21, 1.64), ink, rot=(0, -0.1, 0))
    for z in (1.39, 1.90):
        b.box((0.22, 0.20, 0.14), (-0.34, 0.19, z), ink, bevel=0.04, segs=1)
    b.box((0.032, 0.032, 0.30), (-0.32, 0.19, 1.20), ink)
    b.export("phone_booth.glb")


def build(mats):
    m = dict(mats, paint=vertex_material("StreetEnamel", roughness=0.54))
    newsstand(m)
    phone_booth(m)
