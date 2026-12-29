"""Winter visitors. Blender -Y faces forward. Boots and runners rest at Z = 0."""

import math

from mathutils import Matrix, Vector

from .geometry import AssetBuilder
from .materials import vertex_material


def link(b, a, end, radius, mat, name):
    """Join two centres with a tapered limb or a piece of equipment."""
    start = Vector(a)
    delta = Vector(end) - start
    rotation = delta.to_track_quat("Z", "Y").to_euler()
    b.cyl(radius, radius * 0.88, delta.length, start + delta / 2, mat, segs=8, rot=rotation, name=name)


def head(b, m, y, z, cap, goggles=False, helmet=False):
    b.sphere(0.184, (0, y, z), m["skin_a"], segs=10, rings=6, scale=(1, 0.96, 1.1), name="face")
    if helmet:
        b.sphere(0.217, (0, y + 0.025, z + 0.055), cap, segs=12, rings=7, name="helmet")
    else:
        b.sphere(0.204, (0, y, z + 0.128), cap, segs=10, rings=6, scale=(1, 1, 0.76), name="cap")
        b.cyl(0.21, 0.205, 0.08, (0, y, z + 0.095), m["scarf_white"], segs=12, name="band")
        b.sphere(0.073, (0, y, z + 0.31), cap, segs=8, rings=5, name="pom")
    if goggles:
        b.box((0.335, 0.105, 0.119), (0, y - 0.164, z + 0.02), m["glass_dark"], bevel=0.035, name="goggles")
        b.box((0.115, 0.014, 0.021), (-0.052, y - 0.216, z + 0.04), m["scarf_white"], name="glint")
    else:
        for side in (-1, 1):
            b.sphere(0.021, (side * 0.071, y - 0.159, z), m["pants_navy"], segs=6, rings=4, name="eye")


def arm(b, coat, glove, shoulder, elbow, hand):
    link(b, shoulder, elbow, 0.102, coat, "sleeve")
    link(b, elbow, hand, 0.086, coat, "cuff")
    b.sphere(0.083, hand, glove, segs=8, rings=5, name="mitten")


def standing(b, m, role, coat, cap, small):
    ski = role == "skier"
    walk = role == "walker"
    lean = 0.17 if ski else 0
    for side in (-1, 1):
        x = side * 0.137
        stride = side * 0.19 if walk else 0
        foot = 0.13 if ski else 0.09
        b.box((0.193, 0.32, 0.18), (x, stride - 0.04, foot), m["pants_navy"], bevel=0.035, segs=1, name="boot")
        knee = (x, stride * 0.55 - lean, 0.46)
        link(b, (x, stride, foot), knee, 0.103, m["pants_navy"], "shin")
        link(b, (x, 0.04, 0.82), knee, 0.124, m["pants_navy"], "thigh")
    b.sphere(0.34, (0, -lean * 0.4, 1.04), coat, segs=12, rings=8, scale=(1, 0.78, 1.19),
             rot=(lean, 0, 0), name="coat")
    b.cyl(0.196, 0.207, 0.13, (0, -lean, 1.375), m["scarf_white"], segs=12, name="collar")
    # The yellow hat and two stripes identify all four smaller, faster variants.
    if small:
        for z in (0.984, 1.108):
            stripe = b.cyl(0.348, 0.348, 0.056, (0, 0, 0), cap, segs=12, name="stripe")
            stripe.data.transform(Matrix.Translation((0, -lean * 0.4, 1.04)) @ Matrix.Rotation(lean, 4, "X")
                                  @ Matrix.Translation((0, 0, z - 1.04)) @ Matrix.Diagonal((1, 0.8, 1, 1)))
    if role == "cop":
        officer(b, m)
        return
    head(b, m, -lean - 0.025, 1.56, cap, goggles=ski)
    if walk:
        b.box((0.45, 0.234, 0.51), (0, 0.245, 1.09), m["parka_mustard"], bevel=0.072, name="rucksack")
        b.box((0.39, 0.09, 0.17), (0, 0.36, 1.16), coat, bevel=0.027, name="pocket")
    elif role == "onlooker":
        b.box((0.37, 0.18, 0.21), (0, -0.293, 1.53), m["pants_navy"], bevel=0.02, name="camera")
        b.cyl(0.085, 0.068, 0.14, (0, -0.426, 1.53), m["steel"], segs=10, rot=(math.pi / 2, 0, 0), name="lens")
    elif role == "indoor_tourist":
        b.cyl(0.092, 0.098, 0.2, (-0.25, -0.398, 1.2), m["crimson"], segs=10, name="mug")
        b.cyl(0.095, 0.095, 0.012, (-0.25, -0.398, 1.3), m["fur_brown"], segs=10, name="cocoa")
        b.box((0.34, 0.18, 0.42), (0.45, -0.065, 0.53), m["fur_brown"], bevel=0.03, name="case")
        b.box((0.18, 0.045, 0.11), (0.45, -0.065, 0.78), m["gold"], name="handle")
    for side in (-1, 1):
        shoulder = (side * 0.225, -lean, 1.26)
        elbow = (side * 0.39, 0, 1.02)
        if ski:
            hand = (side * 0.44, -0.36, 1.02)
            link(b, hand, (side * 0.53, 0.44, 0.045), 0.022, m["steel"], "pole")
            x = side * 0.15
            b.box((0.137, 1.86, 0.04), (x, -0.028, 0.02), cap, name="ski")
            b.box((0.137, 0.26, 0.04), (x, -1.07, 0.078), cap, rot=(-0.48, 0, 0), name="tip")
        elif walk:
            hand = (side * 0.37, -side * 0.31, 0.795)
            elbow = (side * 0.36, -side * 0.11, 0.99)
        elif role == "onlooker":
            elbow = (side * 0.39, -0.16, 1.195)
            hand = (side * 0.20, -0.28, 1.48)
        else:
            hand = (-0.34, -0.32, 1.2) if side < 0 else (0.45, -0.065, 0.82)
        arm(b, coat, m["pants_navy"], shoulder, elbow, hand)


def officer(b, m):
    navy, trim = m["pants_navy"], m["scarf_white"]
    b.sphere(0.185, (0, 0, 1.57), m["skin_b"], segs=10, rings=6, name="head")
    for side in (-1, 1):
        b.sphere(0.022, (side * 0.071, -0.162, 1.57), navy, segs=6, rings=4, name="eye")
    b.box((0.157, 0.052, 0.036), (0, -0.161, 1.502), navy, bevel=0.01, segs=1, name="moustache")
    b.cyl(0.172, 0.244, 0.169, (0, 0, 1.768), navy, segs=12, name="peaked_cap")
    b.box((0.318, 0.17, 0.032), (0, -0.157, 1.701), m["glass_dark"], name="visor")
    b.box((0.09, 0.03, 0.084), (0, -0.206, 1.777), m["gold"], name="badge")
    link(b, (-0.21, -0.21, 1.30), (0.235, -0.244, 0.862), 0.044, trim, "crossbelt")
    arm(b, navy, trim, (-0.24, 0, 1.24), (-0.49, 0, 1.39), (-0.58, -0.06, 1.62))
    arm(b, navy, trim, (0.24, 0, 1.24), (0.41, 0, 1.0), (0.3, -0.18, 0.86))
    link(b, (-0.58, -0.06, 1.62), (-0.63, -0.06, 1.94), 0.027, trim, "paddle")
    for radius, depth, material in [(0.157, 0.04, trim), (0.12, 0.052, m["crimson"])]:
        b.cyl(radius, radius, depth, (-0.63, -0.06, 1.95), material, segs=12, rot=(math.pi / 2, 0, 0), name="disc")


def seated(b, m, bob):
    coat = m["parka_teal" if bob else "parka_red"]
    wood, steel, navy = m["fur_brown"], m["steel"], m["pants_navy"]
    for side in (-1, 1):
        x = side * 0.31
        b.box((0.055, 1.8, 0.056), (x, 0, 0.028), steel, name="runner")
        for y in (-0.46, 0.46):
            link(b, (x, y, 0.04), (x, y, 0.24), 0.038, steel if bob else wood, "stay")
        link(b, (x, -0.88, 0.03), (x, -1.105, 0.295), 0.034, steel, "toe")
        if bob:
            b.box((0.11, 1.65, 0.43), (side * 0.38, 0, 0.38), m["ski_red"], bevel=0.045, name="shell")
            b.box((0.118, 1.57, 0.07), (side * 0.38, 0, 0.43), m["cream"], name="stripe")
        else:
            link(b, (x, -1.105, 0.295), (side * 0.28, -0.22, 0.66), 0.018, wood, "rope")
        hip = (side * 0.13, 0.266, 0.34)
        knee = (side * 0.15, -0.16, 0.495)
        link(b, hip, knee, 0.11, navy, "thigh")
        link(b, knee, (side * 0.15, -0.52, 0.33), 0.095, navy, "shin")
        b.box((0.19, 0.19, 0.245), (side * 0.15, -0.56, 0.35), navy, bevel=0.03, name="boot")
        arm(b, coat, navy, (side * 0.214, 0.125, 0.814), (side * 0.32, 0.005, 0.599), (side * 0.28, -0.22, 0.66))
    b.box((0.735, 1.48, 0.08), (0, 0, 0.212), steel if bob else wood, name="seat")
    if bob:
        b.sphere(0.44, (0, -0.786, 0.401), m["ski_red"], segs=12, rings=8, scale=(1, 1.29, 0.65), name="nose")
        b.box((0.827, 0.136, 0.38), (0, 0.774, 0.372), m["ski_red"], bevel=0.04, name="tail")
        b.box((0.46, 0.015, 0.095), (0, 0.846, 0.386), m["cream"], name="stripe")
    b.sphere(0.30, (0, 0.207, 0.638), coat, segs=12, rings=7, scale=(1, 0.77, 1.15), rot=(0.24, 0, 0), name="jacket")
    head(b, m, 0.101, 1.035, m["cream" if bob else "parka_teal"], goggles=True, helmet=bob)


def export_guest(builder, cloth, textiles):
    # The eleven models share their clothing colours across body parts.
    # Bake them before the join to avoid one material binding per colour.
    for obj in builder.objs:
        mesh = obj.data
        # Visitors use solid colours. Remove the unused box projection.
        for layer in list(mesh.uv_layers):
            mesh.uv_layers.remove(layer)
        material = mesh.materials[0]
        if material not in textiles:
            continue
        colour = material.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value
        tint = mesh.color_attributes.new(name="Tint", type="FLOAT_COLOR", domain="POINT")
        tint.data.foreach_set("color", list(colour) * len(mesh.vertices))
        mesh.materials[0] = cloth
    builder.export(builder.name + ".glb")


def build_people(mats):
    cloth = vertex_material("WinterCloth", roughness=0.78)
    textiles = {mats[name] for name in (
        "pants_navy", "scarf_white", "parka_plum", "parka_red", "parka_teal", "parka_olive", "fur_brown",
    )}

    # The small variants keep the same ground pivot as their partners.
    for role, big, small in [
        ("skier", "red", "teal"),
        ("walker", "olive", "plum"),
        ("onlooker", "teal", "red"),
        ("indoor_tourist", "plum", "olive"),
    ]:
        for size, colour in [("big", big), ("small", small)]:
            name = f"{role}_{size}"
            b = AssetBuilder(name)
            little = size == "small"
            big_cap = "parka_plum" if role == "skier" else "parka_red"
            cap = mats["parka_mustard" if little else big_cap]
            standing(b, mats, role, mats["parka_" + colour], cap, little)
            if little:
                for obj in b.objs:
                    obj.data.transform(Matrix.Scale(0.68, 4))
            export_guest(b, cloth, textiles)
    b = AssetBuilder("cop")
    standing(b, mats, "cop", mats["pants_navy"], None, False)
    export_guest(b, cloth, textiles)
    for name in ("sledder", "bobsledder"):
        b = AssetBuilder(name)
        seated(b, mats, name == "bobsledder")
        export_guest(b, cloth, textiles)
