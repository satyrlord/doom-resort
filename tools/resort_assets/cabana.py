"""The timber lodge, porch, glazed doors and shutters form one closed building."""

import math

from .geometry import TintedBuilder
from .materials import vertex_material


CREAM = "#ffe4a8"
RED = "#ac2820"
OAK = "#ab602b"
DARK = "#502619"
PINE = "#185348"
FLOOR = 0.32


def build(mats):
    m = dict(mats, paint=vertex_material("CabanaPaint", roughness=0.78))
    b = TintedBuilder("Cabana", m)
    # Snow extends beyond the rafters. The triangular timber face stays
    # exposed under the two slopes, including at the ridge.
    dark, oak, cream = b.paint(DARK), b.paint(OAK), b.paint(CREAM)
    b.box((10.0, 0.30, 3.7), (0, -4.15, 2.17), b.m["wood"])
    b.box((10.0, 8.6, 1.15), (0, 0, 4.52), b.m["wood"])
    b.prism_y([(-5.65, 5), (5.65, 5), (0, 8.48)], 10.1, (0, -0.3, 0), dark)
    b.box((10.8, 0.25, 0.24), (0, -5.34, 5.08), oak)
    for side in (-1, 1):
        angle = side * 0.552
        b.box((7.0, 10.5, 0.34), (2.9 * side, -0.3, 6.93), dark, rot=(0, angle, 0))
        b.box((7.1, 10.62, 0.38), (2.92 * side, -0.3, 7.30), b.m["snow"],
              rot=(0, angle, 0), bevel=0.11, segs=1)
        b.box((6.82, 0.15, 0.12), (side * 2.9, -5.58, 6.94), cream, rot=(0, angle, 0))
        b.box((0.2, 0.22, 1.3), (side * 1.25, -5.37, 6.12), oak)
        b.box((0.30, 0.30, 4.72), (side * 4.64, -5.09, 2.68), dark)
        b.box((1.65, 0.25, 0.23), (side * 4.02, -5.09, 4.42), dark, rot=(0, angle, 0))
        # Cream mullions, green plank shutters and snow on the window sills.
        x = side * 2.83
        b.box((2.30, 0.14, 1.86), (x, -4.37, 2.10), dark)
        b.box((2.06, 0.08, 1.60), (x, -4.47, 2.10), b.m["win_warm"])
        for dx in (-0.36, 0.36):
            b.box((0.09, 0.09, 1.65), (x + dx, -4.55, 2.10), cream)
        b.box((2.1, 0.09, 0.09), (x, -4.55, 2.29), cream)
        b.box((2.48, 0.36, 0.13), (x, -4.51, 1.19), b.m["snow"])
        for dx in (-1.42, 1.42):
            b.box((0.5, 0.16, 1.84), (x + dx, -4.39, 2.10), b.paint(PINE))
            for z in (1.53, 2.67):
                b.box((0.46, 0.07, 0.10), (x + dx, -4.49, z), oak)
    b.box((1.78, 0.20, 2.74), (0, -4.35, 1.69), dark)
    b.box((1.48, 0.12, 2.54), (0, -4.50, 1.59), b.paint("#88302a"))
    b.box((1.11, 0.08, 1.28), (0, -4.59, 2.00), b.m["win_warm"])
    b.box((0.29, 0.09, 0.09), (0.50, -4.64, 1.18), cream)
    b.box((5.76, 0.23, 1.26), (0, -5.12, 4.09), dark)
    b.box((5.55, 0.06, 1.08), (0, -5.26, 4.09), b.paint(RED))
    b.lettering("CABANA", (0, -5.305, 4.09), 4.35, 0.85, CREAM)
    for x in (-2.43, 2.43):
        b.box((0.36, 0.05, 0.36), (x, -5.31, 4.09), cream, rot=(0, math.pi / 4, 0))
    b.box((0.78, 0.20, 0.78), (0, -5.42, 6.48), b.paint(RED), rot=(0, math.pi / 4, 0))
    b.box((0.43, 0.08, 0.43), (0, -5.55, 6.48), cream, rot=(0, math.pi / 4, 0))
    b.box((1.0, 1.1, 3.4), (3.65, 2.65, 7.19), b.m["stone"])
    b.box((1.32, 1.38, 0.23), (3.65, 2.65, 8.98), b.m["snow"], bevel=0.08, segs=1)
    for x in (-4.92, 4.92):
        for y in (-3.86, -0.05, 3.83):
            b.box((0.31, 0.31, 2.72), (x, y, 2.74), dark)
        for y in (-1.94, 1.86):
            b.box((0.15, 3.65, 2.18), (x, y, 2.67), b.paint("#f2c37b"))
            b.box((0.23, 0.13, 2.16), (x, y, 2.67), dark)
        b.box((0.41, 8.65, 0.25), (x, 0, 3.98), dark)
    b.box((10.4, 9.0, 0.24), (0, 0, 0.12), b.m["stone"])
    b.box((10.35, 10.1, 0.10), (0, -0.68, FLOOR - 0.05), oak)
    for i in range(3):
        b.box((4.8, 0.48, 0.12), (0, -5.92 - i * 0.44, 0.26 - i * 0.10), oak)
    b.box((10.0, 0.32, 3.68), (0, 4.16, 2.16), b.m["wood"])
    b.box((10.24, 0.48, 0.24), (0, 4.16, 4.04), dark)
    for x in (-4.92, 4.92):
        b.box((0.29, 8.6, 1.13), (x, 0, 0.87), b.m["stone"])
        b.box((0.38, 8.6, 0.14), (x, 0, 1.48), dark)
    b.export("cabana_lodge.glb")
