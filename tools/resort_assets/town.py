"""Snow-covered houses, garden plots and the municipal square."""

import math

from .geometry import AssetBuilder


def windows(b, m, xs, y, z, trim):
    for x in xs:
        b.box((1.56, 0.14, 1.7), (x, y, z), trim)
        b.box((1.24, 0.08, 1.39), (x, y - 0.08, z), m["win_warm"])
        b.box((0.08, 0.10, 1.4), (x, y - 0.12, z), trim)
        b.box((1.3, 0.10, 0.08), (x, y - 0.12, z + 0.25), trim)
        b.box((1.82, 0.31, 0.16), (x, y - 0.06, z - 0.82), m["snow"], bevel=0.035)


def gable(b, m, width, depth, eaves, rise, wall):
    b.prism_y([(-width, eaves), (width, eaves), (0, eaves + rise)], depth, (0, 0, 0), wall)
    pitch = math.atan2(rise, width)
    length = math.hypot(width, rise) + 0.82
    for side in (-1, 1):
        for height, thick, mat in [(0.01, 0.22, "wood_dark"), (0.25, 0.29, "snow")]:
            b.box((length, depth + 1.35, thick),
                  (side * (width / 2 + 0.2), 0, eaves + rise / 2 - 0.2 + height),
                  m[mat], rot=(0, side * pitch, 0), bevel=0.055)


def house(m, name, wall, trim, floors):
    b = AssetBuilder(name)
    h = floors * 3.0 + 0.65
    b.box((8.4, 7.5, 1.0), (0, 0, 0.43), m["stone"])
    b.box((8.0, 7.2, h - 0.8), (0, 0, h / 2 + 0.4), wall, bevel=0.04)
    gable(b, m, 4.0, 7.2, h, 3.15, m["wood"])
    windows(b, m, [-2.4, 2.4], -3.64, 2.16, trim)
    windows(b, m, [0], -3.64, h + 1.02, trim)
    if floors == 2:
        windows(b, m, [-2.4, 0, 2.4], -3.64, 5.08, trim)
        b.box((7.3, 1.64, 0.25), (0, -4.18, 3.6), m["wood_dark"])
        b.box((7.3, 0.16, 0.21), (0, -4.93, 4.62), m["snow"])
        for i in range(-10, 11):
            b.box((0.21, 0.15, 0.92), (i * 0.35, -4.93, 4.12), trim)
    for side in (-1, 1):
        for y in (-1.9, 1.85):
            for floor in range(floors):
                b.box((0.13, 1.3, 1.3), (side * 4, y, floor * 3 + 2.15), m["win_warm"])
        b.box((0.26, 0.26, h), (side * 3.92, -3.56, h / 2), trim)
    b.box((1.55, 0.24, 2.64), (0, -3.74, 1.76), trim)
    b.box((0.94, 0.15, 0.76), (0, -3.81, 2.45), m["win_warm"])
    for i in range(3):
        b.box((2.4, 0.44, 0.18), (0, -3.96 - i * 0.44, 0.46 - i * 0.18), m["stone"])
    b.box((0.96, 0.88, 3.54), (2.5, 1.95, h + 2.24), m["stone"])
    b.box((1.18, 1.12, 0.22), (2.5, 1.95, h + 4.07), m["snow"], bevel=0.06)
    b.export(f"{name}.glb")


def garage(m):
    b = AssetBuilder("garage")
    b.box((5.6, 6.4, 3.12), (0, 0, 1.56), m["concrete"], bevel=0.05)
    b.box((4.8, 0.18, 2.72), (0, -3.2, 1.36), m["wood_dark"])
    for s in (-1, 1):
        b.box((2.24, 0.18, 2.56), (s * 1.18, -3.24, 1.32), m["parka_teal"])
        b.box((2.1, 0.15, 0.12), (s * 1.18, -3.38, 1.31), m["cream"],
              rot=(0, -s * 0.72, 0))
        b.box((0.12, 0.2, 0.48), (s * 0.3, -3.36, 1.2), m["steel"])
    b.box((6.0, 6.95, 0.18), (0, -0.1, 3.2), m["wood_dark"])
    b.box((6.08, 7.05, 0.29), (0, -0.1, 3.42), m["snow"], bevel=0.12)
    b.export("garage.glb")


def garden(m):
    b = AssetBuilder("garden")
    for x in (-2.8, 2.8):
        for z in (0.35, 0.92):
            b.box((0.12, 6, 0.12), (x, 0, z), m["wood_dark"])
        for j in range(-6, 7):
            b.box((0.16, 0.29, 1.24), (x, j * 0.48, 0.62), m["wood"])
    for x in (-1.26, 1.26):
        b.box((1.86, 5.1, 0.38), (x, 0, 0.19), m["wood_dark"])
        b.box((1.77, 5.0, 0.32), (x, 0, 0.38), m["snow"], bevel=0.14)
        for y in (-1.6, 0, 1.6):
            b.sphere(0.65, (x, y, 0.56), m["pine"], 8, 5, scale=(1.1, 1, 0.8))
            b.sphere(0.58, (x, y, 0.83), m["snow"], 8, 5, scale=(1, 0.94, 0.56))
    b.export("garden.glb")


def apple_tree(m):
    b = AssetBuilder("apple_tree")
    b.cyl(0.28, 0.15, 2.85, (0, 0, 1.38), m["bark"], segs=9)
    b.cyl(0.297, 0.25, 0.95, (0, 0, 0.45), m["cream"], segs=9)
    for i in range(5):
        a = i * 2.4
        x, y = math.cos(a), math.sin(a)
        z = 2.35 + i * 0.41
        b.cyl(0.14, 0.08, 2.15, (x * 0.68, y * 0.68, z - 0.5), m["bark"],
              rot=(0, 0.84, a), segs=6)
        b.sphere(1.05, (x * 1.16, y * 1.16, z + 0.3), m["pine"], 9, 6, scale=(1, 1.02, 0.82))
        b.sphere(1.01, (x * 1.16, y * 1.16, z + 0.69), m["snow"], 9, 5, scale=(1, 1, 0.56))
        b.sphere(0.143, (x * 2.1, y * 2.1, z), m["crimson"], 7, 4)
    b.export("apple_tree.glb")


def town_hall(m):
    b = AssetBuilder("town_hall")
    b.box((24.4, 11.6, 1.4), (0, 0, 0.62), m["stone"])
    b.box((24, 11, 8.5), (0, 0, 5.45), m["cream"], bevel=0.08)
    for z in (3.1, 7.4):
        windows(b, m, [-10.2, -7.5, -4.8, 4.8, 7.5, 10.2], -5.54, z, m["sign_red"])
    for z in (5, 9.55):
        b.box((24.6, 11.54, 0.35), (0, 0, z), m["wood_dark"])
    b.prism_x([(-6.3, 9.72), (6.3, 9.72), (0, 13)], 25.2, (0, 0, 0), m["sign_red"])
    b.prism_x([(-6.42, 9.98), (6.42, 9.98), (0, 13.42)], 25.5, (0, 0, 0), m["snow"])
    b.box((6.4, 7.1, 16.8), (0, -3.5, 8.4), m["stone"])
    b.box((5.6, 0.2, 15.7), (0, -7.05, 8.5), m["cream"])
    b.box((6.85, 7.6, 0.45), (0, -3.5, 16.8), m["sign_red"])
    b.cyl(5.18, 0.1, 5.9, (0, -3.5, 19.9), m["parka_teal"], segs=4, rot=(0, 0, math.pi / 4))
    b.sphere(0.45, (0, -3.5, 22.94), m["gold"], 10, 7)
    for r, y, mat in [(2.39, -7.22, "gold"), (2.16, -7.37, "win_warm")]:
        b.cyl(r, r, 0.23, (0, y, 13.1), m[mat], segs=36, rot=(math.pi / 2, 0, 0))
    for i in range(12):
        a = i * math.pi / 6
        b.box((0.13, 0.12, 0.37), (1.84 * math.sin(a), -7.51, 13.1 + 1.84 * math.cos(a)),
              m["pants_navy"], rot=(0, a, 0))
    for a, length in [(0.92, 1.74), (-1.1, 1.18)]:
        b.box((0.22, 0.16, length), (length * math.sin(a) / 2, -7.56, 13.1 + length * math.cos(a) / 2),
              m["pants_navy"], rot=(0, a, 0))
    b.box((4.0, 0.4, 4.3), (0, -7.23, 3), m["wood_dark"])
    for s in (-1, 1):
        b.box((1.48, 0.22, 2.42), (s, -7.44, 3.44), m["win_warm"])
        for x in (2.76, 4.05):
            b.cyl(0.32, 0.29, 5.2, (x * s, -8.65, 3.42), m["stone"])
        for i, mat in enumerate(["dacia_blue", "lada_mustard", "crimson"]):
            b.box((0.62, 0.22, 6.4), (s * 8.85 + (i - 1) * 0.62, -5.98, 6.13), m[mat])
    for i in range(5):
        b.box((10, 0.66, 0.22), (0, -8.19 - i * 0.66, 0.99 - i * 0.22), m["stone"])
    b.box((10.4, 3.2, 0.55), (0, -8.1, 6.28), m["wood_dark"])
    b.box((9.6, 0.32, 2.04), (0, -9, 7.45), m["sign_red"])
    b.sign_panel(8, 1.5, (0, -9.19, 7.45), m["sign_primaria"])
    b.export("town_hall.glb")


def build_town(m):
    house(m, "villa", m["cream"], m["parka_teal"], 2)
    house(m, "cottage", m["lada_mustard"], m["sign_red"], 1)
    garage(m)
    garden(m)
    apple_tree(m)
    town_hall(m)
