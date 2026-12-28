"""Lodges, lifts and landmarks."""

import math
import random

import numpy as np

from .geometry import AssetBuilder


def build_kiosk_mici(mats):
    b = AssetBuilder("kiosk_mici")
    # Stone plinth + timber body
    b.box((4.40, 3.30, 0.35), (0, 0, 0.175), mats["stone"], bevel=0.03, name="plinth")
    b.box((4.10, 3.00, 2.55), (0, 0, 1.62), mats["wood"], bevel=0.04, name="walls")
    # Warm glowing serving window + wooden counter facing -Y
    b.box((3.20, 0.14, 1.05), (0, -1.50, 1.72), mats["win_warm"], name="window")
    b.box((3.65, 0.65, 0.12), (0, -1.78, 1.15), mats["wood_dark"], bevel=0.02, name="counter")
    # Red & white striped slanted awning
    b.box((4.35, 1.55, 0.12), (0, -2.02, 2.45), mats["awning"], rot=(0.35, 0, 0), bevel=0.02, name="awning")
    # Pitched snow-draped roof
    roof_pts = [(-1.85, 2.85), (1.85, 2.85), (0.0, 3.72)]
    b.prism_x(roof_pts, 4.75, (0, 0, 0), mats["wood_dark"], bevel=0.03, name="roof")
    snow_pts = [(-1.90, 2.94), (1.90, 2.94), (0.0, 3.92)]
    b.prism_x(snow_pts, 4.82, (0, 0, 0.08), mats["snow"], bevel=0.05, name="roofsnow")
    # Signboard "MICI & VIN FIERT" above awning
    b.box((3.65, 0.14, 1.05), (0, -1.62, 3.45), mats["wood_dark"], bevel=0.02, name="signback")
    b.sign_panel(3.50, 0.96, (0, -1.71, 3.45), mats["sign_mici"], name="signface")
    # Metal grill smokestack
    b.cyl(0.18, 0.16, 1.80, (1.42, 0.60, 4.15), mats["steel"], segs=12, name="chimney")
    b.cyl(0.32, 0.04, 0.22, (1.42, 0.60, 5.15), mats["steel"], segs=12, name="cap")
    b.export("kiosk_mici.glb")


def build_cabana_lodge(mats):
    b = AssetBuilder("cabana_lodge")
    # Stone basement foundation + porch deck
    b.box((10.4, 9.2, 2.2), (0, 0, 1.1), mats["stone"], bevel=0.06, uv_scale=0.25, name="stonebase")
    b.box((10.6, 2.4, 0.35), (0, -5.6, 0.175), mats["wood_dark"], bevel=0.04, name="porch")
    for s in range(3):
        b.box((4.4, 0.45, 0.14), (0, -6.9 - s * 0.42, 0.30 - s * 0.11), mats["wood"], name="step")
    # Upper stacked timber cabin body
    b.box((9.8, 8.6, 3.2), (0, 0, 3.8), mats["wood"], bevel=0.05, uv_scale=0.28, name="timber")
    # Second floor balcony facing -Y with railing
    b.box((8.6, 1.65, 0.22), (0, -5.05, 2.45), mats["wood_dark"], bevel=0.03, name="balcony")
    b.box((8.6, 0.14, 0.95), (0, -5.80, 3.00), mats["wood_dark"], name="rail")
    for px in (-4.1, -2.0, 2.0, 4.1):
        b.box((0.26, 0.26, 2.45), (px, -5.65, 1.32), mats["wood_dark"], name="post")
    # Steep Carpathian gable roof + thick snow pillow overhang
    roof_pts = [(-5.8, 5.2), (0.0, 8.8), (5.8, 5.2)]
    b.prism_y(roof_pts, 10.6, (0, -0.35, 0), mats["wood_dark"], bevel=0.04, name="roof")
    snow_pts = [(-5.95, 5.38), (0.0, 9.25), (5.95, 5.38)]
    b.prism_y(snow_pts, 10.75, (0, -0.35, 0.16), mats["snow"], bevel=0.10, name="roofsnow")
    # Warm glowing windows on front, back, and sides
    for wx in (-2.9, 0.0, 2.9):
        b.box((1.55, 0.12, 1.35), (wx, -4.32, 3.85), mats["win_warm"], name="fw")
        b.box((1.55, 0.12, 1.35), (wx, 4.32, 3.85), mats["win_warm"], name="bw")
    b.box((1.70, 0.14, 1.95), (0, -4.62, 1.18), mats["wood_dark"], name="door")
    for wx in (-3.0, 3.0):
        b.box((1.45, 0.14, 1.25), (wx, -4.62, 1.35), mats["win_warm"], name="lw")
    for wy in (-2.2, 2.2):
        for sx in (-4.92, 4.92):
            b.box((0.12, 1.50, 1.30), (sx, wy, 3.85), mats["win_warm"], name="sw")
    # Stone chimney + snow rim
    b.box((1.35, 1.35, 4.0), (2.8, 1.8, 7.6), mats["stone"], bevel=0.05, name="chimney")
    b.box((1.55, 1.55, 0.25), (2.8, 1.8, 9.7), mats["snow"], bevel=0.06, name="chimsnow")
    b.export("cabana_lodge.glb")


def build_hotel_panelak(mats):
    b = AssetBuilder("hotel_panelak")
    rng = random.Random(1984)
    # Grand brutalist podium + lobby glass facade
    b.box((18.6, 12.6, 3.2), (0, 0, 1.6), mats["concrete_dark"], bevel=0.08, uv_scale=0.18, name="podium")
    b.box((16.4, 12.75, 2.2), (0, 0, 1.35), mats["win_warm"], name="lobbyglass")
    # Wide modernist entrance canopy overhanging -Y
    b.box((10.4, 3.4, 0.45), (0, -7.8, 3.3), mats["concrete"], bevel=0.06, name="canopy")
    b.box((10.2, 3.2, 0.24), (0, -7.8, 3.65), mats["snow"], bevel=0.06, name="canopysnow")
    for px in (-4.4, 4.4):
        b.box((0.55, 0.55, 3.3), (px, -9.1, 1.65), mats["concrete_dark"], name="cpillar")
    # Main 13m precast concrete tower slab
    b.box((17.8, 11.4, 12.8), (0, 0.2, 9.6), mats["concrete"], bevel=0.09, uv_scale=0.18, name="tower")
    # Vertical architectural concrete fins on front and back
    for fx in np.linspace(-8.4, 8.4, 7):
        b.box((0.46, 1.35, 12.9), (float(fx), -5.65, 9.6), mats["concrete_dark"], bevel=0.03, name="finf")
        b.box((0.46, 0.90, 12.9), (float(fx), 6.05, 9.6), mats["concrete_dark"], bevel=0.03, name="finb")
    # Stepped recessed balconies & warm/dim checkerboard windows (4 floors x 6 bays)
    for fl in range(4):
        fz = 4.9 + fl * 2.95
        for col in range(6):
            cx = -7.0 + col * 2.8
            lit = rng.random() < 0.62
            wmat = mats["win_warm"] if lit else mats["win_dim"]
            b.box((2.15, 0.14, 1.65), (cx, -5.54, fz + 0.15), wmat, name="wf")
            b.box((2.15, 0.14, 1.65), (cx, 5.94, fz + 0.15), wmat, name="wb")
            # Balcony slab & railing
            b.box((2.40, 1.15, 0.20), (cx, -6.10, fz - 0.82), mats["concrete"], name="bal")
            b.box((2.40, 0.12, 0.72), (cx, -6.62, fz - 0.36), mats["steel"], name="balr")
            b.box((2.32, 0.95, 0.12), (cx, -6.12, fz - 0.66), mats["snow"], bevel=0.03, name="bals")
    # Flat parapet roof + heavy snow drift + mechanical penthouse
    b.box((18.4, 12.0, 0.75), (0, 0.2, 16.3), mats["concrete_dark"], bevel=0.05, name="parapet")
    b.box((17.6, 11.2, 0.35), (0, 0.2, 16.65), mats["snow"], bevel=0.08, name="roofsnow")
    b.box((6.2, 4.4, 2.2), (3.4, 1.4, 17.6), mats["concrete_dark"], bevel=0.05, name="mech")
    # Rooftop illuminated retro hotel billboard
    b.box((0.28, 0.28, 3.0), (-3.8, -4.6, 17.6), mats["steel"], name="sp1")
    b.box((0.28, 0.28, 3.0), (1.8, -4.6, 17.6), mats["steel"], name="sp2")
    b.box((6.8, 0.28, 2.95), (-1.0, -4.72, 18.2), mats["concrete_dark"], bevel=0.03, name="sback")
    b.sign_panel(6.45, 2.65, (-1.0, -4.88, 18.2), mats["sign_hotel"], name="sface")
    b.export("hotel_panelak.glb")


def build_grand_arch(mats):
    b = AssetBuilder("grand_arch")
    # Two slanted brutalist concrete pylons framing a huge 16m central clear opening
    for sx in (-1, 1):
        pts = [(sx * 12.6, 0.0), (sx * 10.6, 0.0), (sx * 8.2, 11.6), (sx * 10.1, 11.6)]
        b.prism_y(pts if sx > 0 else list(reversed(pts)), 2.8, (0, 0, 0), mats["concrete"], bevel=0.06, name="pylon")
        b.box((3.2, 3.4, 0.8), (sx * 11.5, 0, 0.4), mats["concrete_dark"], bevel=0.05, name="foot")
        # Crimson ceremonial vertical banners hanging on inside edges
        b.box((1.35, 0.14, 5.2), (sx * 8.85, -1.55, 7.6), mats["sign_red"], name="banner")
        b.box((1.35, 0.16, 0.35), (sx * 8.85, -1.57, 5.0), mats["gold"], name="btrim")
    # Overhead steel truss beam & banner sign
    b.box((22.4, 2.4, 2.2), (0, 0, 11.1), mats["concrete_dark"], bevel=0.05, name="beam")
    b.box((22.6, 2.6, 0.36), (0, 0, 12.35), mats["snow"], bevel=0.08, name="beamsnow")
    b.box((12.8, 0.24, 3.3), (0, -1.35, 11.1), mats["sign_red"], bevel=0.04, name="sframe")
    b.sign_panel(12.2, 3.0, (0, -1.50, 11.1), mats["sign_arch"], name="sface")
    # Central glowing golden winter emblem above the arch
    b.cyl(1.45, 1.45, 0.32, (0, -0.2, 13.7), mats["neon_gold"], segs=8, rot=(math.pi / 2, 0, 0), name="emblem")
    b.export("grand_arch.glb")


def build_gondola_tower(mats):
    b = AssetBuilder("gondola_tower")
    b.box((3.8, 3.8, 1.1), (0, 0, 0.55), mats["concrete"], bevel=0.06, name="base")
    for sx in (-1, 1):
        b.box((0.52, 0.52, 13.5), (sx * 1.15, 0, 7.2), mats["steel"], rot=(0, sx * 0.05, 0), name="leg")
    for hz in (3.0, 6.2, 9.4, 12.2):
        b.box((2.6, 0.30, 0.28), (0, 0, hz), mats["steel"], name="brace")
    # Cross-arm carrying pulley batteries
    b.box((9.6, 0.55, 0.55), (0, 0, 13.6), mats["steel"], bevel=0.04, name="arm")
    for sx in (-4.4, 4.4):
        b.box((0.85, 2.2, 0.45), (sx, 0, 13.3), mats["steel"], name="sheave")
        b.cyl(0.32, 0.32, 0.20, (sx, -0.7, 13.1), mats["rubber"], segs=12, rot=(0, math.pi / 2, 0), name="pulley")
        b.cyl(0.32, 0.32, 0.20, (sx, 0.7, 13.1), mats["rubber"], segs=12, rot=(0, math.pi / 2, 0), name="pulley2")
    b.cyl(0.14, 0.14, 0.30, (0, 0, 14.15), mats["beacon"], segs=10, name="beacon")
    b.export("gondola_tower.glb")


def build_gondola_cabin(mats):
    b = AssetBuilder("gondola_cabin")
    # Origin at bottom center of cabin body
    b.box((2.35, 2.15, 1.08), (0, 0, 0.58), mats["crimson"], bevel=0.14, name="lower")
    b.box((2.38, 2.18, 0.16), (0, 0, 1.12), mats["cream"], name="belt")
    b.box((2.28, 2.08, 1.12), (0, 0, 1.72), mats["win_warm"], bevel=0.10, name="glass")
    b.box((2.25, 2.05, 0.26), (0, 0, 2.34), mats["cream"], bevel=0.10, name="roof")
    b.box((1.95, 1.75, 0.14), (0, 0, 2.52), mats["snow"], bevel=0.06, name="roofsnow")
    # Overhead hanger arm
    b.cyl(0.08, 0.08, 1.95, (0, 0, 3.35), mats["steel"], segs=10, name="hanger")
    b.box((0.55, 0.90, 0.26), (0, 0, 4.35), mats["steel"], name="grip")
    b.export("gondola_cabin.glb")


def build_gazebo(mats):
    b = AssetBuilder("prop_gazebo")
    # Octagonal timber deck
    b.cyl(4.1, 4.2, 0.55, (0, 0, 0.275), mats["wood_dark"], segs=8, smooth=False, name="deck")
    for i in range(8):
        ang = i * (2 * math.pi / 8.0) + math.pi / 8.0
        px = math.cos(ang) * 3.45
        py = math.sin(ang) * 3.45
        b.cyl(0.14, 0.14, 3.35, (px, py, 2.20), mats["wood"], segs=10, name=f"col{i}")
        # Decorative hanging string bulb glow
        bx = math.cos(ang) * 3.55
        by = math.sin(ang) * 3.55
        b.sphere(0.15, (bx, by, 3.58), mats["neon_gold"], segs=8, rings=6, name=f"bulb{i}")
    # Timber railing ring (leave wide opening on front -Y)
    for i in range(8):
        ang = i * (2 * math.pi / 8.0)
        if abs(ang - 1.5 * math.pi) < 0.45:
            continue
        rx = math.cos(ang) * 3.30
        ry = math.sin(ang) * 3.30
        b.box((2.55, 0.14, 0.85), (rx, ry, 0.98), mats["wood"], rot=(0, 0, ang + math.pi / 2), name=f"rail{i}")
    # Steep octagonal roof + thick snow cupola
    b.cyl(4.55, 0.45, 2.25, (0, 0, 4.88), mats["crimson"], segs=8, smooth=False, name="roof")
    b.cyl(4.65, 0.35, 1.95, (0, 0, 5.15), mats["snow"], segs=8, smooth=False, name="roofsnow")
    b.cyl(0.28, 0.04, 0.85, (0, 0, 6.45), mats["gold"], segs=8, name="finial")
    b.export("prop_gazebo.glb")


def build_hottub(mats):
    def vertical_staves(obj):
        for loop in obj.data.uv_layers.active.data:
            loop.uv = (loop.uv.y, loop.uv.x)

    b = AssetBuilder("prop_hottub")
    # Traditional Romanian wooden ciubar with submerged wood stove, flue pipe, stairs and foot tub.
    b.cyl(1.58, 1.58, 0.06, (0, 0, 0.03), mats["wood_dark"], segs=20, smooth=False, name="plinth")
    vertical_staves(
        b.cyl(1.52, 1.66, 1.34, (0, 0, 0.73), mats["wood"], segs=20, smooth=False, uv_scale=0.65, name="tub")
    )
    b.cyl(1.55, 1.55, 0.06, (0, 0, 1.388), mats["hot_water"], segs=20, name="water")

    for hz in (0.20, 0.74, 1.24):
        r = 1.52 + (1.66 - 1.52) * ((hz - 0.06) / 1.34) + 0.024
        b.cyl(r, r, 0.055, (0, 0, hz), mats["steel"], segs=20, name="hoop")
        lx, ly = math.cos(-0.62) * (r + 0.03), math.sin(-0.62) * (r + 0.03)
        b.box((0.10, 0.14, 0.08), (lx, ly, hz), mats["steel"], rot=(0, 0, -0.62), name="lug")

    # Polygonal overhanging drink-shelf rim with radial corbel brackets and snow patches.
    rim_segs = 12
    for i in range(rim_segs):
        ang = i * (2 * math.pi / rim_segs)
        rx, ry = math.cos(ang) * 1.63, math.sin(ang) * 1.63
        rot_z = ang + math.pi / 2
        b.box((0.94, 0.32, 0.07), (rx, ry, 1.435), mats["wood_dark"], rot=(0, 0, rot_z), bevel=0.015, name=f"rim{i}")
        if i not in (0, 9):
            bx, by = math.cos(ang) * 1.68, math.sin(ang) * 1.68
            b.box((0.08, 0.18, 0.26), (bx, by, 1.29), mats["wood_dark"], rot=(0.34, 0, rot_z), name=f"br{i}")
        if i in (1, 2, 4, 5, 6, 7):
            b.box((0.84, 0.26, 0.06), (rx * 1.01, ry * 1.01, 1.49), mats["snow"], rot=(0, 0, rot_z), bevel=0.025, name=f"rs{i}")

    # Submerged wood-burning stove, protective wooden bather baffle and tall stovepipe chimney.
    b.box((0.98, 0.07, 0.26), (-0.42, 0.56, 1.42), mats["wood_dark"], rot=(0, 0, 0.38), name="baffle1")
    b.box((0.07, 0.72, 0.26), (0.04, 0.88, 1.42), mats["wood_dark"], rot=(0, 0, 0.38), name="baffle2")
    b.box((0.62, 0.46, 0.14), (-0.54, 0.96, 1.44), mats["steel"], rot=(0, 0, 0.38), bevel=0.02, name="stove")
    b.box((0.30, 0.26, 0.06), (-0.36, 0.88, 1.53), mats["steel"], rot=(0, 0, 0.38), bevel=0.01, name="lid")
    b.box((0.12, 0.04, 0.06), (-0.36, 0.88, 1.58), mats["chrome"], rot=(0, 0, 0.38), name="handle")
    b.cyl(0.095, 0.092, 1.24, (-0.68, 1.04, 2.08), mats["steel"], segs=12, name="flue_lo")
    b.cyl(0.106, 0.106, 0.08, (-0.68, 1.04, 2.70), mats["chrome"], segs=12, name="flue_collar")
    b.cyl(0.090, 0.086, 0.96, (-0.68, 1.04, 3.18), mats["steel"], segs=12, name="flue_hi")
    b.cyl(0.19, 0.03, 0.12, (-0.68, 1.04, 3.74), mats["steel"], segs=12, name="flue_cap")

    # Charred vertical-plank side housing box on the right flank (+X).
    vertical_staves(
        b.box((0.46, 0.78, 1.22), (1.80, 0.06, 0.61), mats["wood"], bevel=0.02, uv_scale=0.65, name="sidebox")
    )
    b.box((0.52, 0.84, 0.06), (1.81, 0.06, 1.25), mats["wood_dark"], bevel=0.015, name="sidelid")
    b.box((0.48, 0.78, 0.05), (1.81, 0.06, 1.30), mats["snow"], bevel=0.02, name="sidesnow")

    # Angled 3-step wooden front stairs (-Y), left handrail and round stave foot-rinse basin.
    vertical_staves(
        b.cyl(0.55, 0.58, 0.28, (0, -2.38, 0.14), mats["wood"], segs=16, smooth=False, uv_scale=0.8, name="foottub")
    )
    b.cyl(0.585, 0.585, 0.04, (0, -2.38, 0.10), mats["steel"], segs=16, name="foothoop")
    b.cyl(0.50, 0.50, 0.08, (0, -2.38, 0.25), mats["snow"], segs=16, name="footsnow")

    for sx in (-0.42, 0.42):
        b.box((0.08, 1.38, 0.13), (sx, -1.96, 0.75), mats["wood_dark"], rot=(0.89, 0, 0), name="stringer")
        b.box((0.08, 0.09, 0.82), (sx, -1.54, 1.52), mats["wood_dark"], name="top_post")
    for step_y, step_z in ((-2.24, 0.42), (-1.95, 0.75), (-1.66, 1.08)):
        b.box((0.80, 0.26, 0.06), (0, step_y, step_z), mats["wood_dark"], bevel=0.01, name="tread")
        b.box((0.74, 0.20, 0.045), (0, step_y - 0.01, step_z + 0.045), mats["snow"], bevel=0.02, name="treadsnow")
    b.box((0.08, 0.08, 0.94), (-0.42, -2.34, 0.62), mats["wood_dark"], name="rail_post")
    b.box((0.08, 1.24, 0.08), (-0.42, -1.94, 1.50), mats["wood_dark"], rot=(0.79, 0, 0), name="handrail")
    b.box((0.065, 1.18, 0.045), (-0.42, -1.94, 1.55), mats["snow"], rot=(0.79, 0, 0), bevel=0.018, name="railsnow")
    b.export("prop_hottub.glb")


def build_palace_finale(mats):
    b = AssetBuilder("palace_finale")
    # Monumental 36m wide x 28m deep x 20m tall Palatul Sporturilor de Iarna '84
    # Sweeping ceremonial entrance plinth & steps facing -Y
    b.box((36.0, 26.0, 2.4), (0, 1.0, 1.2), mats["concrete_dark"], bevel=0.10, uv_scale=0.14, name="plinth")
    for s in range(5):
        b.box((28.0 - s * 1.2, 1.2, 0.36), (0, -12.6 - s * 0.9, 2.15 - s * 0.42), mats["concrete"], bevel=0.04, name=f"step{s}")
    # Main monumental hall body
    b.box((32.0, 21.0, 11.2), (0, 2.0, 8.0), mats["concrete"], bevel=0.12, uv_scale=0.14, name="hall")
    # Wide warm floodlit glass portico atrium
    b.box((22.0, 1.2, 8.6), (0, -8.5, 6.8), mats["win_warm"], name="atrium")
    b.box((28.0, 1.0, 7.6), (0, 12.6, 6.8), mats["win_warm"], name="backglass")
    # Rhythmic monumental fluted concrete colonnade across the front (-Y)
    for px in np.linspace(-14.5, 14.5, 10):
        b.cyl(0.68, 0.56, 11.4, (float(px), -10.8, 8.1), mats["concrete"], segs=12, smooth=False, name="col")
        b.box((1.65, 1.65, 0.55), (float(px), -10.8, 2.65), mats["concrete_dark"], name="colbase")
    # Sweeping cantilevered frieze roof overhang
    b.box((37.4, 25.6, 1.85), (0, 0.6, 14.3), mats["concrete_dark"], bevel=0.10, name="frieze")
    b.box((36.6, 24.8, 0.55), (0, 0.6, 15.45), mats["snow"], bevel=0.14, name="roofsnow")
    # Crimson ceremonial banners hanging from the frieze
    for bx in (-11.6, -5.8, 5.8, 11.6):
        b.box((2.1, 0.18, 6.8), (bx, -12.35, 10.6), mats["sign_red"], name="banner")
        b.box((2.1, 0.22, 0.45), (bx, -12.38, 7.2), mats["gold"], name="btrim")
    # Grand front congress banner sign
    b.box((14.8, 0.35, 3.8), (0, -12.38, 14.9), mats["sign_red"], bevel=0.05, name="sback")
    b.sign_panel(14.0, 3.4, (0, -12.58, 14.9), mats["sign_palat"], name="sface")
    # Colossal faceted glowing glass skylight dome
    b.sphere(9.4, (0, 1.6, 14.6), mats["glass_dome"], segs=16, rings=10, scale=(1.05, 0.92, 0.72), smooth=False, name="dome")
    # Structural gold ribs over dome
    for i in range(4):
        ang = i * math.pi / 4.0
        b.box((19.8, 0.45, 0.45), (0, 1.6, 19.6), mats["gold"], rot=(0, 0, ang), name=f"rib{i}")
    # Rooftop beacon mast
    b.cyl(0.24, 0.12, 3.6, (0, 1.6, 22.8), mats["gold"], segs=10, name="spire")
    b.sphere(0.55, (0, 1.6, 24.8), mats["neon_gold"], segs=12, rings=8, name="orb")
    b.export("palace_finale.glb")
