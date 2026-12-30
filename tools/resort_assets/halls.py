"""Two civic landmarks with removable fronts, deep reveals and loose furnishings.

Blender -Y faces uphill. The foundation, side walls and rear elevation stay
in place when the facade lifts. Each loose piece has a pivot near its centre.
"""

import math

import bpy

from .geometry import TintedBuilder, export_selection
from .materials import vertex_material


BRASS = "#e7ae4c"
CREAM = "#ffe4ab"
WALNUT = "#683827"
OAK = "#ba7040"
DARK = "#351e21"
TEAL = "#10514f"
INK = "#143548"
RED = "#b92430"
WINE = "#6e1526"
SIDES = (-1, 1)
UPRIGHT = (math.pi / 2, 0, 0)


class Hall:
    def __init__(self, mats, facade, name):
        self.m = dict(mats, paint=vertex_material(name, roughness=0.56))
        self.objects = []
        self.keep(facade)
        self.structure = TintedBuilder("Structure", self.m)
        self.interior = TintedBuilder("Interior", self.m)

    def keep(self, builder, center=(0, 0, 0), yaw=0):
        obj = builder.join()
        obj.name = builder.name
        obj.location = center
        obj.rotation_euler.z = yaw
        self.objects.append(obj)

    def export(self, filename):
        self.keep(self.structure)
        self.keep(self.interior)
        bpy.ops.object.select_all(action="DESELECT")
        for obj in self.objects:
            obj.select_set(True)
        export_selection(filename)


def side_walls(b, half_width, front, back, floor, top, bays):
    """Deep piers, paneled dado, tall windows and a stepped cornice."""
    p = b.paint
    center = (front + back) / 2
    length = back - front
    height = top - floor
    pitch = length / bays
    for side in SIDES:
        x = side * half_width
        b.box((0.55, length, height), (x, center, floor + height / 2), b.m["cream"])
        b.box((0.70, length, 2.0), (x, center, floor + 1), p(WALNUT))
        for z, width, tint in [(floor + 2, 0.92, BRASS), (top - 0.53, 0.81, OAK), (top - 0.12, 0.94, DARK)]:
            b.box((width, length, 0.19), (x, center, z), p(tint))
        for i in range(bays):
            y = front + (i + 0.5) * pitch
            z = (floor + 2.2 + top - 0.7) / 2
            pane = height - 3.8
            b.box((0.62, pitch * 0.68, pane), (x, y, z), p(TEAL))
            b.box((0.65, pitch * 0.57, pane - 0.46), (x, y, z), b.m["win_warm"])
            for dy in (-0.11, 0.11):
                b.box((0.72, 0.09, pane), (x, y + dy * pitch, z), p(WALNUT))
            b.box((0.76, pitch * 0.68, 0.14), (x, y, z + pane * 0.21), p(WALNUT))
            b.box((0.85, pitch * 0.72, 0.17), (x, y, z - pane / 2), p(OAK))
        for i in range(bays + 1):
            y = front + i * pitch
            b.box((0.80, 0.55, height), (x, y, floor + height / 2), p(WALNUT))
            for z in (floor + 0.32, top - 0.33):
                b.box((1.04, 0.82, 0.65), (x, y, z), p(OAK))
                b.box((1.08, 0.85, 0.08), (x, y, z + 0.18), p(BRASS))


def mountain_panel(b, y, z, width):
    """A marquetry panel of three peaks. The snow caps are separate inlays."""
    p = b.paint
    for i, (offset, h, color) in enumerate([(-0.25, 0.18, "#34818b"), (0.25, 0.20, "#56a2a3"), (0, 0.25, "#18717a")]):
        x, w, h = offset * width, 0.25 * width, h * width
        b.prism_y([(-w, 0), (w, 0), (0, h)], 0.055, (x, y - 0.12 * i, z), p(color))
        cap = [(-0.45 * w, 0.55 * h), (-0.12 * w, 0.63 * h), (0.02 * w, 0.49 * h),
               (0.22 * w, 0.71 * h), (0.4 * w, 0.6 * h), (0, h)]
        b.prism_y(cap, 0.04, (x, y - 0.12 * i - 0.056, z), p("#fff5d5"))


def congress_stage(b):
    p = b.paint
    b.box((27.6, 6.7, 1.1), (0, 8.65, 2.99), p(WALNUT))
    b.box((27.8, 6.85, 0.17), (0, 8.65, 3.60), p(OAK))
    b.box((27.8, 0.12, 0.12), (0, 5.18, 3.47), p(BRASS))
    for i in range(4):
        b.box((5.4, 0.54, 0.29), (0, 3.48 + i * 0.51, 2.665 + i * 0.29), p(RED))
    # Pleated theatre drapes run from the proscenium to the stage.
    b.box((29.4, 0.38, 9.5), (0, 11.74, 8.37), p(WINE))
    for side in SIDES:
        for i in range(10):
            x = side * (7.5 + 0.73 * i)
            b.cyl(0.55, 0.42, 9.26, (x, 11.18, 8.30), p(RED if i % 2 else "#941329"), segs=8)
        b.box((1.08, 3.3, 10.1), (side * 14.45, 10.45, 7.6), p(WALNUT))
        b.box((0.56, 0.19, 9.4), (side * 14.45, 8.70, 7.9), p(BRASS))
        for i, tint in enumerate(("#2357a2", "#ffcb35", "#cd2625")):
            b.box((0.82, 0.26, 6.6), (side * 10.6 + (i - 1) * 0.82, 10.34, 9.10), p(tint))
        b.box((2.64, 0.40, 0.17), (side * 10.6, 10.34, 5.8), p(BRASS))
    b.box((29.9, 3.5, 0.57), (0, 10.54, 13.04), p(WALNUT))
    b.box((29.9, 0.21, 0.14), (0, 8.71, 12.89), p(BRASS))
    b.box((15.0, 0.36, 8.26), (0, 10.92, 8.30), p(BRASS))
    b.box((14.61, 0.15, 7.90), (0, 10.66, 8.30), p(INK))
    b.cyl(1.48, 1.48, 0.09, (1.94, 10.51, 7.39), p("#f99c36"), rot=UPRIGHT, segs=24)
    mountain_panel(b, 10.38, 4.65, 14.45)
    b.lettering("1984", (0, 10.49, 10.38), 8.4, 2.87, CREAM)
    for x in (-5.85, -4.1, 4.1, 5.85):
        b.box((0.88, 0.14, 0.88), (x, 10.49, 10.38), p(BRASS), rot=(0, math.pi / 4, 0))
    for x in range(-12, 13, 3):
        b.cyl(0.25, 0.36, 0.45, (x, 9.10, 12.55), p(DARK), segs=8)
        b.cyl(0.23, 0.23, 0.10, (x, 9.10, 12.3), b.m["win_warm"], segs=8)
    # Lectern with microphones and a brass crest.
    b.box((2.25, 1.22, 0.18), (0, 6.54, 3.78), p(DARK))
    b.box((1.85, 1.00, 1.52), (0, 6.54, 4.62), p(WALNUT))
    b.box((2.24, 1.30, 0.20), (0, 6.54, 5.44), p(OAK))
    b.box((0.76, 0.10, 0.76), (0, 6, 4.72), p(BRASS), rot=(0, math.pi / 4, 0))
    for side in SIDES:
        b.cyl(0.04, 0.04, 0.65, (side * 0.54, 6.49, 5.81), p(DARK), segs=6)
        b.sphere(0.13, (side * 0.54, 6.49, 6.15), p(DARK), segs=7, rings=5)
        # Ski trophies on enamel plinths to either side of the speaker.
        x = side * 8.44
        b.box((1.94, 1.77, 1.21), (x, 7.64, 4.29), p(TEAL))
        b.box((2.12, 1.95, 0.16), (x, 7.64, 4.94), p(BRASS))
        b.box((1.24, 0.12, 0.48), (x, 6.73, 4.31), p(CREAM))
        b.cyl(0.65, 0.19, 0.38, (x, 7.64, 5.19), b.m["gold"], segs=8)
        b.cyl(0.16, 0.16, 0.56, (x, 7.64, 5.6), b.m["gold"], segs=8)
        b.cyl(0.25, 0.90, 1.10, (x, 7.64, 6.35), b.m["gold"], segs=10)
        for handle in SIDES:
            b.box((0.79, 0.13, 0.15), (x + handle * 0.88, 7.64, 6.77), p(BRASS))
            b.box((0.16, 0.13, 1.26), (x + handle * 0.83, 7.64, 6.27), p(BRASS),
                  rot=(0, handle * 0.63, 0))
        for i in range(7):
            x = side * (2.12 + i * 1.59)
            b.cyl(0.36, 0.36, 0.11, (x, 5.53, 3.75), b.m["win_warm"], segs=8)


def seat(b, x=0, y=0, z=0):
    """An upholstered folding seat facing the rostrum."""
    p = b.paint
    b.box((1.42, 1.01, 0.17), (x, y, z + 0.09), p(DARK))
    b.box((0.60, 0.52, 0.58), (x, y, z + 0.37), p(WALNUT))
    b.box((1.54, 1.16, 0.30), (x, y, z + 0.73), p(RED), bevel=0.095, segs=1)
    b.box((1.56, 0.31, 1.14), (x, y - 0.51, z + 1.20), p("#9b1d30"), bevel=0.12, segs=1)
    b.box((1.28, 0.11, 0.32), (x, y - 0.66, z + 1.53), p("#df4937"))
    for side in SIDES:
        b.box((0.10, 0.84, 0.92), (x + side * 0.82, y, z + 0.56), p(DARK))
        b.box((0.18, 1.12, 0.14), (x + side * 0.82, y, z + 1.08), p(OAK))


def congress(m, facade):
    hall = Hall(m, facade, "CongressPaint")
    b = hall.structure
    b.box((36, 26, 2.4), (0, 1, 1.2), m["concrete_dark"], bevel=0.10, segs=1)
    b.box((4.15, 4.12, 0.065), (0, -9.98, 2.43), b.paint(WINE))
    for i in range(5):
        y, z = -12.47 - i * 0.9, 2.12 - i * 0.47
        b.box((28 - i * 1.2, 1.1, 0.50), (0, y, z), m["concrete"], bevel=0.04, segs=1)
        b.box((4.15, 1.14, 0.52), (0, y, z + 0.025), b.paint(WINE))
        for side in SIDES:
            b.box((0.13, 1.17, 0.53), (side * 1.88, y, z + 0.035), b.paint(BRASS))
    for side in SIDES:
        b.box((0.13, 4.12, 0.07), (side * 1.88, -9.98, 2.44), b.paint(BRASS))
    b.box((32, 0.65, 11.2), (0, 12.2, 8.0), m["concrete"])
    b.box((28, 0.55, 7.6), (0, 12.62, 6.8), m["win_dim"])
    side_walls(b, 15.72, -8.13, 12.32, 2.4, 13.6, 5)
    b = hall.interior
    for i in range(16):
        b.box((31, 1.30, 0.12), (0, -7.33 + i * 1.30, 2.46), b.paint(("#bb7842", "#e0a163")[i % 2]))
    b.box((4.15, 11.74, 0.055), (0, -2.13, 2.55), b.paint(WINE))
    for side in SIDES:
        for dx in (1.67, 1.93):
            b.box((0.084, 11.7, 0.027), (dx * side, -2.13, 2.59), b.paint(BRASS))
        for row in range(3):
            y = 1.61 - 3.12 * row
            x = side * 8.32
            h = 0.16 + row * 0.38
            b.box((11.66, 3.10, h), (x, y, 2.52 + h / 2), b.paint(WALNUT))
            b.box((11.72, 3.08, 0.10), (x, y, 2.55 + h), b.paint("#205662"))
            b.box((11.72, 0.13, 0.12), (x, y - 1.54, 2.53 + h), b.paint(BRASS))
            for column in range(5):
                sx = x + (column - 2) * 2.24
                if row == 2:
                    chair = TintedBuilder("CongressSeat", hall.m)
                    seat(chair, z=-0.87)
                    hall.keep(chair, (sx, y, 3.47 + h))
                else:
                    seat(b, sx, y, 2.60 + h)
    congress_stage(b)
    hall.export("palace_finale.glb")


def clock_tower(b):
    # The clock rises from the back of the registry and stays above the roofline.
    m, p = b.m, b.paint
    b.box((6.4, 3.65, 10.36), (0, 3.96, 14.4), m["stone"])
    b.box((5.65, 0.21, 9.40), (0, 2.08, 14.62), m["cream"])
    for z in (13.4, 19.46):
        b.box((6.85, 4.18, 0.39), (0, 3.96, z), m["sign_red"])
        b.box((7.03, 4.39, 0.14), (0, 3.96, z + 0.22), m["snow"])
    b.cyl(5.18, 0.12, 5.86, (0, 3.96, 22.52), m["parka_teal"], segs=4, rot=(0, 0, math.pi / 4))
    b.sphere(0.45, (0, 3.96, 25.55), m["gold"], 10, 7)
    for r, y, mat in [(2.50, 1.86, "gold"), (2.20, 1.71, "win_warm")]:
        b.cyl(r, r, 0.23, (0, y, 16.52), m[mat], segs=36, rot=UPRIGHT)
    for i in range(12):
        a = i * math.pi / 6
        b.box((0.13, 0.12, 0.37), (1.84 * math.sin(a), 1.56, 16.52 + 1.84 * math.cos(a)),
              p(INK), rot=(0, a, 0))
    for a, length in [(0.92, 1.74), (-1.1, 1.18)]:
        b.box((0.22, 0.16, length), (length * math.sin(a) / 2, 1.51, 16.52 + length * math.cos(a) / 2),
              p(INK), rot=(0, a, 0))
    b.cyl(0.17, 0.17, 0.17, (0, 1.43, 16.52), p(RED), rot=UPRIGHT, segs=10)
    # A bronze snowflake in the stone panel below the clock.
    b.cyl(1.48, 1.48, 0.16, (0, 1.93, 11.52), p(BRASS), rot=UPRIGHT, segs=16)
    b.cyl(1.32, 1.32, 0.12, (0, 1.81, 11.52), p(TEAL), rot=UPRIGHT, segs=16)
    for i in range(3):
        b.box((0.17, 0.11, 2.14), (0, 1.71, 11.52), p(CREAM), rot=(0, i * math.pi / 3, 0))
    for side in SIDES:
        b.box((1.3, 0.16, 0.21), (side * 2.1, 1.93, 11.52), p(BRASS))


def registry(b):
    p = b.paint
    # Teal and ivory terrazzo with a brass compass rose on the central axis.
    b.box((23.35, 10.25, 0.08), (0, -0.07, 1.36), p("#e5d6b7"))
    for i in range(14):
        for j in range(6):
            if (i + j) % 2:
                b.box((1.58, 1.56, 0.025), ((i - 6.5) * 1.59, (j - 2.5) * 1.57, 1.41), p("#b8aa94"))
    for side in SIDES:
        b.box((0.38, 9.98, 0.04), (side * 10.84, 0, 1.43), p(TEAL))
        b.box((22.04, 0.31, 0.04), (0, side * 4.79, 1.44), p(TEAL))
        b.box((0.14, 9.6, 0.05), (side * 2.57, 0, 1.44), p(WALNUT))
    for i, (radius, color) in enumerate([(2.28, TEAL), (2.06, BRASS), (1.91, INK)]):
        b.cyl(radius, radius, 0.04, (0, -1.34, 1.45 + i * 0.025), p(color), segs=32)
    for i in range(4):
        a = i * math.pi / 4
        b.box((0.23, 3.38 if i % 2 else 3.76, 0.026), (0, -1.34, 1.53), p(CREAM), rot=(0, 0, a))
    b.cyl(0.84, 0.84, 0.05, (0, -1.34, 1.57), p(RED), segs=16)
    b.box((0.66, 0.66, 0.04), (0, -1.34, 1.61), p(BRASS), rot=(0, 0, math.pi / 4))
    # Central arch, carved doors and a painted lintel below the clock.
    b.box((6.38, 1.36, 8.19), (0, 4.27, 5.46), p(WALNUT))
    b.box((6.70, 1.88, 0.32), (0, 4.1, 9.41), p(BRASS))
    b.box((5.86, 0.22, 7.57), (0, 3.48, 5.41), p(TEAL))
    b.box((5.57, 0.16, 1.65), (0, 3.30, 7.80), p(INK))
    b.lettering("PRIMĂRIA", (0, 3.19, 7.8), 5.16, 1.13, CREAM)
    mountain_panel(b, 3.27, 5.30, 5.14)
    for side in SIDES:
        x = side * 0.95
        b.box((1.83, 0.36, 3.72), (x, 3.31, 3.30), p(OAK))
        b.box((1.51, 0.13, 1.65), (x, 3.06, 4.0), b.m["win_warm"])
        for dx in (-0.25, 0.25):
            b.box((0.08, 0.11, 1.64), (x + dx, 2.95, 4.0), p(DARK))
        b.box((1.49, 0.09, 1.15), (x, 3.08, 2.25), p(WALNUT))
        b.box((0.12, 0.22, 0.75), (side * 0.21, 3, 2.85), p(BRASS))
        b.cyl(0.31, 0.31, 7.7, (side * 2.78, 3.13, 5.36), b.m["cream"], segs=10)
        for z in (1.82, 8.98):
            b.box((0.89, 0.88, 0.62), (side * 2.78, 3.13, z), p(BRASS))
    # Brass grille, numbered service windows and filing cabinets on both sides.
    for side in SIDES:
        x = side * 7.15
        b.box((7.86, 0.3, 7.55), (x, 4.77, 5.25), p("#80715d"))
        for z in (2.04, 5.76, 9):
            b.box((8.40, 0.56, 0.25), (x, 4.62, z), p(WALNUT))
        for i in range(5):
            dx = x + (i - 2) * 1.47
            b.box((1.39, 1.00, 3.98), (dx, 4.28, 3.45), p(TEAL))
            for j in range(4):
                z = 2.04 + j * 0.95
                b.box((1.28, 0.09, 0.85), (dx, 3.72, z), p("#337772"))
                b.box((0.58, 0.11, 0.23), (dx, 3.62, z + 0.06), p(CREAM))
                b.box((0.51, 0.14, 0.10), (dx, 3.56, z - 0.19), p(BRASS))
            b.box((1.11, 0.16, 2.1), (dx, 4.49, 7.39), b.m["win_warm"])
            b.box((0.08, 0.16, 2.1), (dx, 4.35, 7.39), p(DARK))
            b.box((1.11, 0.16, 0.10), (dx, 4.35, 7.70), p(DARK))
        b.box((7.72, 1.55, 1.46), (x, 1.54, 2.20), p(WALNUT))
        b.box((7.94, 1.73, 0.21), (x, 1.54, 3.00), p(OAK))
        b.box((7.99, 1.80, 0.09), (x, 1.54, 3.12), p("#225752"))
        for i in range(3):
            dx = x + (i - 1) * 2.43
            b.box((0.16, 0.17, 2.72), (dx, 2.14, 4.46), p(BRASS))
            b.box((2.13, 0.13, 1.03), (dx, 0.75, 2.19), p(OAK))
            b.box((1.93, 0.10, 0.86), (dx, 0.64, 2.19), p(WALNUT))
        b.box((5.04, 0.35, 0.26), (x, 2.14, 5.76), p(BRASS))
        for i in range(2):
            dx = x + (i - 0.5) * 2.43
            n = (1 if side == -1 else 3) + i
            b.box((1.47, 0.25, 1.13), (dx, 1.98, 5.40), p(RED))
            b.lettering(str(n), (dx, 1.82, 5.40), 1.05, 0.84, CREAM)
            for k, color in enumerate([CREAM, RED, "#fff6ce"]):
                b.box((1.0, 0.69, 0.09), (dx - 0.16, 1.22, 3.21 + k * 0.085),
                      p(color), rot=(0, 0, 0.117 * (k - 1)))
        # Green glass banker lamps.
        for dx in (x - 3.05, x + 3.05):
            b.cyl(0.31, 0.31, 0.10, (dx, 1.40, 3.21), p(BRASS), segs=10)
            b.cyl(0.06, 0.06, 0.78, (dx, 1.40, 3.60), p(BRASS), segs=7)
            b.sphere(0.41, (dx, 1.40, 3.99), p("#009268"), 10, 6, scale=(1.34, 0.64, 0.71))
            b.box((0.84, 0.35, 0.07), (dx, 1.33, 3.80), b.m["win_warm"])


def waiting_bench(b):
    p = b.paint
    b.box((2.27, 0.90, 0.19), (0, 0, -0.16), p(WALNUT))
    b.box((2.18, 0.92, 0.25), (0, 0, 0.05), p(RED), bevel=0.075, segs=1)
    b.box((2.27, 0.25, 0.83), (0, -0.46, 0.41), p(WINE), bevel=0.07, segs=1)
    b.box((2.31, 0.29, 0.105), (0, -0.46, 0.83), p(BRASS))
    for side in SIDES:
        b.box((0.14, 0.88, 0.83), (side * 1.0, 0, -0.21), p(DARK))
        b.box((0.19, 1.05, 0.13), (side * 1.0, 0, 0.24), p(OAK))


def palm(b):
    p = b.paint
    b.cyl(0.39, 0.56, 0.83, (0, 0, -0.68), p("#bd5233"), segs=10)
    b.cyl(0.61, 0.61, 0.19, (0, 0, -0.30), p("#ee9253"), segs=10)
    b.cyl(0.14, 0.08, 0.92, (0, 0, 0.14), p(WALNUT), segs=8)
    for i in range(9):
        a = i * math.tau / 9
        b.sphere(0.52, (0.46 * math.cos(a), 0.46 * math.sin(a), 0.47 + i % 3 * 0.20),
                 p(["#21845d", "#75ad55", "#085044"][i % 3]), 6, 4,
                 scale=(1.19, 0.42, 0.24), rot=(0, -0.61 + i % 3 * 0.3, a))


def town_hall(m, facade):
    hall = Hall(m, facade, "RegistryPaint")
    b = hall.structure
    b.box((24.4, 11.6, 1.4), (0, 0, 0.62), m["stone"])
    b.box((10, 3.1, 1.32), (0, -6.68, 0.66), m["stone"])
    for i in range(5):
        b.box((10, 0.70, 0.27), (0, -8.49 - i * 0.66, 1.18 - i * 0.26), m["stone"])
    b.box((24, 0.50, 8.53), (0, 5.25, 5.54), m["cream"])
    side_walls(b, 11.71, -5.05, 5.20, 1.32, 9.7, 3)
    clock_tower(b)
    registry(hall.interior)
    for side in SIDES:
        for i in range(3):
            bench = TintedBuilder("WaitingBench", hall.m)
            waiting_bench(bench)
            hall.keep(bench, (side * (4.38 + i * 2.46), -3.34, 2.05))
        plant = TintedBuilder("Palm", hall.m)
        palm(plant)
        hall.keep(plant, (side * 9.78, -0.98, 2.52))
    hall.export("town_hall.glb")
