"""Trees, street furniture, bystanders and trophies."""

import math
import random

from .geometry import AssetBuilder


def build_spruce(mats, height, tiers, filename):
    b = AssetBuilder("spruce")
    rng = random.Random(int(height * 100) + tiers * 17)
    trunk_r = height * 0.045
    b.cyl(trunk_r * 1.3, trunk_r * 0.30, height * 0.88, (0, 0, height * 0.44), mats["bark"], segs=10, name="trunk")
    base_z = height * 0.15
    usable_h = height * 0.80
    for i in range(tiers):
        t = i / max(1, tiers - 1)
        z = base_z + t * usable_h
        r = height * (0.29 * (1.0 - t * 0.72))
        n_boughs = 7 if i < tiers - 2 else 5
        base_ang = rng.random() * math.pi * 2.0
        pmat = mats["pine"] if i % 2 == 0 else mats["pine_dark"]
        # Organic drooping multi-lobed Norway spruce boughs with irregular lengths & snow pillows!
        for k in range(n_boughs):
            ang = base_ang + (k / n_boughs) * math.pi * 2.0 + rng.uniform(-0.18, 0.18)
            blen = r * rng.uniform(0.84, 1.24)
            bw = blen * rng.uniform(0.46, 0.62)
            bh = height * (0.095 - t * 0.038)
            droop = rng.uniform(0.32, 0.48)
            px = math.cos(ang) * blen * 0.46
            py = math.sin(ang) * blen * 0.46
            pz = z - blen * 0.14
            rot = (0.0, droop, ang)
            # Dark green pine branch cluster
            b.box((blen, bw, bh), (px, py, pz), pmat, rot=rot, bevel=bh * 0.32, segs=1, smooth=False, name=f"b{i}_{k}")
            # Sculpted fluffy snow cushion resting on top of the outer branch
            b.box(
                (blen * 0.82, bw * 0.82, bh * 0.58),
                (px * 1.08, py * 1.08, pz + bh * 0.58),
                mats["snow"],
                rot=rot,
                bevel=bh * 0.28,
                segs=1,
                smooth=False,
                name=f"s{i}_{k}",
            )
        # Central dark pine core tuft bridging branches naturally
        b.cyl(r * 0.42, r * 0.14, usable_h / tiers * 1.45, (0, 0, z + 0.12), pmat, segs=7, smooth=False, name=f"c{i}")
    # Top spire tuft & snow cap
    b.cyl(height * 0.08, 0.02, height * 0.18, (0, 0, height * 0.93), mats["pine"], segs=7, smooth=False, name="toppine")
    b.cyl(height * 0.055, 0.015, height * 0.12, (0, 0, height * 0.99), mats["snow"], segs=6, smooth=False, name="topsnow")
    b.export(filename)


def build_props(mats):
    # Bench
    b = AssetBuilder("bench")
    for sx in (-0.82, 0.82):
        b.box((0.10, 0.55, 0.46), (sx, 0, 0.23), mats["steel"], name="leg")
        b.box((0.08, 0.10, 0.52), (sx, 0.24, 0.68), mats["steel"], rot=(-0.18, 0, 0), name="bleg")
    for dy in (-0.16, 0.0, 0.16):
        b.box((1.98, 0.13, 0.05), (0, dy, 0.47), mats["wood"], name="seat")
    for dz in (0.66, 0.84):
        b.box((1.98, 0.05, 0.13), (0, 0.23, dz), mats["wood"], rot=(-0.18, 0, 0), name="back")
    b.box((1.92, 0.34, 0.05), (0, -0.02, 0.52), mats["snow"], bevel=0.02, name="snow")
    b.export("prop_bench.glb")

    # Retro curved steel streetlamp
    b = AssetBuilder("lamp")
    b.cyl(0.24, 0.16, 0.65, (0, 0, 0.325), mats["concrete_dark"], segs=10, name="base")
    b.cyl(0.09, 0.06, 5.4, (0, 0, 3.0), mats["steel"], segs=10, name="pole")
    b.box((0.12, 1.35, 0.10), (0, -0.58, 5.65), mats["steel"], rot=(-0.18, 0, 0), name="arm")
    b.cyl(0.32, 0.18, 0.24, (0, -1.16, 5.68), mats["steel"], segs=12, name="shade")
    b.sphere(0.24, (0, -1.16, 5.48), mats["neon_gold"], segs=12, rings=8, name="globe")
    b.export("prop_lamp.glb")

    # Ski Rack packed with colorful 80s skis
    b = AssetBuilder("skirack")
    for sx in (-1.35, 1.35):
        b.box((0.12, 0.12, 1.65), (sx, -0.35, 0.78), mats["wood_dark"], rot=(0.24, 0, 0), name="l1")
        b.box((0.12, 0.12, 1.65), (sx, 0.35, 0.78), mats["wood_dark"], rot=(-0.24, 0, 0), name="l2")
    b.box((2.95, 0.12, 0.14), (0, 0, 1.48), mats["wood"], name="bar")
    b.box((2.95, 0.12, 0.12), (0, -0.25, 0.55), mats["wood"], name="bot")
    colors = [mats["ski_red"], mats["ski_teal"], mats["ski_mustard"], mats["parka_plum"], mats["ski_red"], mats["ski_teal"]]
    for i, sm in enumerate(colors):
        px = -1.05 + i * 0.42
        b.box((0.11, 0.04, 1.88), (px, -0.18, 0.94), sm, rot=(0.12, 0, 0.04), name=f"ski{i}")
    b.export("prop_skirack.glb")

    # 4m Wooden Slatted Ski Fence
    b = AssetBuilder("fence")
    for sx in (-1.85, 0.0, 1.85):
        b.box((0.14, 0.14, 1.25), (sx, 0, 0.625), mats["wood_dark"], name="post")
    for sz in (0.42, 0.90):
        b.box((4.0, 0.08, 0.16), (0, 0, sz), mats["wood"], name="rail")
    b.box((3.95, 0.12, 0.08), (0, 0, 1.02), mats["snow"], bevel=0.03, name="snow")
    b.export("prop_fence.glb")

    # The ramp rises from Blender -Y to +Y, downhill along Bevy -Z.
    b = AssetBuilder("ramp")
    ramp_pts = [(-6.2, 0.0), (6.2, 0.0), (6.2, 3.65)]
    b.prism_x(ramp_pts, 8.2, (0, 0, 0), mats["wood_dark"], bevel=0.04, name="base")
    # Compacted snow deck layer angled along top slope
    deck_len = math.hypot(12.4, 3.65)
    pitch = math.atan2(3.65, 12.4)
    b.box((8.0, deck_len, 0.24), (0, 0, 1.88), mats["snow"], rot=(pitch, 0, 0), bevel=0.06, name="snowdeck")
    # Red & white warning chevron side rails
    for sx in (-4.18, 4.18):
        for k in range(4):
            t = (k + 0.5) / 4.0
            py = -6.2 + t * 12.4
            pz = t * 3.65 + 0.35
            rmat = mats["crimson"] if k % 2 == 0 else mats["cream"]
            b.box((0.20, 2.8, 0.48), (sx, py, pz), rmat, rot=(pitch, 0, 0), name=f"rail{k}")
    b.export("prop_ramp.glb")

    # Resort Billboard (facing -Y uphill)
    def build_bb(sign_mat, fname):
        bb = AssetBuilder("billboard")
        for sx in (-2.5, 2.5):
            bb.box((0.28, 0.28, 5.2), (sx, 0, 2.6), mats["steel"], name="post")
        bb.box((6.8, 0.28, 3.35), (0, -0.14, 4.25), mats["concrete_dark"], bevel=0.04, name="frame")
        bb.sign_panel(6.4, 3.0, (0, -0.30, 4.25), sign_mat, name="face")
        bb.box((6.9, 0.42, 0.22), (0, -0.14, 6.02), mats["snow"], bevel=0.05, name="snow")
        bb.export(fname)

    build_bb(mats["sign_welcome"], "prop_billboard.glb")
    build_bb(mats["sign_congres"], "prop_billboard_congres.glb")


def build_bystander(mats, parka_mat, ski_mat, skin_mat, fur_mat, is_skier, filename):
    b = AssetBuilder("bystander")
    # Boots + chunky 80s ski pants
    for sx in (-0.14, 0.14):
        b.box((0.18, 0.28, 0.16), (sx, -0.04, 0.08), mats["concrete_dark"], bevel=0.03, name="boot")
        b.cyl(0.11, 0.125, 0.64, (sx, 0, 0.46), mats["pants_navy"], segs=10, name="leg")
    # Puffy retro parka torso
    b.sphere(0.32, (0, 0, 1.04), parka_mat, segs=12, rings=8, scale=(1.05, 0.80, 1.18), name="torso")
    # Cozy wool scarf
    b.cyl(0.19, 0.20, 0.12, (0, 0, 1.38), mats["scarf_white"], segs=12, name="scarf")
    # Head + face + goggles
    b.sphere(0.19, (0, 0, 1.56), skin_mat, segs=12, rings=8, name="head")
    if is_skier:
        b.box((0.28, 0.10, 0.10), (0, -0.16, 1.59), mats["neon_gold"], bevel=0.02, name="goggles")
    # Tall furry Eastern-Bloc caciula / ushanka hat!
    b.cyl(0.20, 0.17, 0.26, (0, 0.01, 1.76), fur_mat, segs=12, name="hat")
    # Arms
    if is_skier:
        for sx in (-0.36, 0.36):
            b.cyl(0.08, 0.07, 0.56, (sx, -0.08, 1.06), parka_mat, segs=8, rot=(0.45, -sx * 0.6, 0), name="arm")
            # Ski pole
            b.cyl(0.018, 0.018, 1.22, (sx * 1.32, 0.18, 0.58), mats["steel"], segs=6, rot=(-0.38, 0, 0), name="pole")
        # Retro wooden skis under boots
        for sx in (-0.14, 0.14):
            b.box((0.12, 1.78, 0.035), (sx, -0.08, 0.02), ski_mat, bevel=0.01, name="ski")
            b.box((0.12, 0.24, 0.035), (sx, -1.04, 0.08), ski_mat, rot=(-0.48, 0, 0), name="skitip")
    else:
        # Tourist with a raised arm and a mulled-wine mug
        b.cyl(0.08, 0.07, 0.54, (-0.36, -0.06, 1.12), parka_mat, segs=8, rot=(0.6, 0.35, 0), name="arml")
        b.cyl(0.08, 0.07, 0.52, (0.36, -0.10, 1.26), parka_mat, segs=8, rot=(0.5, -0.8, 0), name="armr")
        b.cyl(0.075, 0.07, 0.16, (-0.42, -0.28, 1.08), mats["crimson"], segs=10, name="mug")
    b.export(filename)


def build_trophies(mats):
    # Stuck ski
    b = AssetBuilder("trophy_ski")
    b.box((0.12, 1.75, 0.04), (0, 0, 0.02), mats["ski_red"], bevel=0.01, name="s")
    b.box((0.12, 0.26, 0.04), (0, -0.94, 0.09), mats["ski_red"], rot=(-0.48, 0, 0), name="st")
    b.export("trophy_ski.glb")

    # Stuck fur caciula hat
    b = AssetBuilder("trophy_hat")
    b.cyl(0.24, 0.19, 0.30, (0, 0, 0.15), mats["fur_brown"], segs=12, name="h")
    b.export("trophy_hat.glb")

    # Stuck chrome car bumper
    b = AssetBuilder("trophy_bumper")
    b.box((1.55, 0.18, 0.16), (0, 0, 0.08), mats["chrome"], bevel=0.03, name="b")
    b.export("trophy_bumper.glb")

    # Stuck wooden timber plank
    b = AssetBuilder("trophy_plank")
    b.box((1.65, 0.28, 0.09), (0, 0, 0.045), mats["wood"], bevel=0.01, name="p")
    b.export("trophy_plank.glb")
