"""A timber dining lodge with a cutaway shell and six loose pieces of furniture.

All nodes use the lodge basis. The tables and benches have their own pivots
so a hit can throw the same meshes from their places on the floor.
"""

import math

import bpy

from .geometry import TintedBuilder, export_selection
from .materials import vertex_material


CREAM = "#ffe4a8"
RED = "#ac2820"
OAK = "#ab602b"
DARK = "#502619"
PINE = "#185348"
FLOOR = 0.32


def shell(b):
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
    # Take the side glazing away with the roof. An undersized ball can
    # bounce along either side of the rotated building.
    for x in (-4.92, 4.92):
        for y in (-3.86, -0.05, 3.83):
            b.box((0.31, 0.31, 2.72), (x, y, 2.74), dark)
        for y in (-1.94, 1.86):
            b.box((0.15, 3.65, 2.18), (x, y, 2.67), b.paint("#f2c37b"))
            b.box((0.23, 0.13, 2.16), (x, y, 2.67), dark)
        b.box((0.41, 8.65, 0.25), (x, 0, 3.98), dark)


def hall(b):
    dark, oak = b.paint(DARK), b.paint(OAK)
    b.box((10.4, 9.0, 0.24), (0, 0, 0.12), b.m["stone"])
    boards = ("#b87742", "#c68649", "#b16e3d", "#bf7d43")
    for i in range(16):
        y = -5.73 + (i + 0.5) * 10.1 / 16
        b.box((10.35, 10.1 / 16, 0.10), (0, y, FLOOR - 0.05), b.paint(boards[i % 4]))
    for i in range(3):
        b.box((4.8, 0.48, 0.12), (0, -5.92 - i * 0.44, 0.26 - i * 0.10), oak)
    b.box((10.0, 0.32, 3.68), (0, 4.16, 2.16), b.m["wood"])
    b.box((10.24, 0.48, 0.24), (0, 4.16, 4.04), dark)
    for x in (-4.92, 4.92):
        b.box((0.29, 8.6, 1.13), (x, 0, 0.87), b.m["stone"])
        b.box((0.38, 8.6, 0.14), (x, 0, 1.48), dark)
    # Back door, a glazed service hatch and a painted pine counter.
    b.box((1.76, 0.13, 2.69), (0, 3.95, 1.66), dark)
    b.box((1.46, 0.14, 2.52), (0, 3.85, 1.57), b.paint(PINE))
    b.box((1.12, 0.08, 1.34), (0, 3.72, 2.0), b.m["win_warm"])
    b.box((2.8, 0.14, 1.92), (-2.82, 3.86, 2.16), dark)
    b.box((3.45, 0.87, 1.07), (-2.78, 2.45, 0.85), b.paint(PINE))
    b.box((3.68, 1.08, 0.17), (-2.78, 2.45, 1.46), oak)
    for x in (-4.2, -3.48, -2.76, -2.04, -1.32):
        b.box((0.10, 0.05, 1.0), (x, 2.0, 0.85), oak)


def fittings(b):
    # A red woven runner with a stepped diamond pattern.
    cream, red = b.paint(CREAM), b.paint(RED)
    b.box((1.70, 7.6, 0.022), (0, -0.31, FLOOR + 0.012), red)
    for side in (-1, 1):
        b.box((0.08, 7.5, 0.012), (side * 0.70, -0.31, FLOOR + 0.027), cream)
    for y in (-3.34, -1.84, -0.34, 1.16, 2.66):
        for size, ink, z in [(0.8, cream, 0.03), (0.49, b.paint(PINE), 0.043), (0.21, cream, 0.056)]:
            b.box((size, size, 0.014), (0, y, FLOOR + z), ink, rot=(0, 0, math.pi / 4))
    # Red enamel wall clock above the firewood.
    for radius, y, mat in [(0.62, 3.91, red), (0.50, 3.82, cream)]:
        b.cyl(radius, radius, 0.12, (1.79, y, 2.84), mat, rot=(math.pi / 2, 0, 0), segs=16)
    b.box((0.08, 0.03, 0.36), (1.79, 3.73, 3.00), b.paint(DARK))
    b.box((0.07, 0.03, 0.29), (1.69, 3.72, 2.92), b.paint(DARK), rot=(0, -0.9, 0))
    # A tiled stove with a warm grate, firewood and a brass flue.
    b.box((1.72, 1.56, 2.54), (3.59, 2.85, 1.60), b.paint("#1b5b54"), bevel=0.09, segs=1)
    for z in (0.49, 1.45, 2.33, 2.88):
        b.box((1.81, 1.69, 0.11), (3.59, 2.85, z), b.paint("#83b8a0"))
    b.box((1.13, 0.14, 0.81), (3.59, 2.04, 0.96), b.paint("#231319"))
    b.box((0.90, 0.10, 0.51), (3.59, 1.92, 0.96), b.m["win_warm"])
    for x in (3.29, 3.59, 3.89):
        b.box((0.055, 0.05, 0.56), (x, 1.84, 0.96), b.paint(DARK))
    b.cyl(0.25, 0.25, 1.0, (3.65, 2.65, 3.4), b.paint("#48352d"), segs=10)
    for i in range(5):
        b.cyl(0.17, 0.17, 1.18, (1.32 + (i % 3) * 0.39, 2.76, 0.5 + (i // 3) * 0.33),
              b.paint("#d7964f"), rot=(math.pi / 2, 0, 0), segs=7)
    # Crockery, thermos flasks and shelves.
    for z in (1.71, 2.41):
        b.box((2.78, 0.51, 0.085), (-2.82, 3.55, z), b.paint(OAK))
        for i, mat in enumerate((cream, red, cream, b.paint("#509d89"), red)):
            h = 0.27 if i % 2 else 0.39
            b.cyl(0.116, 0.106, h, (-3.81 + i * 0.46, 3.52, z + 0.04 + h / 2), mat, segs=7)
    # Pendants on the rear beam leave a clear line of sight to the dining tables.
    for x in (-2.7, 2.7):
        b.box((0.16, 2.67, 0.20), (x, 2.76, 4.05), b.paint(DARK))
        b.cyl(0.034, 0.034, 0.75, (x, 1.55, 3.64), b.paint(DARK), segs=6)
        b.cyl(0.49, 0.18, 0.33, (x, 1.55, 3.13), red, segs=10)
        b.cyl(0.30, 0.35, 0.14, (x, 1.55, 2.91), b.m["win_warm"], segs=10)


def table(b):
    dark, pine = b.paint(DARK), b.paint(PINE)
    for x in (-0.80, 0.80):
        b.box((0.16, 1.03, 0.13), (x, 0, -0.40), dark)
        b.box((0.17, 0.44, 0.8), (x, 0, 0.00), dark)
    b.box((1.89, 0.16, 0.19), (0, 0, -0.17), b.paint(OAK))
    b.box((2.5, 1.24, 0.14), (0, 0, 0.39), b.paint("#e0974a"), bevel=0.042, segs=1)
    b.box((0.68, 1.26, 0.03), (0, 0, 0.47), b.paint(RED))
    for x in (-0.76, 0.76):
        b.cyl(0.237, 0.26, 0.04, (x, 0, 0.479), b.paint("#ffefc2"), segs=10)
        b.cyl(0.108, 0.11, 0.20, (x, 0.38, 0.56), pine, segs=8)
    b.cyl(0.136, 0.127, 0.49, (0, 0, 0.73), pine, segs=8)
    b.cyl(0.12, 0.12, 0.08, (0, 0, 1.01), b.paint(CREAM), segs=8)


def bench(b):
    dark = b.paint(DARK)
    for x in (-0.77, 0.77):
        b.box((0.14, 0.43, 0.57), (x, 0, -0.04), dark)
        b.box((0.12, 0.12, 0.58), (x, 0.24, 0.42), dark)
    b.box((2.35, 0.53, 0.13), (0, 0, 0.19), b.paint(OAK))
    b.box((2.22, 0.48, 0.12), (0, 0, 0.31), b.paint(RED))
    b.box((2.29, 0.12, 0.30), (0, 0.24, 0.64), b.paint("#cc7840"))


def build(mats):
    m = dict(mats, paint=vertex_material("CabanaPaint", roughness=0.78))
    parts = []

    def part(name, draw, pos=(0, 0, 0), yaw=0):
        b = TintedBuilder(name, m)
        draw(b)
        obj = b.join()
        obj.name, obj.location, obj.rotation_euler.z = name, pos, yaw
        parts.append(obj)

    part("CabanaShell", shell)
    part("CabanaHall", hall)
    part("CabanaFittings", fittings)
    for x in (-2.63, 2.63):
        part("CabanaTable", table, (x, -1.17, FLOOR + 0.465))
        part("CabanaBench", bench, (x, -2.28, FLOOR + 0.325), math.pi)
        part("CabanaBench", bench, (x, -0.06, FLOOR + 0.325))
    bpy.ops.object.select_all(action="DESELECT")
    for obj in parts:
        obj.select_set(True)
    export_selection("cabana_lodge.glb")
