"""Blender 5.3 Principled BSDF materials."""

import bpy


def make_mat(
    name,
    color=(0.8, 0.8, 0.8),
    metallic=0.0,
    roughness=0.5,
    emission=None,
    emission_strength=0.0,
    coat=0.0,
    coat_rough=0.15,
    albedo_img=None,
    normal_img=None,
    rough_img=None,
    normal_strength=1.0,
    emission_from_albedo=False,
):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name=name)
    if mat.node_tree is None:
        mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Coat Weight"].default_value = coat
    bsdf.inputs["Coat Roughness"].default_value = coat_rough
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength

    def texture_color(image):
        node = nt.nodes.new("ShaderNodeTexImage")
        node.image = image
        try:
            image.pack()
        except RuntimeError as error:
            # Blender can still export the texture from its PNG file.
            print(f"Cannot pack {image.name}. {error}")
        return node.outputs["Color"]

    if albedo_img is not None:
        color_output = texture_color(albedo_img)
        nt.links.new(color_output, bsdf.inputs["Base Color"])
        if emission_from_albedo and emission_strength > 0.0:
            nt.links.new(color_output, bsdf.inputs["Emission Color"])
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    if normal_img is not None:
        normal_color = texture_color(normal_img)
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = normal_strength
        nt.links.new(normal_color, nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    if rough_img is not None:
        nt.links.new(texture_color(rough_img), bsdf.inputs["Roughness"])
    return mat


def vertex_material(name, roughness):
    mat = make_mat(name, roughness=roughness)
    nodes = mat.node_tree.nodes
    color = nodes.new("ShaderNodeVertexColor")
    color.layer_name = "Tint"
    mat.node_tree.links.new(color.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
    return mat


def build_materials(tex):
    m = {}
    m["snow"] = make_mat(
        "Snow",
        (0.92, 0.95, 0.99),
        roughness=0.74,
        coat=0.18,
        coat_rough=0.28,
        albedo_img=tex["snow_albedo"],
        normal_img=tex["snow_normal"],
        rough_img=tex["snow_roughness"],
        normal_strength=0.65,
    )
    m["concrete"] = make_mat(
        "Concrete",
        (0.68, 0.66, 0.63),
        roughness=0.86,
        albedo_img=tex["concrete_albedo"],
        normal_img=tex["concrete_normal"],
        normal_strength=0.9,
    )
    m["concrete_dark"] = make_mat("ConcreteDark", (0.34, 0.35, 0.36), roughness=0.90)
    m["stone"] = make_mat(
        "Stone",
        (0.55, 0.52, 0.49),
        roughness=0.88,
        albedo_img=tex["stone_albedo"],
        normal_img=tex["stone_normal"],
        normal_strength=1.0,
    )
    m["wood"] = make_mat(
        "Wood",
        (0.42, 0.27, 0.16),
        roughness=0.78,
        albedo_img=tex["wood_albedo"],
        normal_img=tex["wood_normal"],
        normal_strength=0.85,
    )
    m["wood_dark"] = make_mat("WoodDark", (0.20, 0.12, 0.07), roughness=0.82)
    m["awning"] = make_mat("Awning", (0.9, 0.2, 0.2), roughness=0.80, albedo_img=tex["awning_albedo"])
    m["bark"] = make_mat("Bark", (0.22, 0.14, 0.09), roughness=0.92)
    m["pine"] = make_mat("Pine", (0.09, 0.24, 0.13), roughness=0.78)
    m["steel"] = make_mat("Steel", (0.30, 0.33, 0.36), metallic=0.82, roughness=0.38)
    m["chrome"] = make_mat("Chrome", (0.86, 0.88, 0.90), metallic=0.96, roughness=0.14)
    m["rubber"] = make_mat("Rubber", (0.07, 0.07, 0.08), roughness=0.88)
    m["glass_dark"] = make_mat("GlassDark", (0.12, 0.20, 0.28), metallic=0.25, roughness=0.10, coat=0.8, coat_rough=0.05)
    m["glass_dome"] = make_mat(
        "GlassDome",
        (0.28, 0.56, 0.72),
        metallic=0.15,
        roughness=0.12,
        emission=(1.0, 0.80, 0.45),
        emission_strength=1.4,
        coat=0.85,
    )
    m["win_warm"] = make_mat(
        "WindowWarm",
        (0.95, 0.75, 0.42),
        roughness=0.18,
        emission=(1.0, 0.72, 0.30),
        emission_strength=3.2,
    )
    m["win_dim"] = make_mat("WindowDim", (0.14, 0.19, 0.26), metallic=0.2, roughness=0.18)
    m["headlight"] = make_mat(
        "Headlight",
        (1.0, 0.96, 0.85),
        roughness=0.12,
        emission=(1.0, 0.92, 0.70),
        emission_strength=4.5,
    )
    m["taillight"] = make_mat(
        "Taillight",
        (0.85, 0.08, 0.08),
        roughness=0.2,
        emission=(1.0, 0.12, 0.08),
        emission_strength=2.5,
    )
    m["beacon"] = make_mat(
        "Beacon",
        (1.0, 0.55, 0.05),
        roughness=0.2,
        emission=(1.0, 0.52, 0.06),
        emission_strength=4.8,
    )
    m["neon_gold"] = make_mat(
        "NeonGold",
        (0.98, 0.82, 0.32),
        roughness=0.22,
        emission=(1.0, 0.78, 0.26),
        emission_strength=4.2,
    )
    m["crimson"] = make_mat("Crimson", (0.68, 0.09, 0.10), roughness=0.45)
    m["gold"] = make_mat("Gold", (0.88, 0.68, 0.20), metallic=0.80, roughness=0.28)
    m["cream"] = make_mat("Cream", (0.91, 0.86, 0.74), roughness=0.38, coat=0.35, coat_rough=0.22)
    m["dacia_cream"] = make_mat("DaciaCream", (0.89, 0.84, 0.69), roughness=0.32, coat=0.65, coat_rough=0.16)
    m["dacia_blue"] = make_mat("DaciaBlue", (0.18, 0.35, 0.58), roughness=0.32, coat=0.65, coat_rough=0.16)
    m["dacia_red"] = make_mat("DaciaRed", (0.69, 0.13, 0.13), roughness=0.30, coat=0.68, coat_rough=0.16)
    m["lada_mustard"] = make_mat("LadaMustard", (0.78, 0.54, 0.13), roughness=0.36, coat=0.55, coat_rough=0.20)
    m["trabant_mint"] = make_mat("TrabantMint", (0.45, 0.68, 0.61), roughness=0.38, coat=0.50, coat_rough=0.22)
    m["bus_ochre"] = make_mat("BusOchre", (0.84, 0.58, 0.12), roughness=0.36, coat=0.55, coat_rough=0.20)
    m["tractor_orange"] = make_mat("TractorOrange", (0.82, 0.25, 0.09), roughness=0.42, coat=0.40, coat_rough=0.25)
    m["hot_water"] = make_mat(
        "HotWater",
        (0.18, 0.76, 0.82),
        roughness=0.08,
        emission=(0.14, 0.68, 0.78),
        emission_strength=1.8,
    )
    m["skin_a"] = make_mat("SkinA", (0.86, 0.69, 0.55), roughness=0.65)
    m["skin_b"] = make_mat("SkinB", (0.76, 0.56, 0.42), roughness=0.68)
    m["fur_brown"] = make_mat("FurBrown", (0.28, 0.19, 0.12), roughness=0.92)
    m["ski_red"] = make_mat("SkiRed", (0.82, 0.14, 0.14), roughness=0.28, coat=0.5)
    m["ski_teal"] = make_mat("SkiTeal", (0.10, 0.56, 0.58), roughness=0.28, coat=0.5)
    m["ski_mustard"] = make_mat("SkiMustard", (0.88, 0.64, 0.12), roughness=0.28, coat=0.5)
    m["parka_red"] = make_mat("ParkaRed", (0.78, 0.12, 0.14), roughness=0.72)
    m["parka_teal"] = make_mat("ParkaTeal", (0.09, 0.46, 0.48), roughness=0.72)
    m["parka_mustard"] = make_mat("ParkaMustard", (0.82, 0.57, 0.10), roughness=0.72)
    m["parka_plum"] = make_mat("ParkaPlum", (0.44, 0.16, 0.34), roughness=0.74)
    m["parka_olive"] = make_mat("ParkaOlive", (0.24, 0.33, 0.17), roughness=0.76)
    m["pants_navy"] = make_mat("PantsNavy", (0.11, 0.14, 0.21), roughness=0.78)
    m["scarf_white"] = make_mat("ScarfWhite", (0.90, 0.87, 0.78), roughness=0.88)
    # The red of tools/build_signs.py, for the frames and the banners.
    m["sign_red"] = make_mat("SignRed", (0.27, 0.003, 0.006), roughness=0.6)
    # The strength of the light behind each sign. Buildings have brighter signs than boards.
    for name, glow in (("arch", 0.0), ("welcome", 0.0), ("prost", 0.0), ("aterizat", 0.0), ("congres", 0.0), ("palat", 0.12), ("mici", 0.12), ("hotel", 0.2), ("primaria", 0.3)):
        m[f"sign_{name}"] = make_mat(
            f"Sign{name.title()}",
            (1, 1, 1),
            roughness=0.6,
            albedo_img=tex[f"sign_{name}"],
            emission_strength=glow,
            emission_from_albedo=True,
        )
    return m
