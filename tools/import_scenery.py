"""Adapt licensed meshes to Bevy's metre scale. See docs/map-assets.md for the source files."""

from pathlib import Path
import math
import sys

import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from resort_assets import MODELS_DIR, TEX_DIR
from resort_assets.geometry import AssetBuilder
from resort_assets.materials import make_mat


def pack_textures(size):
    # The desktop enables only the PNG decoder. Avoid shipping 4K prop materials.
    for image in bpy.data.images:
        if image.source != "FILE" or not image.size[0]:
            continue
        width = min(size, image.size[0])
        image.scale(width, round(image.size[1] * width / image.size[0]))
        image.file_format = "PNG"
        image.filepath_raw = "//" + image.name + ".png"
        image.pack()


def import_model(source, name, height, *, keep="", budget=None):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(source.resolve()))
    parts = [o for o in bpy.context.scene.objects if o.type == "MESH" and o.name.startswith(keep)]
    # Bake the source hierarchy before measuring. Some files use Y up or centimetres.
    for obj in parts:
        matrix = obj.matrix_world.copy()
        obj.parent = None
        obj.data.transform(matrix)
        obj.matrix_world = Matrix.Identity(4)
    points = [v.co for obj in parts for v in obj.data.vertices]
    low = Vector(min(p[i] for p in points) for i in range(3))
    high = Vector(max(p[i] for p in points) for i in range(3))
    center = (low + high) / 2
    center.z = low.z
    if name == "snow_fir":
        for material in bpy.data.materials:
            tint = {"FirTreeGreen": (0.04, 0.19, 0.12, 1), "IceBlock": (0.84, 0.92, 0.99, 1)}
            if material.name in tint:
                bsdf = material.node_tree.nodes.get("Principled BSDF")
                bsdf.inputs["Base Color"].default_value = tint[material.name]
                bsdf.inputs["Roughness"].default_value = 0.84
                bsdf.inputs["Metallic"].default_value = 0
    scale = height / (high.z - low.z)
    for obj in parts:
        obj.data.transform(Matrix.Scale(scale, 4) @ Matrix.Translation(-center))
        if budget:
            modifier = obj.modifiers.new("Resort mesh", "DECIMATE")
            modifier.ratio = min(1.0, budget / len(obj.data.loop_triangles))
            bpy.context.view_layer.objects.active = obj
            bpy.ops.object.modifier_apply(modifier=modifier.name)
    if name == "outcrop":
        # Taper the top of the cliff scan and form a snow shelf along its ridge.
        for point in parts[0].data.vertices:
            x, y, z = point.co
            top = max(0, z / height)
            point.co.x *= 1.0 - 0.21 * top ** 3
            point.co.z -= top ** 3 * (0.46 * abs(x) + 0.5 * math.sin(x * 1.3))
    if name == "iron_lamp":
        for material in parts[0].data.materials:
            if "glass" in material.name or "bulb" in material.name:
                bsdf = material.node_tree.nodes.get("Principled BSDF")
                bsdf.inputs["Emission Color"].default_value = (1, 0.53, 0.18, 1)
                bsdf.inputs["Emission Strength"].default_value = 4
    print(name, "metres:", tuple(round(v * scale, 2) for v in high - low))
    obj = AssetBuilder(name)
    obj.objs = parts
    if name == "outcrop":
        cliff = parts[0]
        cliff.data.materials.append(make_mat("Snowdrift", (0.88, 0.93, 1.0), roughness=0.83))
        cliff.data.update()
        for face in cliff.data.polygons:
            if face.center.z > 11.7 or (face.center.z > 5.1 and face.normal.z > 0.7):
                face.material_index = 1
        # Mirror the scan so that players can see rock on both sides of a bend.
        back = cliff.copy()
        back.data = cliff.data.copy()
        for point in back.data.vertices:
            point.co.y = 2.8 - point.co.y * 0.65
        back.data.flip_normals()
        bpy.context.scene.collection.objects.link(back)
        obj.objs.append(back)
    pack_textures(1024 if name == "chalet" else 512)
    obj.export(f"{name}.glb")


def hotel(folder):
    """A six-storey spa wing with a recessed lobby and twelve window bays."""
    bpy.ops.wm.read_factory_settings(use_empty=True)

    def image(channel):
        path = folder / f"Facade021A_1K-JPG_{channel}.jpg"
        return bpy.data.images.load(str(path.resolve()))

    normal = image("NormalGL")
    normal.colorspace_settings.name = "Non-Color"
    front = make_mat("Travertine", (1, 1, 1), albedo_img=image("Color"), normal_img=normal)
    glow = front.node_tree.nodes.new("ShaderNodeTexImage")
    glow.image = image("Emission")
    bsdf = front.node_tree.nodes.get("Principled BSDF")
    front.node_tree.links.new(glow.outputs["Color"], bsdf.inputs["Emission Color"])
    bsdf.inputs["Emission Strength"].default_value = 1.6
    cream = make_mat("Limestone", (0.73, 0.68, 0.57))
    snow = make_mat("Fresh snow", (0.93, 0.96, 1))
    blue = make_mat("Enamel", (0.03, 0.16, 0.23))
    light = make_mat("Lobby", (1, 0.74, 0.39), emission=(1, 0.61, 0.22), emission_strength=1.6)
    b = AssetBuilder("spa_hotel")
    b.box((20, 10.4, 3.64), (0, 0, 1.78), blue)
    b.box((19.92, 10.6, 2.95), (0, 0, 1.91), light)
    b.box((20.8, 11.6, 0.44), (0, 0, 3.66), cream)
    b.box((20.8, 11.6, 0.54), (0, 0, 16.3), blue)
    b.box((20.92, 11.72, 0.22), (0, 0, 16.66), snow, bevel=0.09)
    b.box((6.2, 4.1, 1.8), (-4, 1, 17.45), cream)
    b.box((6.4, 4.3, 0.36), (-4, 1, 18.42), snow, bevel=0.06)
    for side in (-1, 1):
        for x in range(-9, 10, 2):
            b.box((0.24, 0.49, 3.5), (x, 5.36 * side, 1.74), blue)
        b.box((0.48, 11.32, 12.22), (10.02 * side, 0, 9.94), cream)
        b.sign_panel(19.92, 12.22, (0, side * 5.56, 9.94), front,
                     rot=(0, 0, 0 if side < 0 else math.pi))
        panel = b.objs[-1].data
        for loop in panel.uv_layers.active.data:
            loop.uv *= Vector((12 / 16, 5 / 12))
        for k in range(5):
            b.box((20.48, 0.46, 0.14), (0, side * 5.66, 3.89 + k * 2.444), cream)
    b.box((8.5, 3.5, 0.46), (0, -6.73, 3.23), blue)
    b.box((8.5, 3.51, 0.23), (0, -6.73, 3.56), snow, bevel=0.06)
    for x in (-3.72, 3.72):
        b.cyl(0.25, 0.26, 3.12, (x, -8, 1.55), cream, segs=10)
    pack_textures(1024)
    b.export("spa_hotel.glb")


def panoramas(folder):
    """Package the two panoramas at the same angular resolution for the horizon."""
    TEX_DIR.mkdir(parents=True, exist_ok=True)
    for name in ("lago_disola", "alps_field"):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        panorama = bpy.data.images.load(str((folder / f"{name}.jpg").resolve()))
        pack_textures(3072)
        (TEX_DIR / f"{name}.png").write_bytes(panorama.packed_file.data)


if __name__ == "__main__":
    root = Path(sys.argv[sys.argv.index("--") + 1])
    MODELS_DIR.mkdir(parents=True, exist_ok=True)
    import_model(root / "chalet.glb", "chalet", 7.3)
    import_model(root / "shelter.glb", "shelter", 2.9, budget=920)
    import_model(root / "pine.glb", "pine", 12.2)
    import_model(root / "fir.glb", "snow_fir", 10.1, keep="FirTreeSnowC_")
    import_model(root / "street_lamp_01/street_lamp_01.gltf", "iron_lamp", 4.82, budget=290)
    import_model(root / "mountainside/mountainside.gltf", "outcrop", 13.4, budget=2120)
    hotel(root)
    panoramas(root)
