"""Twenty tourist hosts and their four empty signs in one GLB.

The file has one scene for each model. All scenes share the same materials and textures,
because each material takes six slots in the D3D12 sampler heap. A vertex colour tints
the shared walls and wood.

Every building has an empty object named "Sign" at the bottom centre of its sign panel.
The game puts the shared sign there and writes the name and the stars on the panel.
"""

import json
import math
import os

import bpy

from . import MODELS_DIR
from .geometry import AssetBuilder, reset_objects
from .materials import vertex_material
from .town import gable

KINDS = ("hotel", "hostel", "motel", "pensiune")
LEVELS = range(1, 6)
WHITE = "#ffffff"


def rgba(code):
    return [int(code[i : i + 2], 16) / 255 for i in (1, 3, 5)] + [1.0]


class HostBuilder(AssetBuilder):
    """A material can be a pair with an sRGB tint, for example (wood, "#c0a080")."""

    def __init__(self, name, m):
        super().__init__(name)
        self.m = m
        self.sign = None

    def _finish_bm(self, bm, mat, *args, **kwargs):
        mat, tint = mat if isinstance(mat, tuple) else (mat, WHITE)
        obj = super()._finish_bm(bm, mat, *args, **kwargs)
        colors = obj.data.color_attributes.new(name="Tint", type="BYTE_COLOR", domain="CORNER")
        colors.data.foreach_set("color_srgb", rgba(tint) * len(obj.data.loops))
        return obj

    def bare(self, tint):
        return self.m["concrete"], tint

    def wood(self, tint=WHITE):
        return self.m["wood"], tint

    def paint(self, tint):
        return self.m["paint"], tint

    def scene(self):
        """Join the parts and move them to a scene that carries the model name."""
        bpy.ops.object.select_all(action="DESELECT")
        for obj in self.objs:
            obj.select_set(True)
        body = self.objs[0]
        bpy.context.view_layer.objects.active = body
        bpy.ops.object.join()
        body.name = self.name
        scene = bpy.data.scenes.new(self.name)
        source = bpy.context.scene.collection
        source.objects.unlink(body)
        scene.collection.objects.link(body)
        if self.sign:
            loc, rot = self.sign
            anchor = bpy.data.objects.new("Sign", None)
            anchor.location, anchor.rotation_euler = loc, rot
            scene.collection.objects.link(anchor)
        return scene

    # Shared details

    def window(self, x, y, z, size, trim, state="lit", snow=True):
        """A window in a wall that faces -Y."""
        w, h = size
        glass = self.m["win_warm"] if state == "lit" else self.m["win_dim"]
        self.box((w + 0.26, 0.12, h + 0.26), (x, y, z), trim)
        self.box((w, 0.08, h), (x, y - 0.05, z), glass)
        if state == "board":
            for angle, dz in ((0.35, 0.12), (-0.22, -0.2)):
                self.box((w + 0.42, 0.07, 0.26), (x, y - 0.13, z + dz), self.wood("#cbb394"), rot=(0, angle, 0))
        else:
            self.box((0.07, 0.08, h), (x, y - 0.08, z), trim)
        if snow:
            self.box((w + 0.4, 0.26, 0.12), (x, y - 0.1, z - h / 2 - 0.16), self.m["snow"])

    def door(self, x, y, colour, width=1.1, base=0.0):
        self.box((width + 0.3, 0.16, 2.5), (x, y, base + 1.25), self.paint("#4a4038"))
        self.box((width, 0.12, 2.25), (x, y - 0.07, base + 1.13), self.paint(colour))
        self.box((width * 0.6, 0.06, 0.6), (x, y - 0.13, base + 1.75), self.m["win_warm"])
        self.box((width + 0.7, 0.6, 0.18), (x, y - 0.32, base + 0.08), self.m["stone"])

    def flat_roof(self, x, y, z, w, d, trim, snow=0.3):
        self.box((w + 0.5, d + 0.5, 0.34), (x, y, z + 0.14), trim)
        self.box((w + 0.32, d + 0.32, snow), (x, y, z + 0.28 + snow / 2), self.m["snow"], bevel=0.1, segs=1)

    def icicles(self, x, y, z, width, count):
        for i in range(count):
            length = 0.32 + 0.34 * ((i * 5) % 7) / 6
            u = x + width * ((i + 0.5) / count - 0.5)
            self.cyl(0.0, 0.075, length, (u, y, z - length / 2), self.paint("#dcecf6"), segs=4)

    def balcony(self, x, y, z, width, colour, depth=1.1, solid=True, rail=None):
        self.box((width, depth, 0.16), (x, y - depth / 2, z), self.wood("#b99b7c") if not solid else self.paint("#d5d1c8"))
        front = y - depth
        if solid:
            self.box((width, 0.1, 0.8), (x, front, z + 0.48), self.paint(colour))
        else:
            for i in range(round(width / 0.42) + 1):
                u = x - width / 2 + 0.06 + i * (width - 0.12) / round(width / 0.42)
                self.box((0.15, 0.08, 0.76), (u, front, z + 0.46), self.wood(colour))
        for side in (-1, 1):
            self.box((0.08, depth, 0.8), (x + side * (width / 2 - 0.04), y - depth / 2, z + 0.48),
                     self.paint(colour) if solid else self.wood(colour))
        self.box((width + 0.1, 0.18, 0.1), (x, front, z + 0.92), rail or self.m["snow"])

    def posts(self, xs, y, top, colour, radius=0.11, base=0.0):
        for x in xs:
            self.box((radius * 2, radius * 2, top - base), (x, y, (top + base) / 2), self.wood(colour))

    def crack(self, x, y, z, size=1.0):
        for i, (dx, angle, length) in enumerate(((0, 0.5, 0.9), (0.12, -0.6, 0.8), (-0.02, 0.35, 1.0), (0.12, -0.7, 0.6))):
            self.box((0.07 * size, 0.04, length * size), (x + dx * size, y, z - i * 0.66 * size),
                     self.paint("#2b2724"), rot=(0, angle, 0))

    def bricks(self, x, y, z, w, h):
        """Bare brick where the plaster has fallen off."""
        self.box((w, 0.06, h), (x, y, z), self.paint("#8d4a36"))
        self.box((w * 0.62, 0.07, h * 1.34), (x + w * 0.1, y, z), self.paint("#7f4130"))
        for i in range(1, 4):
            self.box((w, 0.08, 0.035), (x, y, z - h / 2 + h * i / 4), self.paint("#b9ab9a"))

    def chimney(self, x, y, z, height, lean=0.0, wall=None):
        self.box((0.8, 0.8, height), (x, y, z + height / 2), wall or self.m["stone"], rot=(0, lean, 0))
        self.box((1.0, 1.0, 0.2), (x + math.sin(lean) * height / 2, y, z + height), self.m["snow"], rot=(0, lean, 0))

    def gable_roof(self, width, depth, eaves, rise, wall):
        roof = {"wood_dark": self.wood("#8d6d55"), "snow": self.m["snow"]}
        gable(self, roof, width, depth, eaves, rise, wall)


def block(b, size, floors, bays, wall, trim, state, x=0.0, y=0.0, window=(1.25, 1.45), step=2.8, first=None):
    """A rendered box with a grid of windows. Return the height of its roof."""
    w, d = size
    top = floors * step + 0.55
    b.box((w + 0.24, d + 0.24, 0.9), (x, y, 0.4), b.m["stone"])
    b.box((w, d, top - 0.4), (x, y, top / 2 + 0.2), wall)
    pitch = w / bays
    for floor in range(first if first is not None else 0, floors):
        for bay in range(bays):
            u = x + (bay - (bays - 1) / 2) * pitch
            if floor == 0 and abs(u - x) < 0.9:
                continue
            b.window(u, y - d / 2 - 0.02, floor * step + 2.05, window, trim, state(floor, bay))
    for floor in range(floors):
        for side in (-1, 1):
            for v in (-d / 4, d / 4):
                lit = state(floor, bays + side + (v > 0)) == "lit"
                b.box((0.1, 1.1, 1.3), (x + side * w / 2, y + v, floor * step + 2.05), trim)
                b.box((0.16, 0.86, 1.06), (x + side * w / 2, y + v, floor * step + 2.05),
                      b.m["win_warm"] if lit else b.m["win_dim"])
    return top


# Hotels: concrete towers, from a condemned block to a palace.

def hotel_1(b):
    plan = {(0, 0): "board", (0, 3): "dark", (1, 1): "lit", (1, 2): "board", (2, 3): "board", (2, 0): "dark"}
    trim = b.paint("#6d6a62")
    top = block(b, (10, 6.6), 3, 4, b.bare("#ffffff"), trim, lambda f, i: plan.get((f, i), "dark"))
    front = -3.32
    b.bricks(-3.7, front, 3.65, 1.5, 0.9)
    b.bricks(2.5, front, 6.75, 1.9, 0.7)
    b.crack(1.35, front, 7.7, 1.2)
    b.crack(-1.3, front, 4.7, 0.9)
    b.flat_roof(0, 0, top, 10, 6.6, b.paint("#7d7a72"), snow=0.5)
    b.icicles(1.6, -3.5, top, 6.2, 11)
    b.door(0, front, "#5e4a3a")
    b.box((2.6, 1.5, 0.14), (0.1, -4.0, 2.85), b.paint("#8b877d"), rot=(0, 0.13, 0))
    b.posts([1.2], -4.55, 2.68, "#a98f74", 0.08)
    b.cyl(0.08, 0.08, 6.6, (4.8, front - 0.1, 5.4), b.m["steel"], segs=6, rot=(0, 0.05, 0))
    b.box((0.22, 0.1, 4.4), (5.25, -1.2, 2.0), b.wood("#b69a7a"), rot=(0, -0.24, 0))
    b.cyl(0.04, 0.04, 2.6, (-3.6, 0.8, top + 1.5), b.m["steel"], segs=5, rot=(0, 0.3, 0))
    b.box((1.4, 0.05, 0.05), (-3.3, 0.8, top + 2.4), b.m["steel"], rot=(0, 0.3, 0))
    b.sign = ((-0.6, -3.4, top + 1.15), (0, 0.075, 0))


def hotel_2(b):
    trim = b.paint("#8f7c5c")
    state = lambda f, i: "lit" if (f * 3 + i * 2) % 5 < 2 else "dark"
    top = block(b, (11.6, 7.0), 4, 5, b.paint("#dcc89c"), trim, state)
    b.flat_roof(0, 0, top, 11.6, 7.0, b.paint("#9c8f78"))
    rails = ("#8a5a3c", "#6f7f86", "#9a6a44", "#7d6f5c")
    for floor in range(1, 4):
        for bay in (0, 2, 4):
            if (floor, bay) != (2, 4):
                b.balcony((bay - 2) * 2.32, -3.5, floor * 2.8 + 0.95, 1.95, rails[(floor + bay) % 4], depth=0.85)
    for i, colour in enumerate(("#c8413a", "#e8e2d2", "#3f6d94", "#d9a83a")):
        b.box((0.36, 0.05, 0.6), (-0.72 + i * 0.46, -4.42, 7.0 - 0.07 * (i % 2)), b.paint(colour))
    b.bricks(4.6, -3.53, 1.6, 0.8, 0.6)
    b.door(0, -3.52, "#7a3b2e", width=1.5)
    b.box((3.4, 1.7, 0.22), (0, -4.3, 2.95), b.paint("#bdb49f"))
    b.box((3.3, 1.6, 0.2), (0, -4.3, 3.14), b.m["snow"], bevel=0.06, segs=1)
    b.posts([-1.5, 1.5], -4.95, 2.85, "#8a7a68", 0.07)
    b.box((2.4, 2.4, 1.7), (3.6, 1.4, top + 1.0), b.paint("#bfb294"))
    b.box((2.6, 2.6, 0.24), (3.6, 1.4, top + 1.95), b.m["snow"])
    b.sign = ((0, -3.6, top + 0.75), (0, 0, 0))


def hotel_3(b):
    white, blue = b.paint("#e9e7de"), "#2f5f8f"
    state = lambda f, i: "lit" if (f + i * 2) % 3 else "dark"
    top = block(b, (13.4, 7.4), 5, 5, b.paint("#a9bfca"), white, state, window=(1.7, 1.6))
    b.flat_roof(0, 0, top, 13.4, 7.4, b.paint("#8fa0aa"))
    for floor in range(1, 5):
        z = floor * 2.8 + 0.95
        b.balcony(0, -3.7, z, 13.4, blue if floor % 2 else "#cf9a2e", depth=0.95)
        for i in range(1, 5):
            b.box((0.12, 0.95, 1.9), (-6.7 + i * 2.68, -4.18, z + 0.95), white)
    b.door(0, -3.72, "#2f5f8f", width=1.9)
    b.box((5.2, 2.0, 0.3), (0, -4.6, 3.05), b.paint("#eceae2"))
    b.box((5.1, 1.9, 0.22), (0, -4.6, 3.3), b.m["snow"], bevel=0.06, segs=1)
    b.posts([-2.3, 2.3], -5.35, 2.95, "#d8d2c4", 0.13)
    for x in (-5.4, 5.4):
        b.box((1.7, 0.7, 0.6), (x, -4.3, 0.3), b.m["stone"])
        b.sphere(0.55, (x, -4.3, 0.8), b.m["snow"], 8, 5, scale=(1.4, 0.7, 0.7))
    b.sign = ((0, -3.7, top + 0.75), (0, 0, 0))


def hotel_4(b):
    white = b.paint("#efe9dc")
    state = lambda f, i: "dark" if (f * 2 + i) % 7 == 3 else "lit"
    top = block(b, (10.6, 7.6), 4, 4, b.paint("#cfa777"), white, state, x=-2.1, window=(1.7, 1.7), first=1)
    b.flat_roof(-2.1, 0, top, 10.6, 7.6, b.wood("#8a6a50"))
    tower = 6 * 2.8 + 1.4
    b.box((4.4, 8.2, tower), (5.3, -0.1, tower / 2), b.m["stone"])
    b.flat_roof(5.3, -0.1, tower, 4.4, 8.2, b.wood("#8a6a50"))
    b.box((2.1, 0.16, tower - 4.6), (5.3, -4.22, tower / 2 + 1.5), b.m["win_warm"])
    for i in range(7):
        b.box((2.3, 0.22, 0.14), (5.3, -4.26, 3.8 + i * 2.05), white)
    for x in (4.2, 5.3, 6.4):
        b.box((0.14, 0.4, tower - 4.2), (x, -4.3, tower / 2 + 1.5), b.wood("#c79f74"))
    b.box((9.8, 0.14, 2.3), (-2.1, -3.82, 1.75), b.m["win_warm"])
    for i in range(8):
        b.box((0.2, 0.3, 2.6), (-7.0 + i * 1.4, -3.88, 1.75), b.wood("#c79f74"))
    for floor in range(1, 4):
        b.balcony(-2.1, -3.8, floor * 2.8 + 0.95, 10.4, "#b98d63", depth=1.05, solid=False)
    b.box((6.6, 2.2, 0.34), (2.2, -4.8, 3.2), b.wood("#8a6a50"))
    b.box((6.5, 2.1, 0.22), (2.2, -4.8, 3.46), b.m["snow"], bevel=0.06, segs=1)
    b.posts([-0.8, 2.0, 5.2], -5.6, 3.05, "#c79f74", 0.16)
    b.door(2.2, -3.9, "#6a2a24", width=2.2)
    b.sign = ((-2.1, -3.8, top + 0.8), (0, 0, 0))


def hotel_5(b):
    cream, gold, copper = b.paint("#f3ead2"), b.paint("#d8a83c"), b.paint("#4f8f7c")
    lit = lambda f, i: "lit"
    for side in (-1, 1):
        x = side * 5.75
        top = block(b, (5.8, 7.8), 4, 3, b.paint("#e2b877"), cream, lit, x=x, window=(1.1, 1.75))
        b.box((6.1, 8.2, 0.4), (x, 0, top + 0.1), gold)
        b.prism_y([(-2.95, top + 0.3), (2.95, top + 0.3), (2.0, top + 2.3), (-2.0, top + 2.3)], 7.9, (x, 0, 0), copper)
        b.box((4.3, 7.7, 0.34), (x, 0, top + 2.42), b.m["snow"], bevel=0.1, segs=1)
        for u in (-1.2, 1.2):
            b.box((1.1, 0.5, 1.2), (x + u, -4.0, top + 1.1), cream)
            b.box((0.7, 0.1, 0.8), (x + u, -4.27, top + 1.1), b.m["win_warm"])
        for floor in (1, 2, 3):
            b.balcony(x, -3.9, floor * 2.8 + 0.95, 5.0, "#d8a83c", depth=0.7)
    top = block(b, (6.0, 9.2), 5, 3, b.paint("#ecca92"), cream, lit, window=(1.2, 1.8), first=1)
    b.box((6.5, 9.7, 0.5), (0, 0, top + 0.1), gold)
    b.cyl(4.3, 1.9, 3.4, (0, 0, top + 2.0), copper, segs=4, rot=(0, 0, math.pi / 4), smooth=False)
    b.box((2.9, 2.9, 0.36), (0, 0, top + 3.8), b.m["snow"], bevel=0.12, segs=1)
    b.sphere(0.5, (0, 0, top + 4.4), gold, 10, 6)
    b.cyl(0.07, 0.03, 2.2, (0, 0, top + 5.6), gold, segs=6)
    b.box((1.3, 0.07, 0.75), (0.72, 0, top + 6.2), b.paint("#b3222a"))
    b.box((7.4, 2.1, 0.5), (0, -5.5, 4.0), b.paint("#ecca92"))
    b.box((7.6, 2.3, 0.16), (0, -5.5, 4.32), gold)
    for x in (-3.3, -1.5, 1.5, 3.3):
        b.cyl(0.24, 0.2, 3.6, (x, -6.25, 2.0), cream, segs=10)
        b.box((0.66, 0.66, 0.24), (x, -6.25, 0.2), gold)
    b.door(0, -4.62, "#7a1f22", width=2.0, base=0.3)
    b.box((1.9, 2.8, 0.07), (0, -6.0, 0.36), b.paint("#a81e2c"))
    for i in range(3):
        b.box((4.2, 0.45, 0.16), (0, -6.6 - i * 0.4, 0.26 - i * 0.12), b.m["stone"])
    for side in (-1, 1):
        b.sphere(0.6, (side * 4.7, -4.9, 1.0), b.paint("#2f5b41"), 8, 6, scale=(1, 1, 1.4))
        b.box((0.9, 0.9, 0.7), (side * 4.7, -4.9, 0.35), gold)
    b.sign = ((0, -6.5, 4.55), (0, 0, 0))


# Hostels: shared rooms, from stacked containers to a painted design block.

def container(b, x, y, z, length, colour, state):
    b.box((length, 2.5, 2.5), (x, y, z + 1.25), b.paint(colour))
    ribs = int(length / 0.62)
    for i in range(ribs):
        b.box((0.16, 2.62, 2.2), (x - length / 2 + 0.4 + i * (length - 0.8) / (ribs - 1), y, z + 1.25), b.paint(colour))
    for i, u in enumerate((-length * 0.3, length * 0.3)):
        b.window(x + u, y - 1.33, z + 1.45, (1.0, 0.9), b.paint("#4a4640"), state[i])


def hostel_1(b):
    b.box((9.4, 5.6, 0.4), (0, 0, 0.1), b.wood("#9b8468"))
    container(b, 0, -1.35, 0.3, 9.0, "#9a5230", ("board", "lit"))
    container(b, 0.2, 1.35, 0.3, 8.8, "#4f6f70", ("dark", "dark"))
    container(b, -0.7, -0.9, 2.85, 7.2, "#7c8a4d", ("lit", "board"))
    b.box((7.4, 2.8, 0.32), (-0.7, -0.9, 5.5), b.m["snow"], bevel=0.1, segs=1)
    b.box((8.8, 2.5, 0.26), (0.2, 1.4, 2.95), b.m["snow"], bevel=0.08, segs=1)
    b.box((1.6, 2.4, 0.26), (3.75, -1.3, 2.94), b.m["snow"], bevel=0.08, segs=1)
    b.door(-0.2, -2.66, "#56433a", base=0.3)
    for i in range(7):
        b.box((0.7, 0.07, 0.07), (4.0, -2.75, 0.5 + i * 0.4), b.m["steel"])
    for x in (3.68, 4.32):
        b.box((0.07, 0.07, 3.0), (x, -2.75, 1.6), b.m["steel"])
    b.cyl(0.13, 0.13, 1.8, (1.7, 0.4, 6.0), b.m["steel"], segs=7, rot=(0, 0.12, 0))
    b.icicles(-0.7, -2.2, 5.36, 6.4, 9)
    b.box((2.4, 0.06, 0.28), (-2.6, -2.72, 0.8), b.wood("#c7ab88"), rot=(0, 0.1, 0))
    b.sign = ((-0.6, -2.0, 6.05), (0, -0.06, 0))


def hostel_2(b):
    trim = b.paint("#e6dfc8")
    states = ("lit", "dark", "board", "lit", "dark")
    top = block(b, (9.4, 5.8), 2, 4, b.paint("#8ea07c"), trim, lambda f, i: states[(f * 2 + i) % 5], window=(1.1, 1.2))
    for i in range(9):
        b.box((0.1, 5.92, top - 1.0), (-4.7 + i * 1.175, 0, top / 2 + 0.4), b.paint("#6f8062"))
    b.prism_x([(-3.5, top), (3.3, top), (3.3, top + 0.8)], 10.0, (0, 0, 0), b.wood("#7c6650"))
    b.box((10.1, 7.0, 0.34), (0, -0.1, top + 0.6), b.m["snow"], rot=(0.117, 0, 0), bevel=0.1, segs=1)
    b.door(0, -2.94, "#7c4a34")
    b.box((2.2, 1.3, 0.14), (0, -3.5, 2.8), b.wood("#8d745c"), rot=(0.16, 0, 0))
    for i in range(9):
        b.box((0.34, 1.0, 0.1), (4.55 - i * 0.3, -3.6, 3.2 - i * 0.36), b.wood("#a58b6e"))
    b.box((1.2, 1.1, 0.12), (4.5, -3.5, 3.35), b.wood("#a58b6e"))
    b.posts([3.95, 5.0], -3.98, 4.3, "#a58b6e", 0.06)
    b.posts([-4.4, -1.4], -4.5, 2.1, "#a58b6e", 0.06)
    b.box((3.0, 0.03, 0.03), (-2.9, -4.5, 2.0), b.m["steel"])
    for i, colour in enumerate(("#c8413a", "#e6e0d0", "#3f6d94", "#d9a83a", "#6d8f4e", "#e6e0d0")):
        b.box((0.17, 0.05, 0.42), (-4.1 + i * 0.46, -4.5, 1.78), b.paint(colour))
        b.box((0.26, 0.05, 0.13), (-4.05 + i * 0.46, -4.5, 1.56), b.paint(colour))
    b.sign = ((-0.4, -3.35, top + 0.65), (0, 0, 0))


def hostel_3(b):
    colours = ("#d9a83a", "#3f7f8f", "#c8533a", "#6d8f4e")
    top = block(b, (9.6, 6.4), 3, 4, b.paint("#b5674c"), b.paint("#eee6d4"),
                lambda f, i: "dark" if (f + i) % 4 == 2 else "lit")
    for z in (3.2, 6.0):
        b.box((9.72, 6.52, 0.24), (0, 0, z), b.paint("#eee6d4"))
    for floor in range(3):
        for bay in range(4):
            u = (bay - 1.5) * 2.4
            if floor or abs(u) > 1.3:
                for side in (-1, 1):
                    b.box((0.34, 0.08, 1.6), (u + side * 0.95, -3.26, floor * 2.8 + 2.05),
                          b.paint(colours[(floor + bay) % 4]))
    b.flat_roof(0, 0, top, 9.6, 6.4, b.paint("#eee6d4"))
    b.door(0, -3.24, "#d9a83a", width=1.4)
    b.box((2.6, 1.2, 0.16), (0, -3.8, 2.85), b.paint("#3f7f8f"))
    b.box((2.5, 1.1, 0.18), (0, -3.8, 3.0), b.m["snow"])
    for i in range(5):
        b.box((0.13, 0.06, 1.9), (2.2 + i * 0.36, -3.5, 1.0), b.paint(colours[i % 4]), rot=(0.12, 0, 0))
    b.box((2.2, 0.1, 0.12), (2.9, -3.44, 1.35), b.wood())
    b.sign = ((0, -3.2, top + 0.75), (0, 0, 0))


def hostel_4(b):
    colours = ("#e0803a", "#2f8a8a", "#d8b13a", "#b9455a")
    top = block(b, (9.8, 6.8), 3, 4, b.paint("#aebcc0"), b.paint("#f2efe6"), lambda f, i: "lit", window=(1.3, 1.4))
    for floor in range(1, 3):
        for bay in range(4):
            if (floor + bay) % 2:
                x, z = (bay - 1.5) * 2.45, floor * 2.8 + 2.05
                b.box((2.1, 0.8, 2.1), (x, -3.7, z), b.paint(colours[(floor * 2 + bay) % 4]))
                b.box((1.6, 0.1, 1.6), (x, -4.1, z), b.m["win_warm"])
                b.box((2.2, 0.9, 0.16), (x, -3.7, z + 1.12), b.m["snow"])
    b.flat_roof(0, 0, top, 9.8, 6.8, b.wood("#a98662"))
    b.box((4.0, 3.2, 2.2), (2.4, 1.4, top + 1.3), b.paint("#2f8a8a"))
    b.box((3.4, 0.1, 1.5), (2.4, -0.24, top + 1.4), b.m["win_warm"])
    b.box((4.3, 3.5, 0.3), (2.4, 1.4, top + 2.5), b.m["snow"], bevel=0.1, segs=1)
    b.box((8.4, 0.12, 2.1), (0, -3.44, 1.75), b.m["win_warm"])
    for i in range(7):
        b.box((0.12, 0.2, 2.2), (-4.2 + i * 1.4, -3.5, 1.75), b.wood("#c79f74"))
    b.box((5.4, 1.5, 0.2), (0, -4.1, 3.0), b.paint("#e0803a"))
    b.box((5.3, 1.4, 0.18), (0, -4.1, 3.18), b.m["snow"])
    b.posts([-2.5, 2.5], -4.7, 2.9, "#c79f74", 0.08)
    b.door(0, -3.56, "#b9455a", width=1.6)
    b.sign = ((-1.5, -3.4, top + 0.75), (0, 0, 0))


def hostel_5(b):
    levels = (("#e8e0cc", 9.6, 0.0), ("#1f7f86", 9.2, 0.75), ("#d9a02e", 8.8, -0.65), ("#c04a3a", 6.4, 0.9))
    b.box((9.9, 7.2, 0.8), (0, 0, 0.3), b.m["stone"])
    z = 0.6
    for i, (colour, width, x) in enumerate(levels):
        b.box((width, 6.8, 2.9), (x, 0, z + 1.45), b.paint(colour))
        b.box((width - 0.7, 0.12, 1.9), (x, -3.42, z + 1.5), b.m["win_warm"])
        panes = 7 if i < 3 else 5
        for j in range(panes):
            u = x + (j / (panes - 1) - 0.5) * (width - 0.7)
            b.box((0.12, 0.5, 2.1), (u, -3.55, z + 1.5), b.wood("#d3ab7f"))
        for side in (-1, 1):
            b.box((0.14, 4.6, 1.4), (x + side * width / 2, 0, z + 1.6), b.m["win_warm"])
        b.box((width + 0.2, 7.0, 0.22), (x, 0, z + 2.96), b.m["snow"], bevel=0.05, segs=1)
        z += 2.95
    b.box((3.4, 1.8, 0.22), (0, -4.2, 3.3), b.paint("#1f7f86"))
    b.posts([-1.5, 1.5], -4.95, 3.2, "#d3ab7f", 0.1)
    b.door(0, -3.62, "#c04a3a", width=1.8, base=0.3)
    # Lights cross the roof terrace beside the top floor.
    b.posts([-4.6], -3.1, 12.2, "#d3ab7f", 0.06, base=9.6)
    for i in range(6):
        sag = 0.5 * math.sin(math.pi * (i + 0.5) / 6)
        b.sphere(0.13, (-4.4 + i * 0.42, -3.1, 12.0 - sag), b.m["win_warm"], 6, 4)
    b.sign = ((0.7, -3.3, z + 0.7), (0, 0, 0))


# Motels: a row of doors behind a car park.

def motel_row(b, w, d, floors, bays, wall, colours, state, x=0.0):
    top = floors * 2.8 + 0.25
    b.box((w + 0.3, d + 0.3, 0.5), (x, 0, 0.12), b.m["stone"])
    b.box((w, d, top), (x, 0, top / 2), wall)
    pitch = w / bays
    for floor in range(floors):
        base = floor * 2.8 + 0.15
        for bay in range(bays):
            u = x + (bay - (bays - 1) / 2) * pitch
            b.box((0.95, 0.14, 2.1), (u - pitch * 0.24, -d / 2 - 0.02, base + 1.1), b.paint(colours[(bay + floor) % len(colours)]))
            b.window(u + pitch * 0.2, -d / 2 - 0.02, base + 1.35, (1.0, 1.0), b.paint("#e8e0d0"), state(floor, bay))
    return top


def motel_1(b):
    states = ("lit", "board", "dark", "board")
    top = motel_row(b, 11.0, 5.0, 1, 4, b.bare("#fff3dc"), ("#7a4a3a", "#5d6b62"), lambda f, i: states[i])
    # The roof sags in the middle and has a hole.
    for side in (-1, 1):
        b.box((5.9, 6.6, 0.24), (side * 2.85, -0.4, top + 0.24), b.wood("#7d6853"), rot=(0, -side * 0.055, 0))
        b.box((5.4, 6.3, 0.34), (side * 3.0, -0.4, top + 0.52), b.m["snow"], rot=(0, -side * 0.055, 0), bevel=0.1, segs=1)
    b.box((1.0, 1.4, 0.2), (3.5, -2.4, top + 0.72), b.paint("#2a2521"), rot=(0, -0.055, 0))
    for angle in (0.3, -0.5):
        b.box((1.5, 0.2, 0.08), (3.5, -2.3, top + 0.86), b.wood("#c7ab88"), rot=(0, -0.055, angle))
    b.posts([-5.3, -1.8, 5.3], -3.4, top + 0.1, "#94806a", 0.09)
    b.box((0.18, 0.18, 2.9), (1.8, -3.5, 1.4), b.wood("#94806a"), rot=(0, 0.12, 0))
    for angle in (0.5, -0.5):
        b.box((1.8, 0.07, 0.22), (-2.05, -2.68, 1.35), b.wood("#c7ab88"), rot=(0, angle, 0))
    for i in range(3):
        b.cyl(0.45, 0.45, 0.24, (4.7, -4.0, 0.14 + i * 0.25), b.paint("#24221f"), segs=12)
    b.bricks(5.0, -2.53, 0.9, 0.8, 0.7)
    b.crack(0.2, -2.53, 2.4, 0.7)
    b.sign = ((-1.5, -3.3, top + 1.2), (0, 0.06, 0))


def motel_2(b):
    top = motel_row(b, 12.0, 5.2, 1, 5, b.paint("#ecd3c0"), ("#b5413f", "#c9853a"),
                    lambda f, i: "lit" if i in (0, 3) else "dark")
    b.box((12.12, 5.32, 0.5), (0, 0, 0.75), b.paint("#b5413f"))
    for i in range(5):
        u = (i - 2) * 2.4
        b.box((0.98, 0.16, 2.1), (u - 0.576, -2.64, 1.25), b.paint(("#b5413f", "#c9853a")[i % 2]))
        b.sphere(0.13, (u - 0.576, -2.8, 2.55), b.m["win_warm"], 6, 4)
    b.prism_x([(-4.1, top + 0.55), (2.8, top), (2.8, top + 0.25), (-4.1, top + 0.8)], 12.8, (0, 0, 0), b.paint("#b5413f"))
    b.prism_x([(-4.0, top + 0.8), (2.7, top + 0.25), (2.7, top + 0.6), (-3.9, top + 1.12)], 12.6, (0, 0, 0), b.m["snow"])
    b.posts([-6.0, -2.0, 2.0, 6.0], -3.8, top + 0.58, "#e8dccb", 0.09)
    b.box((12.4, 1.5, 0.16), (0, -3.3, 0.1), b.m["stone"])
    b.sign = ((0, -3.9, top + 1.4), (0, 0, 0))


def motel_gallery(b, w, d, z, colour, x=0.0):
    b.box((w, 1.5, 0.2), (x, -d / 2 - 0.75, z), b.paint("#d9d2c2"))
    front = -d / 2 - 1.45
    for h in (0.45, 0.72):
        b.box((w, 0.06, 0.08), (x, front, z + h), b.paint(colour))
    b.box((w, 0.16, 0.1), (x, front, z + 0.98), b.m["snow"])
    count = round(w / 1.2)
    for i in range(count + 1):
        b.box((0.08, 0.08, 0.95), (x - w / 2 + 0.05 + i * (w - 0.1) / count, front, z + 0.5), b.paint(colour))


def motel_3(b):
    top = motel_row(b, 12.0, 5.4, 2, 5, b.paint("#d6dfcf"), ("#2f6f5f", "#d09a3a"),
                    lambda f, i: "dark" if (f * 2 + i) % 4 == 1 else "lit")
    motel_gallery(b, 12.0, 5.4, 2.92, "#2f6f5f")
    b.posts([-5.9, -3.0, 0.0, 3.0, 5.9], -4.1, top + 0.15, "#e8e2d4", 0.09)
    b.box((12.7, 7.4, 0.3), (0, -0.75, top + 0.2), b.paint("#2f6f5f"))
    b.box((12.5, 7.2, 0.32), (0, -0.75, top + 0.5), b.m["snow"], bevel=0.1, segs=1)
    for i in range(9):
        b.box((0.36, 1.1, 0.12), (-3.2 - i * 0.32, -4.7, 2.8 - i * 0.32), b.paint("#c4bdac"))
    b.box((0.08, 0.08, 1.0), (-3.1, -5.2, 3.3), b.paint("#2f6f5f"))
    b.sign = ((0, -4.1, top + 0.9), (0, 0, 0))


def motel_4(b):
    top = motel_row(b, 8.8, 5.6, 2, 4, b.paint("#d9c6a2"), ("#1f8a94", "#e08a3a"), lambda f, i: "lit", x=-1.9)
    motel_gallery(b, 8.8, 5.6, 2.92, "#1f8a94", x=-1.9)
    b.posts([-6.2, -3.3, -0.4], -4.2, top + 0.1, "#f0e8d6", 0.1)
    b.box((9.3, 7.5, 0.3), (-1.9, -0.7, top + 0.2), b.paint("#1f8a94"))
    b.box((9.1, 7.3, 0.32), (-1.9, -0.7, top + 0.5), b.m["snow"], bevel=0.1, segs=1)
    # The office stands at the end of the row, with a taller sloped roof.
    b.box((4.0, 7.2, 7.0), (4.4, -0.6, 3.5), b.m["stone"])
    b.box((3.2, 0.14, 5.0), (4.4, -4.2, 3.1), b.m["win_warm"])
    for x in (2.8, 3.86, 4.94, 6.0):
        b.box((0.13, 0.24, 5.1), (x, -4.26, 3.1), b.wood("#c79f74"))
    b.box((3.3, 0.24, 0.24), (4.4, -4.28, 2.9), b.wood("#c79f74"))
    b.prism_x([(-5.4, 8.0), (3.2, 7.0), (3.2, 7.3), (-5.4, 8.3)], 4.8, (4.4, 0, 0), b.paint("#e08a3a"))
    b.prism_x([(-5.3, 8.3), (3.1, 7.3), (3.1, 7.62), (-5.2, 8.6)], 4.6, (4.4, 0, 0), b.m["snow"])
    b.door(4.4, -4.32, "#1f8a94", width=1.7)
    b.sign = ((-2.7, -4.2, top + 0.9), (0, 0, 0))


def motel_5(b):
    colours = ("#7a1f3a", "#d8a83c")
    top = motel_row(b, 13.0, 5.8, 2, 5, b.paint("#e8c9a6"), colours, lambda f, i: "lit")
    motel_gallery(b, 13.0, 5.8, 2.92, "#d8a83c")
    b.posts([-6.4, -3.8, 3.8, 6.4], -4.3, top + 0.2, "#e6c79a", 0.12)
    # Butterfly roof
    for side in (-1, 1):
        points = [(0, top + 0.1), (side * 6.9, top + 1.25), (side * 6.9, top + 1.6), (0, top + 0.45)]
        b.prism_y(points if side > 0 else points[::-1], 8.0, (0, -0.8, 0), b.paint("#7a1f3a"))
        snow = [(0, top + 0.45), (side * 6.8, top + 1.6), (side * 6.7, top + 1.92), (0, top + 0.85)]
        b.prism_y(snow if side > 0 else snow[::-1], 7.8, (0, -0.8, 0), b.m["snow"])
        b.box((0.1, 8.1, 0.16), (side * 6.95, -0.8, top + 1.42), b.paint("#d8a83c"))
    # Covered drive for arriving cars
    b.box((6.4, 3.0, 0.34), (0, -5.3, 3.5), b.paint("#7a1f3a"))
    b.box((6.5, 3.1, 0.1), (0, -5.3, 3.36), b.paint("#d8a83c"))
    b.box((6.3, 2.9, 0.24), (0, -5.3, 3.76), b.m["snow"], bevel=0.06, segs=1)
    for x in (-2.8, 2.8):
        b.box((0.24, 0.24, 3.5), (x, -6.4, 1.7), b.paint("#d8a83c"), rot=(0, 0.12 * math.copysign(1, x), 0))
        for y in (-6.2, -4.6):
            b.box((0.5, 0.5, 0.08), (x * 0.55, y, 3.27), b.m["win_warm"])
    b.door(0, -2.96, "#7a1f3a", width=1.9)
    for x in (-5.2, 5.2):
        b.box((1.8, 0.7, 0.55), (x, -4.8, 0.27), b.m["stone"])
        b.sphere(0.5, (x, -4.8, 0.75), b.paint("#2f5b41"), 8, 5, scale=(1.5, 0.7, 0.8))
    b.sign = ((0, -6.55, 4.18), (0, 0, 0))


# Pensiuni: family houses in timber, from a leaning hut to a mountain villa.

def porch(b, width, y, depth, z, tint, posts=4):
    b.box((width, depth, 0.18), (0, y - depth / 2, z), b.wood("#8d6d55"), rot=(0.06, 0, 0))
    b.box((width - 0.1, depth - 0.1, 0.24), (0, y - depth / 2, z + 0.2), b.m["snow"], rot=(0.06, 0, 0), bevel=0.06, segs=1)
    b.posts([(i / (posts - 1) - 0.5) * (width - 0.4) for i in range(posts)], y - depth + 0.2, z - 0.05, tint, 0.1)


def pensiune_1(b):
    grey = "#a99a88"
    b.box((6.6, 5.0, 0.5), (0, 0, 0.1), b.m["stone"])
    b.prism_y([(-3.1, 0.3), (3.1, 0.3), (3.35, 3.0), (-2.85, 3.0)], 4.6, (0, 0, 0), b.wood(grey))
    for i in range(9):
        b.box((0.07, 4.68, 2.6), (-2.9 + i * 0.75, 0, 1.65), b.wood("#6e6154"), rot=(0, 0.09, 0))
    b.gable_roof(3.2, 4.7, 3.0, 2.1, b.wood(grey))
    b.box((1.5, 1.6, 0.08), (1.7, -1.4, 4.42), b.paint("#8a4b34"), rot=(0, 0.58, 0.12))
    b.box((1.2, 1.1, 0.08), (-1.6, -1.7, 4.5), b.paint("#5f7a86"), rot=(0, -0.58, -0.2))
    b.window(-1.75, -2.36, 1.75, (0.85, 0.8), b.wood("#7b6a58"), "lit")
    b.window(2.0, -2.36, 1.75, (0.85, 0.8), b.wood("#7b6a58"), "board")
    b.door(0.25, -2.36, "#5d4a3a", width=0.95)
    b.chimney(1.7, 1.1, 3.9, 2.0, lean=0.16)
    porch(b, 6.8, -2.3, 1.3, 2.95, "#8f7c68", 3)
    b.box((0.16, 0.16, 3.6), (-3.75, -0.8, 1.55), b.wood("#c7ab88"), rot=(0, 0.42, 0))
    b.icicles(0, -3.55, 2.85, 6.2, 9)
    b.sign = ((0, -3.45, 3.6), (0, -0.05, 0))


def pensiune_2(b):
    b.box((7.4, 6.0, 0.8), (0, 0, 0.3), b.m["stone"])
    b.box((7.0, 5.6, 2.9), (0, 0, 1.95), b.paint("#efe6d2"))
    b.gable_roof(3.5, 5.6, 3.4, 2.7, b.wood("#c9a27c"))
    green = b.paint("#3f6f52")
    for x, state in ((-2.2, "lit"), (2.2, "dark")):
        b.window(x, -2.84, 2.0, (1.1, 1.15), green, state)
    b.window(0, -2.84, 4.85, (0.9, 0.9), green, "lit")
    b.door(0, -2.84, "#3f6f52")
    for side in (-1, 1):
        for y in (-1.3, 1.3):
            b.box((0.12, 1.15, 1.15), (side * 3.5, y, 2.0), green)
            b.box((0.18, 0.9, 0.9), (side * 3.5, y, 2.0), b.m["win_dim"])
    porch(b, 7.0, -2.8, 1.4, 3.2, "#c9a27c")
    b.chimney(1.7, 1.4, 4.4, 2.0)
    for i in range(4):
        for j in range(4 - i % 2):
            b.cyl(0.16, 0.16, 0.9, (-4.1, -1.2 + j * 0.34 + (i % 2) * 0.17, 0.2 + i * 0.29), b.wood("#d3b28c"),
                  segs=6, rot=(0, math.pi / 2, 0))
    b.sign = ((0, -4.1, 3.72), (0, 0, 0))


def pensiune_3(b):
    b.box((8.4, 6.8, 2.9), (0, 0, 1.35), b.m["stone"])
    b.box((8.2, 6.6, 2.7), (0, 0, 4.1), b.wood("#c08a5c"))
    for i in range(6):
        b.box((8.34, 6.74, 0.1), (0, 0, 3.05 + i * 0.45), b.wood("#8a5f3e"))
    b.gable_roof(4.1, 6.6, 5.4, 3.0, b.wood("#c08a5c"))
    red = b.paint("#9c3a2e")
    for x in (-2.6, 2.6):
        b.window(x, -3.42, 1.7, (1.2, 1.2), red, "lit")
        b.window(x, -3.36, 4.5, (1.1, 1.2), red, "lit")
    b.window(0, -3.36, 4.5, (1.1, 1.5), red, "dark")
    b.window(0, -3.34, 6.95, (1.0, 1.0), red, "lit")
    b.door(0, -3.44, "#9c3a2e", width=1.3)
    b.balcony(0, -3.3, 3.0, 8.0, "#d7a878", depth=1.3, solid=False)
    b.posts([-3.8, 3.8], -4.5, 5.6, "#a87a52", 0.12)
    b.chimney(2.2, 1.6, 6.3, 2.2)
    b.sign = ((0, -4.8, 2.95), (0, 0, 0))


def pensiune_4(b):
    b.box((9.2, 7.2, 1.0), (0, 0, 0.35), b.m["stone"])
    b.box((8.8, 6.8, 2.6), (0, 0, 1.85), b.paint("#f6ecd6"))
    b.box((9.0, 7.0, 2.8), (0, 0, 4.5), b.wood("#a8693f"))
    b.gable_roof(4.5, 7.0, 5.9, 3.5, b.wood("#a8693f"))
    trim = b.paint("#f3e8d0")
    for x in (-3.1, 3.1):
        b.window(x, -3.44, 1.9, (1.4, 1.3), trim, "lit")
        b.window(x, -3.54, 4.85, (1.2, 1.5), trim, "lit")
        b.box((0.5, 0.05, 1.3), (x - 1.05, -3.6, 4.85), b.paint("#3f6f52"))
        b.box((0.5, 0.05, 1.3), (x + 1.05, -3.6, 4.85), b.paint("#3f6f52"))
    b.window(0, -3.54, 4.85, (1.5, 1.7), trim, "lit")
    b.window(-1.0, -3.52, 7.45, (0.9, 1.2), trim, "lit")
    b.window(1.0, -3.52, 7.45, (0.9, 1.2), trim, "lit")
    b.door(0, -3.46, "#7a4a2e", width=1.6)
    b.balcony(0, -3.5, 3.2, 8.8, "#d8a66e", depth=1.4, solid=False)
    b.balcony(0, -3.5, 6.35, 4.6, "#d8a66e", depth=1.0, solid=False)
    for i in range(9):
        b.sphere(0.2, (-1.95 + i * 0.49, -4.62, 7.28), b.paint("#c23a34" if i % 2 else "#e6b33c"), 6, 4)
    b.posts([-4.2, 4.2], -4.8, 6.2, "#8a5636", 0.14)
    for side in (-1, 1):
        for y in (-1.7, 1.7):
            for z in (1.9, 4.75):
                b.box((0.14, 1.4, 1.4), (side * (4.42 if z < 3 else 4.52), y, z), trim)
                b.box((0.2, 1.1, 1.1), (side * (4.42 if z < 3 else 4.52), y, z), b.m["win_warm"])
    b.chimney(-2.4, 1.6, 7.3, 2.4)
    b.sign = ((0, -5.08, 3.1), (0, 0, 0))


def pensiune_5(b):
    honey, trim = b.paint("#b9783f"), b.paint("#fff2d8")
    b.box((9.8, 7.6, 1.2), (0, 0, 0.4), b.m["stone"])
    b.box((9.4, 7.2, 2.9), (0, 0, 2.2), b.paint("#e6c48e"))
    b.box((9.6, 7.4, 2.9), (0, 0, 5.1), honey)
    for i in range(6):
        b.box((9.74, 7.54, 0.09), (0, 0, 3.85 + i * 0.48), b.paint("#8a5427"))
    b.gable_roof(4.8, 7.4, 6.6, 4.0, honey)
    for x in (-2.7, 0, 2.7):
        if x:
            b.window(x, -3.64, 2.3, (1.5, 1.5), trim, "lit")
        b.window(x, -3.74, 5.4, (1.5, 1.7), trim, "lit")
    for x in (-1.25, 0, 1.25):
        b.window(x, -3.72, 8.25, (0.8, 1.4 if x else 1.8), trim, "lit")
    b.door(0, -3.66, "#7a2a22", width=1.9, base=0.3)
    b.balcony(0, -3.7, 3.6, 7.2, "#eab877", depth=1.4, solid=False)
    b.balcony(0, -3.7, 7.05, 5.2, "#eab877", depth=1.0, solid=False)
    for i in range(12):
        b.box((0.32, 0.07, 0.32), (-3.3 + i * 0.6, -5.16, 3.42), b.wood("#eab877"), rot=(0, math.pi / 4, 0))
    # Corner turret under a pointed snow roof
    for side in (-1, 1):
        x = side * 4.55
        b.cyl(1.35, 1.35, 7.6 if side < 0 else 2.9, (x, -3.1, 4.2 if side < 0 else 1.85),
              b.paint("#e6c48e"), segs=8, smooth=False)
    b.cyl(1.75, 0.08, 3.2, (-4.55, -3.1, 9.6), b.wood("#7a4a34"), segs=8, smooth=False)
    b.cyl(1.5, 0.05, 2.75, (-4.55, -3.1, 10.05), b.m["snow"], segs=8, smooth=False)
    b.sphere(0.2, (-4.55, -3.1, 11.55), b.paint("#d8a83c"), 8, 5)
    b.cyl(1.55, 1.55, 0.3, (4.55, -3.1, 3.45), b.m["snow"], segs=8)
    for z in (2.3, 5.4, 7.0):
        for angle in (-0.785, 0.0) if z < 7 else (0.0,):
            b.box((0.72, 0.12, 1.3), (-4.55 + math.sin(angle) * 1.26, -3.1 - math.cos(angle) * 1.26, z),
                  b.m["win_warm"], rot=(0, 0, angle))
    b.box((0.72, 0.12, 1.3), (4.55, -4.36, 2.0), b.m["win_warm"])
    for i in range(11):
        b.sphere(0.2, (-2.3 + i * 0.46, -4.82, 7.98), b.paint("#c23a34" if i % 2 else "#e6b33c"), 6, 4)
    b.chimney(2.7, 1.9, 8.0, 2.8)
    b.chimney(-2.7, 1.9, 8.0, 2.8)
    b.sphere(0.24, (0, -4.3, 11.0), b.paint("#d8a83c"), 8, 5)
    b.sign = ((0, -5.3, 3.45), (0, 0, 0))


# Empty signs. The four panels share the size of their lettering field, 6.0 x 1.9 m,
# centred 1.05 m above the origin with their front face 0.07 to 0.08 m in front of it.

def sign_posts(b, colour, material):
    for x in (-2.4, 2.4):
        b.box((0.16, 0.14, 1.9), (x, 0.08, 0.0), (material, colour))


def frame(b, w, h, weight, mat, y=-0.09, depth=0.1):
    for side in (-1, 1):
        b.box((w, depth, weight), (0, y, 1.05 + side * (h - weight) / 2), mat)
        b.box((weight, depth, h - 2 * weight), (side * (w - weight) / 2, y, 1.05), mat)


def sign_hotel(b):
    sign_posts(b, "#8f8f8f", b.m["paint"])
    b.box((6.7, 0.16, 2.3), (0, 0, 1.05), b.paint("#123a6e"))
    frame(b, 6.6, 2.2, 0.08, b.paint("#dccfae"))
    b.box((6.8, 0.3, 0.14), (0, 0, 2.27), b.m["snow"])


def sign_hostel(b):
    sign_posts(b, "#9b8468", b.m["wood"])
    b.prism_y([(-3.4, -0.08), (3.4, 0.02), (3.35, 2.15), (-3.3, 2.05)], 0.16, (0, 0, 0), b.paint("#1f5c56"))
    b.box((6.3, 0.05, 0.09), (0, -0.09, 0.08), b.paint("#e08a3a"), rot=(0, -0.015, 0))
    b.box((6.3, 0.05, 0.09), (0, -0.09, 2.0), b.paint("#e08a3a"), rot=(0, -0.015, 0))
    b.box((6.7, 0.28, 0.12), (0, 0, 2.16), b.m["snow"], rot=(0, -0.015, 0))


def sign_motel(b):
    sign_posts(b, "#d8d2c4", b.m["paint"])
    b.prism_y([(-3.3, -0.1), (3.0, -0.1), (3.95, 1.05), (3.0, 2.2), (-3.3, 2.2)], 0.16, (0, 0, 0), b.paint("#8e0b13"))
    b.prism_y([(-3.45, -0.24), (3.08, -0.24), (4.16, 1.05), (3.08, 2.34), (-3.45, 2.34)], 0.1, (0, 0.05, 0), b.paint("#e39c06"))
    for i in range(9):
        for z in (-0.17, 2.27):
            b.box((0.12, 0.08, 0.1), (-3.0 + i * 0.72, -0.02, z), b.m["win_warm"])
    b.box((6.6, 0.3, 0.12), (-0.2, 0.02, 2.4), b.m["snow"])


def sign_pensiune(b):
    sign_posts(b, "#8d6d55", b.m["wood"])
    b.box((6.7, 0.14, 2.2), (0, 0, 1.05), b.paint("#4b2d1c"))
    frame(b, 6.8, 2.3, 0.16, b.wood("#c99a68"), depth=0.16)
    pitch = math.atan2(0.55, 3.6)
    for side in (-1, 1):
        for z, thick, mat in ((2.44, 0.12, b.wood("#8d6d55")), (2.57, 0.16, b.m["snow"])):
            b.box((3.75, 0.62, thick), (side * 1.8, -0.08, z), mat, rot=(0, side * pitch, 0))


def build_hosts(mats):
    m = dict(mats)
    m["paint"] = vertex_material("HostPaint", roughness=0.62)
    builders = [(f"{kind}_{level}", globals()[f"{kind}_{level}"]) for kind in KINDS for level in LEVELS]
    builders += [(f"sign_{kind}", globals()[f"sign_{kind}"]) for kind in KINDS]
    workshop = bpy.context.scene
    scenes = []
    for index, (name, build) in enumerate(builders):
        # The exporter sorts scenes by name. The game selects them by index.
        b = HostBuilder(f"{index:02}_{name}", m)
        build(b)
        scenes.append(b.scene())
    bpy.context.window.scene = scenes[0]
    bpy.data.scenes.remove(workshop)
    path = os.path.join(MODELS_DIR, "hosts.glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_vertex_color="NAME",
        export_vertex_color_name="Tint",
    )
    print(f"  -> hosts.glb ({os.path.getsize(path) / 1024.0:.1f} KB, {len(scenes)} scenes)")
    bpy.context.window.scene = bpy.data.scenes.new("Scene")
    for scene in scenes:
        bpy.data.scenes.remove(scene)
    reset_objects()


GLYPHS = "ABCDEFGHIJKLMNOPQRSTUVWXYZĂÂÎȘȚ0123456789-'.&„”"


def outline(font, text, height=None):
    """The flat mesh of a text, as rounded coordinates and counterclockwise triangles."""
    curve = bpy.data.curves.new("Glyph", "FONT")
    curve.font, curve.body, curve.resolution_u = font, text, 3
    obj = bpy.data.objects.new("Glyph", curve)
    mesh = obj.to_mesh()
    mesh.calc_loop_triangles()
    raw = [(vertex.co.x, vertex.co.y) for vertex in mesh.vertices]
    if height is None:
        obj.to_mesh_clear()
        bpy.data.objects.remove(obj)
        bpy.data.curves.remove(curve)
        return raw, []
    scaled = [(round(x / height, 3), round(y / height, 3)) for x, y in raw]
    remap = {}
    points = []
    triangles = []
    for triangle in mesh.loop_triangles:
        a, b, c = triangle.vertices
        turn = (scaled[b][0] - scaled[a][0]) * (scaled[c][1] - scaled[a][1])
        turn -= (scaled[c][0] - scaled[a][0]) * (scaled[b][1] - scaled[a][1])
        if abs(turn) > 1e-9:
            for index in (a, b, c) if turn > 0 else (a, c, b):
                if index not in remap:
                    remap[index] = len(points)
                    points.append([scaled[index][0], scaled[index][1]])
                triangles.append(remap[index])
    obj.to_mesh_clear()
    bpy.data.objects.remove(obj)
    bpy.data.curves.remove(curve)
    return points, triangles


def build_glyphs(font_path, path):
    """Write the letters of the signs as flat meshes. A capital letter is one unit high."""
    font = bpy.data.fonts.load(font_path)

    def width(text):
        xs = [x for x, _ in outline(font, text)[0]]
        return max(xs) - min(xs)

    height = max(y for _, y in outline(font, "H")[0])
    pair = width("HH")
    glyphs = {" ": {"advance": round((width("H H") - pair) / height, 3), "vertices": [], "indices": []}}
    for char in GLYPHS:
        points, triangles = outline(font, char, height)
        glyphs[char] = {
            "advance": round((width(f"H{char}H") - pair) / height, 3),
            "vertices": points,
            "indices": triangles,
        }
    advance = 1.3
    center = advance / 2
    star = [(center, 0.5)]
    for i in range(10):
        angle, radius = math.pi / 2 + i * math.pi / 5, 0.24 if i % 2 else 0.56
        star.append((center + radius * math.cos(angle), 0.5 + radius * math.sin(angle)))
    glyphs["★"] = {
        "advance": advance,
        "vertices": [[round(x, 3), round(y, 3)] for x, y in star],
        "indices": [i for k in range(10) for i in (0, k + 1, (k + 1) % 10 + 1)],
    }
    with open(path, "w", encoding="utf-8", newline="\n") as file:
        rows = (f"  {json.dumps(k, ensure_ascii=False)}: {json.dumps(v, separators=(',', ':'))}" for k, v in glyphs.items())
        file.write("{\n" + ",\n".join(rows) + "\n}\n")
    print(f"  -> {os.path.basename(path)} ({len(glyphs)} glyphs)")
