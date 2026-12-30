"""Cars, buses and snowplows."""

import math

import numpy as np

from .geometry import AssetBuilder, TintedBuilder
from .materials import vertex_material


def build_dacia(mats, paint_mat, filename):
    b = AssetBuilder("dacia")
    # Classic boxy Dacia 1310 profile (front at -Y, rear at +Y)
    b.box((1.66, 4.28, 0.56), (0, 0, 0.56), paint_mat, bevel=0.06, name="lower")
    # Sloped upper cabin greenhouse
    cab_pts = [(-0.82, 0.80), (0.28, 0.80), (1.10, 0.80), (0.82, 1.38), (-0.42, 1.38)]
    b.prism_x(cab_pts, 1.48, (0, 0.08, 0.02), paint_mat, bevel=0.05, name="cabin")
    # Dark tinted windows slightly inset/protruding cleanly
    b.box((1.34, 0.08, 0.44), (0, -0.58, 1.12), mats["glass_dark"], rot=(0.56, 0, 0), name="windshield")
    b.box((1.32, 0.08, 0.40), (0, 1.00, 1.12), mats["glass_dark"], rot=(-0.44, 0, 0), name="rearwin")
    b.box((1.51, 1.08, 0.36), (0, 0.16, 1.10), mats["glass_dark"], name="sidewin")
    # Roof snow pillow
    b.box((1.36, 1.12, 0.09), (0, 0.18, 1.43), mats["snow"], bevel=0.03, name="roofsnow")
    # Chrome bumpers
    b.box((1.72, 0.18, 0.14), (0, -2.18, 0.38), mats["chrome"], bevel=0.03, name="fbumper")
    b.box((1.72, 0.18, 0.14), (0, 2.18, 0.38), mats["chrome"], bevel=0.03, name="rbumper")
    # Grille + twin headlights + taillights
    b.box((1.10, 0.08, 0.22), (0, -2.13, 0.62), mats["concrete_dark"], name="grille")
    for sx in (-0.58, 0.58):
        b.cyl(0.11, 0.11, 0.08, (sx, -2.14, 0.63), mats["headlight"], segs=12, rot=(math.pi / 2, 0, 0), name="hl")
        b.box((0.26, 0.06, 0.14), (sx, 2.14, 0.62), mats["taillight"], name="tl")
    # 4 wheels
    for sx in (-0.79, 0.79):
        for sy in (-1.34, 1.32):
            b.wheel(0.32, 0.22, (sx, sy, 0.32), mats["rubber"], mats["chrome"])
    # Roof ski rack + two colorful retro skis
    for sy in (-0.18, 0.52):
        b.box((1.36, 0.05, 0.08), (0, sy, 1.50), mats["steel"], name="rack")
    b.box((0.10, 1.85, 0.04), (-0.28, 0.15, 1.56), mats["ski_red"], name="ski1")
    b.box((0.10, 1.85, 0.04), (-0.14, 0.15, 1.56), mats["ski_red"], name="ski2")
    b.box((0.10, 1.72, 0.04), (0.24, 0.15, 1.56), mats["ski_teal"], name="ski3")
    b.box((0.10, 1.72, 0.04), (0.38, 0.15, 1.56), mats["ski_teal"], name="ski4")
    b.export(filename)


def build_lada_niva(mats):
    b = AssetBuilder("lada_niva")
    mustard = mats["lada_mustard"]
    b.box((1.68, 3.74, 0.66), (0, 0, 0.70), mustard, bevel=0.06, name="lower")
    b.box((1.58, 2.28, 0.64), (0, 0.52, 1.32), mustard, bevel=0.06, name="cabin")
    b.box((1.42, 0.08, 0.48), (0, -0.64, 1.30), mats["glass_dark"], rot=(0.30, 0, 0), name="ws")
    b.box((1.40, 0.08, 0.48), (0, 1.66, 1.30), mats["glass_dark"], rot=(-0.18, 0, 0), name="rw")
    b.box((1.61, 1.96, 0.42), (0, 0.54, 1.30), mats["glass_dark"], name="sw")
    b.box((1.48, 2.08, 0.10), (0, 0.54, 1.67), mats["snow"], bevel=0.04, name="roofsnow")
    b.box((1.72, 0.18, 0.15), (0, -1.91, 0.46), mats["steel"], bevel=0.03, name="fb")
    b.box((1.72, 0.18, 0.15), (0, 1.91, 0.46), mats["steel"], bevel=0.03, name="rb")
    b.box((1.22, 0.08, 0.28), (0, -1.86, 0.78), mats["concrete_dark"], name="grille")
    for sx in (-0.54, 0.54):
        b.cyl(0.12, 0.12, 0.08, (sx, -1.88, 0.80), mats["headlight"], segs=12, rot=(math.pi / 2, 0, 0), name="hl")
        b.box((0.28, 0.06, 0.16), (sx, 1.88, 0.74), mats["taillight"], name="tl")
    # Chunky 4x4 tires + rear spare tire
    for sx in (-0.82, 0.82):
        for sy in (-1.16, 1.16):
            b.wheel(0.38, 0.26, (sx, sy, 0.38), mats["rubber"], mats["steel"])
    b.wheel(0.34, 0.22, (0.0, 2.00, 1.02), mats["rubber"], mats["steel"], rot=(math.pi / 2, 0, 0), name="spare")
    # Roof cargo rack
    b.box((1.42, 1.65, 0.07), (0, 0.52, 1.78), mats["steel"], name="rack")
    b.box((0.12, 1.8, 0.05), (-0.3, 0.52, 1.84), mats["ski_mustard"], name="ski")
    b.export("lada_niva.glb")


def build_trabant(mats):
    b = AssetBuilder("trabant")
    mint = mats["trabant_mint"]
    b.box((1.52, 3.55, 0.56), (0, 0, 0.54), mint, bevel=0.09, name="body")
    b.box((1.38, 1.82, 0.56), (0, 0.20, 1.08), mint, bevel=0.08, name="cabin")
    b.box((1.40, 1.76, 0.10), (0, 0.20, 1.38), mats["cream"], bevel=0.04, name="whiteroof")
    b.box((1.24, 0.08, 0.42), (0, -0.70, 1.08), mats["glass_dark"], rot=(0.24, 0, 0), name="ws")
    b.box((1.41, 1.46, 0.38), (0, 0.20, 1.08), mats["glass_dark"], name="sw")
    b.box((1.58, 0.16, 0.13), (0, -1.80, 0.35), mats["chrome"], bevel=0.03, name="fb")
    b.box((1.58, 0.16, 0.13), (0, 1.80, 0.35), mats["chrome"], bevel=0.03, name="rb")
    b.box((0.92, 0.08, 0.22), (0, -1.76, 0.56), mats["concrete_dark"], name="grille")
    for sx in (-0.54, 0.54):
        b.cyl(0.12, 0.12, 0.10, (sx, -1.75, 0.62), mats["headlight"], segs=12, rot=(math.pi / 2, 0, 0), name="hl")
        b.box((0.18, 0.06, 0.20), (sx, 1.76, 0.58), mats["taillight"], name="tl")
    for sx in (-0.72, 0.72):
        for sy in (-1.08, 1.08):
            b.wheel(0.29, 0.20, (sx, sy, 0.29), mats["rubber"], mats["cream"])
    b.export("trabant_car.glb")


def build_ikarus_bus(mats):
    b = TintedBuilder("ikarus_bus", dict(mats, paint=vertex_material("BusPaint", roughness=0.52)))
    ink = b.paint("#1a2631")
    ochre = mats["bus_ochre"]
    b.box((2.50, 10.90, 1.15), (0, 0, 1.08), ochre, bevel=0.08, name="lower")
    b.box((2.54, 10.94, 0.20), (0, 0, 1.32), mats["crimson"], name="stripe")
    # Panoramic upper glass band with warm lit interior
    b.box((2.48, 10.82, 1.16), (0, 0, 2.22), mats["win_warm"], bevel=0.04, name="winband")
    # Cream window pillars
    for py in np.linspace(-4.8, 4.8, 7):
        for sx in (-1.24, 1.24):
            b.box((0.08, 0.22, 1.18), (sx, float(py), 2.22), mats["cream"], name="pillar")
    b.box((2.50, 10.86, 0.30), (0, 0, 2.94), mats["cream"], bevel=0.06, name="roof")
    b.box((2.32, 10.20, 0.16), (0, 0, 3.16), mats["snow"], bevel=0.06, name="roofsnow")
    # Front fascia & destination box
    b.box((2.32, 0.10, 0.42), (0, -5.45, 0.78), ink, name="grille")
    for z in (0.66, 0.78, 0.90):
        b.box((1.1, 0.03, 0.04), (0, -5.52, z), mats["steel"])
    b.box((2.42, 0.08, 1.16), (0, -5.42, 2.22), b.paint("#32546a"))
    b.box((0.075, 0.06, 1.16), (0, -5.48, 2.22), ink)
    b.box((2.27, 0.13, 0.51), (0, -5.46, 2.92), ink, name="dest")
    b.lettering("20  GARA", (0, -5.54, 2.92), 2.03, 0.37, "#ffe9a4")
    # Two folding doors on the kerb side.
    for y in (-4.41, 0.06):
        b.box((0.10, 1.32, 2.31), (-1.30, y, 1.62), ink)
        for dy in (-0.30, 0.30):
            b.box((0.055, 0.53, 2.14), (-1.37, y + dy, 1.62), mats["cream"])
            b.box((0.035, 0.40, 1.00), (-1.41, y + dy, 2.07), b.paint("#32546a"))
    for sx in (-0.82, 0.82):
        b.cyl(0.14, 0.14, 0.10, (sx, -5.47, 0.78), mats["headlight"], segs=12, rot=(math.pi / 2, 0, 0), name="hl")
        b.box((0.30, 0.08, 0.22), (sx, 5.46, 0.90), mats["taillight"], name="tl")
    b.box((2.58, 0.24, 0.22), (0, -5.52, 0.48), mats["steel"], bevel=0.04, name="fb")
    b.box((2.58, 0.24, 0.22), (0, 5.52, 0.48), mats["steel"], bevel=0.04, name="rb")
    # 6 heavy bus tires (single front, double-thick rear)
    for sx in (-1.18, 1.18):
        b.wheel(0.52, 0.34, (sx, -3.20, 0.52), mats["rubber"], mats["steel"])
        b.wheel(0.52, 0.48, (sx * 0.96, 2.25, 0.52), mats["rubber"], mats["steel"])
        b.wheel(0.52, 0.34, (sx, 3.65, 0.52), mats["rubber"], mats["steel"])
    # Roof ski luggage cage
    for sx in (-0.95, 0.95):
        b.box((0.08, 5.6, 0.28), (sx, 0.4, 3.30), mats["steel"], name="cage")
    b.box((1.95, 0.08, 0.28), (0, -2.36, 3.30), mats["steel"], name="cagef")
    b.box((1.95, 0.08, 0.28), (0, 3.16, 3.30), mats["steel"], name="cager")
    for x, color in [(-0.49, "#b01b27"), (0.46, "#127566")]:
        for dx in (-0.135, 0.135):
            b.box((0.22, 2.36, 0.08), (x + dx, -0.69, 3.28), b.paint(color))
            b.box((0.21, 0.38, 0.11), (x + dx, -0.71, 3.36), ink)
        b.box((0.77, 1.10, 0.54), (x, 1.68, 3.51), b.paint(color), bevel=0.07, segs=1)
        for offset in (-0.32, 0.32):
            b.box((0.78, 0.075, 0.55), (x, 1.68 + offset, 3.51), b.paint("#efca7f"))
    b.export("ikarus_bus.glb")


def build_tractor_plow(mats):
    b = AssetBuilder("tractor_plow")
    org = mats["tractor_orange"]
    # Engine hood + chassis
    b.box((1.45, 2.40, 0.88), (0, -0.45, 1.12), org, bevel=0.06, name="hood")
    b.box((1.85, 3.55, 0.38), (0, 0.20, 0.65), mats["concrete_dark"], name="chassis")
    # Tall retro cab
    b.box((1.65, 1.55, 1.55), (0, 0.95, 1.90), org, bevel=0.05, name="cab")
    b.box((1.68, 1.32, 0.95), (0, 0.95, 2.02), mats["glass_dark"], name="cabglass")
    b.box((1.72, 1.62, 0.14), (0, 0.95, 2.74), mats["snow"], bevel=0.05, name="cabsnow")
    # Amber warning beacon on roof
    b.cyl(0.13, 0.11, 0.26, (0, 0.95, 2.94), mats["beacon"], segs=12, name="beacon")
    # Exhaust pipe
    b.cyl(0.07, 0.07, 1.15, (0.58, -0.95, 1.88), mats["steel"], segs=10, name="exhaust")
    # Curved front snowplow blade + hydraulic arms
    b.box((0.14, 1.35, 0.14), (-0.55, -2.05, 0.58), mats["steel"], name="arm_l")
    b.box((0.14, 1.35, 0.14), (0.55, -2.05, 0.58), mats["steel"], name="arm_r")
    b.box((3.25, 0.24, 0.98), (0, -2.68, 0.56), mats["steel"], rot=(0.24, 0, -0.14), bevel=0.04, name="blade")
    b.box((3.22, 0.22, 0.20), (0, -2.62, 1.06), mats["snow"], rot=(0.24, 0, -0.14), bevel=0.05, name="bladesnow")
    # Oversized rear wheels & smaller front wheels
    for sx in (-1.05, 1.05):
        b.wheel(0.84, 0.46, (sx, 0.95, 0.84), mats["rubber"], mats["cream"])
        b.wheel(0.46, 0.28, (sx * 0.88, -1.18, 0.46), mats["rubber"], mats["cream"])
    for sx in (-0.48, 0.48):
        b.cyl(0.11, 0.11, 0.08, (sx, -1.68, 1.25), mats["headlight"], segs=10, rot=(math.pi / 2, 0, 0), name="hl")
    b.export("tractor_plow.glb")
