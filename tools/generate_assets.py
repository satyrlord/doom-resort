"""
Doom Resort: Piscu Rosu '84 — High-Fidelity 1980s Eastern Bloc Asset Pipeline
Run via Blender 5.3.1 CLI:
  "C:\\Program Files\\Blender Foundation\\Blender 5.3\\blender.exe" --background --python tools/generate_assets.py

Coordinate convention:
  - Origin at bottom-center (0, 0, 0) resting on Z = 0 in Blender (Y = 0 in Bevy).
  - Front of every building/arch/billboard/vehicle faces Blender -Y (Bevy +Z, facing uphill
    toward the approaching snowball and camera). Rotate by PI around Y in Bevy when an entity
    faces downhill (-Z).
  - Real-world meter scale.
"""

import math
import os
import random
import bpy
import bmesh
import numpy as np
from mathutils import Vector, Matrix, Euler

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
MODELS_DIR = os.path.join(ROOT, "assets", "models")
TEX_DIR = os.path.join(ROOT, "assets", "textures")
os.makedirs(MODELS_DIR, exist_ok=True)
os.makedirs(TEX_DIR, exist_ok=True)

# ---------------------------------------------------------------------------
# Fast 5x7 uppercase bitmap font for crisp retro 1980s resort signage
# ---------------------------------------------------------------------------
FONT_5X7 = {
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "B": ["11110", "10001", "10001", "11110", "10001", "10001", "11110"],
    "C": ["01111", "10000", "10000", "10000", "10000", "10000", "01111"],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "F": ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
    "G": ["01111", "10000", "10000", "10111", "10001", "10001", "01110"],
    "H": ["10001", "10001", "10001", "11111", "10001", "10001", "10001"],
    "I": ["11111", "00100", "00100", "00100", "00100", "00100", "11111"],
    "J": ["00111", "00010", "00010", "00010", "10010", "10010", "01100"],
    "K": ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "U": ["10001", "10001", "10001", "10001", "10001", "10001", "01110"],
    "V": ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
    "W": ["10001", "10001", "10001", "10101", "10101", "11011", "10001"],
    "Y": ["10001", "10001", "01010", "00100", "00100", "00100", "00100"],
    "0": ["01110", "10011", "10101", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
    "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "&": ["01100", "10010", "10100", "01000", "10101", "10010", "01101"],
    "'": ["00100", "00100", "01000", "00000", "00000", "00000", "00000"],
    "-": ["00000", "00000", "00000", "11111", "00000", "00000", "00000"],
    " ": ["00000", "00000", "00000", "00000", "00000", "00000", "00000"],
}


def draw_text(img, text, cx, cy, scale_x, scale_y, color):
    h, w, _ = img.shape
    char_w = 6 * scale_x
    total_w = len(text) * char_w - scale_x
    start_x = int(cx - total_w / 2)
    start_y = int(cy - 7 * scale_y / 2)
    for idx, ch in enumerate(text.upper()):
        glyph = FONT_5X7.get(ch, FONT_5X7[" "])
        gx = start_x + idx * char_w
        for r, row in enumerate(glyph):
            for c, bit in enumerate(row):
                if bit == "1":
                    x0 = max(0, gx + c * scale_x)
                    x1 = min(w, gx + (c + 1) * scale_x)
                    y0 = max(0, start_y + r * scale_y)
                    y1 = min(h, start_y + (r + 1) * scale_y)
                    if x1 > x0 and y1 > y0:
                        img[y0:y1, x0:x1, :3] = color
                        if img.shape[2] == 4:
                            img[y0:y1, x0:x1, 3] = 1.0


def save_png(arr_rgb_or_rgba, filepath, colorspace="sRGB", flip_y=True):
    h, w = arr_rgb_or_rgba.shape[:2]
    if arr_rgb_or_rgba.shape[2] == 3:
        rgba = np.ones((h, w, 4), dtype=np.float32)
        rgba[:, :, :3] = np.clip(arr_rgb_or_rgba, 0.0, 1.0)
    else:
        rgba = np.clip(arr_rgb_or_rgba.astype(np.float32), 0.0, 1.0)
    if flip_y:
        rgba = np.flipud(rgba)
    name = os.path.basename(filepath)
    if name in bpy.data.images:
        bpy.data.images.remove(bpy.data.images[name])
    img = bpy.data.images.new(name=name, width=w, height=h, alpha=True)
    img.colorspace_settings.name = colorspace
    img.pixels.foreach_set(rgba.ravel())
    img.filepath_raw = filepath
    img.file_format = "PNG"
    img.save()
    return img


def tileable_fbm(res, base_freq=4, octaves=4, seed=42):
    rng = np.random.default_rng(seed)
    acc = np.zeros((res, res), dtype=np.float32)
    amp = 0.5
    norm = 0.0
    yy, xx = np.mgrid[0:res, 0:res].astype(np.float32) / float(res)
    for o in range(octaves):
        freq = base_freq * (2 ** o)
        grid = rng.random((freq, freq), dtype=np.float32)
        gx = xx * freq
        gy = yy * freq
        x0 = np.floor(gx).astype(np.int32) % freq
        y0 = np.floor(gy).astype(np.int32) % freq
        x1 = (x0 + 1) % freq
        y1 = (y0 + 1) % freq
        fx = gx - np.floor(gx)
        fy = gy - np.floor(gy)
        sx = fx * fx * (3.0 - 2.0 * fx)
        sy = fy * fy * (3.0 - 2.0 * fy)
        v00 = grid[y0, x0]
        v10 = grid[y0, x1]
        v01 = grid[y1, x0]
        v11 = grid[y1, x1]
        val = (v00 * (1 - sx) + v10 * sx) * (1 - sy) + (v01 * (1 - sx) + v11 * sx) * sy
        acc += val * amp
        norm += amp
        amp *= 0.5
    return acc / max(norm, 1e-6)


def height_to_normal(height, strength=3.0):
    dx = np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)
    dy = np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)
    nx = -dx * strength
    ny = -dy * strength
    nz = np.ones_like(height)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    nrm = np.stack([(nx * inv_len) * 0.5 + 0.5, (ny * inv_len) * 0.5 + 0.5, (nz * inv_len) * 0.5 + 0.5], axis=-1)
    return nrm


def generate_textures():
    print("[textures] Generating procedural PBR textures and retro signs...")
    tex = {}

    # 1. Snow albedo / normal / roughness (512x512 seamless)
    n = 512
    macro = tileable_fbm(n, base_freq=4, octaves=5, seed=11)
    micro = tileable_fbm(n, base_freq=32, octaves=2, seed=22)
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32) / float(n)
    corduroy = 0.5 + 0.5 * np.sin(xx * 2.0 * math.pi * 16.0 + macro * 1.1)
    snow_h = macro * 0.55 + corduroy * 0.25 + micro * 0.20
    snow_alb = np.zeros((n, n, 3), dtype=np.float32)
    snow_alb[:, :, 0] = 0.85 + snow_h * 0.14
    snow_alb[:, :, 1] = 0.89 + snow_h * 0.10
    snow_alb[:, :, 2] = 0.95 + snow_h * 0.05
    tex["snow_albedo"] = save_png(snow_alb, os.path.join(TEX_DIR, "snow_albedo.png"), "sRGB")
    tex["snow_normal"] = save_png(height_to_normal(snow_h, 7.5), os.path.join(TEX_DIR, "snow_normal.png"), "Non-Color")
    rng = np.random.default_rng(77)
    sparkle = (rng.random((n, n)) > 0.955).astype(np.float32)
    rough = np.clip(0.84 - macro * 0.08 + micro * 0.06 - sparkle * 0.65, 0.16, 0.94)
    # glTF/Bevy metallic_roughness convention: G = roughness, B = metallic (keep B = 0.0!).
    rough_rgb = np.stack([np.ones_like(rough), rough, np.zeros_like(rough)], axis=-1)
    tex["snow_roughness"] = save_png(rough_rgb, os.path.join(TEX_DIR, "snow_roughness.png"), "Non-Color")

    # 2. Compacted trench snow albedo / normal (256x256 seamless)
    m = 256
    tm = tileable_fbm(m, base_freq=6, octaves=4, seed=33)
    ty, tx = np.mgrid[0:m, 0:m].astype(np.float32) / float(m)
    stripes = 0.5 + 0.5 * np.cos(tx * 2.0 * math.pi * 8.0 + tm * 1.2)
    tr_h = tm * 0.55 + stripes * 0.45
    tr_alb = np.zeros((m, m, 3), dtype=np.float32)
    tr_alb[:, :, 0] = 0.60 + tr_h * 0.16
    tr_alb[:, :, 1] = 0.72 + tr_h * 0.15
    tr_alb[:, :, 2] = 0.87 + tr_h * 0.11
    tex["trench_albedo"] = save_png(tr_alb, os.path.join(TEX_DIR, "trench_albedo.png"), "sRGB")
    tex["trench_normal"] = save_png(height_to_normal(tr_h, 6.0), os.path.join(TEX_DIR, "trench_normal.png"), "Non-Color")

    # 3. Prefab Brutalist Concrete Panelak texture (512x512)
    cn = 512
    cb = tileable_fbm(cn, base_freq=6, octaves=5, seed=51)
    grime = tileable_fbm(cn, base_freq=4, octaves=3, seed=52)
    yy_c, xx_c = np.mgrid[0:cn, 0:cn]
    conc = np.zeros((cn, cn, 3), dtype=np.float32)
    base_val = 0.56 + (cb - 0.5) * 0.13 - (grime * 0.08)
    conc[:, :, 0] = base_val * 0.99
    conc[:, :, 1] = base_val * 0.97
    conc[:, :, 2] = base_val * 0.93
    # Panel seams every 128px horizontal and 128px vertical
    seam = ((xx_c % 128) < 4) | ((yy_c % 128) < 4)
    conc[seam] *= 0.62
    # Vertical rain drip streaks below seams
    streak = (1.0 - np.clip((yy_c % 128) / 48.0, 0.0, 1.0)) * grime * 0.14
    conc -= streak[:, :, None]
    tex["concrete_albedo"] = save_png(conc, os.path.join(TEX_DIR, "concrete_albedo.png"), "sRGB")
    conc_h = cb * 0.4 - seam.astype(np.float32) * 0.6
    tex["concrete_normal"] = save_png(height_to_normal(conc_h, 4.5), os.path.join(TEX_DIR, "concrete_normal.png"), "Non-Color")

    # 4. Warm Wood Log / Timber texture (256x256)
    wn = 256
    wy, wx = np.mgrid[0:wn, 0:wn].astype(np.float32) / float(wn)
    wn_n = tileable_fbm(wn, base_freq=8, octaves=4, seed=61)
    grain = 0.5 + 0.5 * np.sin((wx * 3.0 + wy * 26.0 + wn_n * 2.5) * 2.0 * math.pi)
    plank_seam = ((wy * 8.0) % 1.0) < 0.06
    wood = np.zeros((wn, wn, 3), dtype=np.float32)
    wood[:, :, 0] = 0.34 + grain * 0.13 + (wn_n - 0.5) * 0.07
    wood[:, :, 1] = 0.21 + grain * 0.08 + (wn_n - 0.5) * 0.05
    wood[:, :, 2] = 0.12 + grain * 0.04
    wood[plank_seam] *= 0.45
    tex["wood_albedo"] = save_png(wood, os.path.join(TEX_DIR, "wood_albedo.png"), "sRGB")
    wood_h = grain * 0.35 - plank_seam.astype(np.float32) * 0.6
    tex["wood_normal"] = save_png(height_to_normal(wood_h, 4.0), os.path.join(TEX_DIR, "wood_normal.png"), "Non-Color")

    # 5. Red & White Awning Stripe texture (256x256)
    an = 256
    _, ax = np.mgrid[0:an, 0:an]
    awn = np.zeros((an, an, 3), dtype=np.float32)
    stripe_mask = ((ax // 32) % 2) == 0
    awn[stripe_mask] = [0.78, 0.14, 0.13]
    awn[~stripe_mask] = [0.95, 0.91, 0.82]
    awn *= (0.93 + 0.07 * tileable_fbm(an, 12, 3, 66))[:, :, None]
    tex["awning_albedo"] = save_png(awn, os.path.join(TEX_DIR, "awning_albedo.png"), "sRGB")

    # 6. Retro 1980s Resort Billboards & Signage (512x256)
    def make_sign(bg, border, stripe, line1, line2, fg1, fg2, fname):
        img = np.zeros((256, 512, 3), dtype=np.float32)
        img[:, :] = bg
        # Subtle paper grain
        g = tileable_fbm(256, 8, 3, abs(hash(fname)) % 9999)
        grain_w = np.concatenate([g, g], axis=1)
        img += (grain_w[:, :, None] - 0.5) * 0.04
        # Border frame
        img[:12, :] = border
        img[-12:, :] = border
        img[:, :12] = border
        img[:, -12:] = border
        # Diagonal vintage ski accent stripes in corners
        yy_s, xx_s = np.mgrid[0:256, 0:512]
        band = (xx_s + yy_s > 72) & (xx_s + yy_s < 96) & (yy_s < 90)
        img[band] = stripe
        band2 = (xx_s + yy_s > 670) & (xx_s + yy_s < 694) & (yy_s > 165)
        img[band2] = stripe
        # Bottom accent bar
        img[196:212, 24:488] = stripe
        draw_text(img, line1, 256, 86, 6, 7, fg1)
        draw_text(img, line2, 256, 152, 4, 5, fg2)
        return save_png(img, os.path.join(TEX_DIR, fname), "sRGB", flip_y=True)

    tex["sign_welcome"] = make_sign(
        bg=[0.95, 0.90, 0.78],
        border=[0.74, 0.12, 0.13],
        stripe=[0.14, 0.25, 0.45],
        line1="PISCU ROSU",
        line2="STATIUNEA '84",
        fg1=[0.74, 0.10, 0.11],
        fg2=[0.12, 0.22, 0.42],
        fname="sign_welcome.png",
    )
    tex["sign_mici"] = make_sign(
        bg=[0.73, 0.12, 0.11],
        border=[0.94, 0.77, 0.28],
        stripe=[0.96, 0.91, 0.80],
        line1="MICI &",
        line2="VIN FIERT",
        fg1=[0.98, 0.85, 0.34],
        fg2=[0.98, 0.94, 0.85],
        fname="sign_mici.png",
    )
    tex["sign_hotel"] = make_sign(
        bg=[0.12, 0.20, 0.36],
        border=[0.92, 0.72, 0.24],
        stripe=[0.78, 0.15, 0.14],
        line1="HOTEL",
        line2="CARPATI '84",
        fg1=[0.96, 0.80, 0.28],
        fg2=[0.95, 0.93, 0.88],
        fname="sign_hotel.png",
    )
    tex["sign_congres"] = make_sign(
        bg=[0.66, 0.09, 0.11],
        border=[0.95, 0.78, 0.25],
        stripe=[0.95, 0.78, 0.25],
        line1="CONGRESUL",
        line2="DE SCHI '84",
        fg1=[0.99, 0.88, 0.42],
        fg2=[0.97, 0.93, 0.86],
        fname="sign_congres.png",
    )

    # 7. Stone Masonry Base texture (256x256)
    sn = 256
    sb = tileable_fbm(sn, 8, 4, 81)
    sy, sx = np.mgrid[0:sn, 0:sn]
    row = sy // 32
    off = (row % 2) * 32
    mortar = ((sy % 32) < 3) | (((sx + off) % 64) < 3)
    stone = np.zeros((sn, sn, 3), dtype=np.float32)
    tone = 0.42 + sb * 0.22 + (((row * 17 + ((sx + off) // 64) * 31) % 7) - 3) * 0.025
    stone[:, :, 0] = tone * 1.03
    stone[:, :, 1] = tone * 0.98
    stone[:, :, 2] = tone * 0.93
    stone[mortar] = [0.28, 0.27, 0.26]
    tex["stone_albedo"] = save_png(stone, os.path.join(TEX_DIR, "stone_albedo.png"), "sRGB")
    st_h = sb * 0.5 - mortar.astype(np.float32) * 0.65
    tex["stone_normal"] = save_png(height_to_normal(st_h, 5.0), os.path.join(TEX_DIR, "stone_normal.png"), "Non-Color")

    return tex


# ---------------------------------------------------------------------------
# Material Library (Blender 5.3 Principled BSDF)
# ---------------------------------------------------------------------------
def make_mat(
    name,
    color=(0.8, 0.8, 0.8),
    metallic=0.0,
    roughness=0.5,
    emission=None,
    emission_strength=0.0,
    alpha=1.0,
    coat=0.0,
    coat_rough=0.15,
    albedo_img=None,
    normal_img=None,
    rough_img=None,
    normal_strength=1.0,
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
    bsdf.inputs["Alpha"].default_value = alpha
    bsdf.inputs["Coat Weight"].default_value = coat
    bsdf.inputs["Coat Roughness"].default_value = coat_rough
    if emission is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength

    if albedo_img is not None:
        tnode = nt.nodes.new("ShaderNodeTexImage")
        tnode.image = albedo_img
        nt.links.new(tnode.outputs["Color"], bsdf.inputs["Base Color"])
        try:
            albedo_img.pack()
        except Exception:
            pass
    if normal_img is not None:
        tnode = nt.nodes.new("ShaderNodeTexImage")
        tnode.image = normal_img
        nmap = nt.nodes.new("ShaderNodeNormalMap")
        nmap.inputs["Strength"].default_value = normal_strength
        nt.links.new(tnode.outputs["Color"], nmap.inputs["Color"])
        nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
        try:
            normal_img.pack()
        except Exception:
            pass
    if rough_img is not None:
        tnode = nt.nodes.new("ShaderNodeTexImage")
        tnode.image = rough_img
        nt.links.new(tnode.outputs["Color"], bsdf.inputs["Roughness"])
        try:
            rough_img.pack()
        except Exception:
            pass
    if alpha < 0.99:
        mat.blend_method = "BLEND" if hasattr(mat, "blend_method") else "OPAQUE"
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
    m["pine_dark"] = make_mat("PineDark", (0.06, 0.18, 0.10), roughness=0.84)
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
    m["fur_grey"] = make_mat("FurGrey", (0.36, 0.35, 0.34), roughness=0.92)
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
    m["sign_welcome"] = make_mat("SignWelcome", (1, 1, 1), roughness=0.55, albedo_img=tex["sign_welcome"], emission=(1, 1, 1), emission_strength=0.18)
    m["sign_mici"] = make_mat("SignMici", (1, 1, 1), roughness=0.55, albedo_img=tex["sign_mici"], emission=(1, 0.9, 0.7), emission_strength=0.35)
    m["sign_hotel"] = make_mat("SignHotel", (1, 1, 1), roughness=0.45, albedo_img=tex["sign_hotel"], emission=(1, 0.85, 0.45), emission_strength=0.55)
    m["sign_congres"] = make_mat("SignCongres", (1, 1, 1), roughness=0.45, albedo_img=tex["sign_congres"], emission=(1, 0.82, 0.42), emission_strength=0.45)
    return m


# ---------------------------------------------------------------------------
# Geometry Builder Helpers
# ---------------------------------------------------------------------------
def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def reset_objects():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for mesh in list(bpy.data.meshes):
        if mesh.users == 0:
            bpy.data.meshes.remove(mesh)


def apply_box_uv(bm, scale=0.35):
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        n = face.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in face.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * scale, co.z * scale)
            else:
                loop[uv_layer].uv = (co.x * scale, co.z * scale)


class AssetBuilder:
    def __init__(self, name):
        self.name = name
        self.objs = []

    def _finish_bm(self, bm, mat, part_name="part", smooth=False, uv_scale=0.35, custom_uv=False):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if not custom_uv:
            apply_box_uv(bm, uv_scale)
        mesh = bpy.data.meshes.new(f"{self.name}_{part_name}")
        bm.to_mesh(mesh)
        bm.free()
        if smooth:
            mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        obj = bpy.data.objects.new(f"{self.name}_{part_name}", mesh)
        obj.data.materials.append(mat)
        bpy.context.collection.objects.link(obj)
        self.objs.append(obj)
        return obj

    def box(self, size, loc, mat, rot=(0, 0, 0), bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="box"):
        bm = bmesh.new()
        sx, sy, sz = size
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((sx, sy, sz, 1.0))
        bmesh.ops.create_cube(bm, size=1.0, matrix=m)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def sign_panel(self, width, height, loc, mat, rot=(0, 0, 0), name="sign"):
        """Flat panel facing -Y in Blender with exact [0,1] UV mapping so sign text reads upright."""
        bm = bmesh.new()
        hw, hh = width * 0.5, height * 0.5
        v0 = bm.verts.new((-hw, 0.0, -hh))
        v1 = bm.verts.new((hw, 0.0, -hh))
        v2 = bm.verts.new((hw, 0.0, hh))
        v3 = bm.verts.new((-hw, 0.0, hh))
        f = bm.faces.new((v0, v1, v2, v3))
        uv_layer = bm.loops.layers.uv.verify()
        uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        for loop, uv in zip(f.loops, uvs):
            loop[uv_layer].uv = uv
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
        bmesh.ops.transform(bm, matrix=m, verts=bm.verts)
        return self._finish_bm(bm, mat, name, smooth=False, custom_uv=True)

    def cyl(self, r1, r2, depth, loc, mat, segs=16, rot=(0, 0, 0), smooth=True, uv_scale=0.35, name="cyl"):
        bm = bmesh.new()
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
        bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            cap_tris=False,
            segments=segs,
            radius1=r1,
            radius2=r2,
            depth=depth,
            matrix=m,
        )
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def sphere(self, radius, loc, mat, segs=16, rings=10, scale=(1, 1, 1), rot=(0, 0, 0), smooth=True, name="sph"):
        bm = bmesh.new()
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((*scale, 1.0))
        bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=radius, matrix=m)
        return self._finish_bm(bm, mat, name, smooth=smooth)

    def wheel(self, radius, width, loc, m_rubber, m_rim, rot=(0, math.pi / 2, 0), name="wheel"):
        self.cyl(radius, radius, width, loc, m_rubber, segs=18, rot=rot, smooth=True, name=f"{name}_tire")
        self.cyl(radius * 0.56, radius * 0.56, width + 0.03, loc, m_rim, segs=12, rot=rot, smooth=True, name=f"{name}_rim")

    def prism_y(self, pts_xz, length_y, loc, mat, bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="prism"):
        """Extrude a 2D polygon in the XZ plane along Y centered at loc."""
        bm = bmesh.new()
        hy = length_y * 0.5
        front = [bm.verts.new((px, -hy, pz)) for (px, pz) in pts_xz]
        back = [bm.verts.new((px, hy, pz)) for (px, pz) in pts_xz]
        bm.faces.new(front)
        bm.faces.new(list(reversed(back)))
        n = len(pts_xz)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((front[i], back[i], back[j], front[j]))
        bmesh.ops.transform(bm, matrix=Matrix.Translation(loc), verts=bm.verts)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def prism_x(self, pts_yz, width_x, loc, mat, bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="prismx"):
        """Extrude a 2D polygon in the YZ plane along X centered at loc."""
        bm = bmesh.new()
        hx = width_x * 0.5
        left = [bm.verts.new((-hx, py, pz)) for (py, pz) in pts_yz]
        right = [bm.verts.new((hx, py, pz)) for (py, pz) in pts_yz]
        bm.faces.new(list(reversed(left)))
        bm.faces.new(right)
        n = len(pts_yz)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((left[i], left[j], right[j], right[i]))
        bmesh.ops.transform(bm, matrix=Matrix.Translation(loc), verts=bm.verts)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def export(self, filename):
        bpy.ops.object.select_all(action="DESELECT")
        for o in self.objs:
            o.select_set(True)
        if self.objs:
            bpy.context.view_layer.objects.active = self.objs[0]
        # Join by material to dramatically reduce draw calls per asset!
        if len(self.objs) > 1:
            bpy.ops.object.join()
        out_path = os.path.join(MODELS_DIR, filename)
        bpy.ops.export_scene.gltf(
            filepath=out_path,
            export_format="GLB",
            use_selection=True,
            export_apply=True,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
            export_yup=True,
        )
        size_kb = os.path.getsize(out_path) / 1024.0
        print(f"  -> {filename} ({size_kb:.1f} KB)")
        reset_objects()


# ---------------------------------------------------------------------------
# 1. VEHICLES (1980s Eastern Bloc Classics)
# ---------------------------------------------------------------------------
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
    b = AssetBuilder("ikarus_bus")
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
    b.box((2.32, 0.10, 0.42), (0, -5.45, 0.78), mats["concrete_dark"], name="grille")
    b.box((1.35, 0.08, 0.24), (0, -5.44, 2.86), mats["neon_gold"], name="dest")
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
    b.box((0.18, 2.2, 0.07), (-0.35, 0.2, 3.28), mats["ski_red"], name="lski1")
    b.box((0.18, 2.0, 0.07), (0.28, 0.4, 3.28), mats["ski_teal"], name="lski2")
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


# ---------------------------------------------------------------------------
# 2. BUILDINGS & MEGA-LANDMARKS
# ---------------------------------------------------------------------------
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
        b.box((1.35, 0.14, 5.2), (sx * 8.85, -1.55, 7.6), mats["crimson"], name="banner")
        b.box((1.35, 0.16, 0.35), (sx * 8.85, -1.57, 5.0), mats["gold"], name="btrim")
    # Overhead steel truss beam & banner sign
    b.box((22.4, 2.4, 2.2), (0, 0, 11.1), mats["concrete_dark"], bevel=0.05, name="beam")
    b.box((22.6, 2.6, 0.36), (0, 0, 12.35), mats["snow"], bevel=0.08, name="beamsnow")
    b.box((12.8, 0.24, 3.3), (0, -1.35, 11.1), mats["crimson"], bevel=0.04, name="sframe")
    b.sign_panel(12.2, 3.0, (0, -1.50, 11.1), mats["sign_welcome"], name="sface")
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
    # Octagonal timber deck + steps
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
    b = AssetBuilder("prop_hottub")
    b.box((5.6, 5.6, 0.32), (0, 0, 0.16), mats["wood_dark"], bevel=0.04, name="deck")
    # Circular stave tub walls
    b.cyl(1.95, 1.90, 1.25, (0, 0, 0.90), mats["wood"], segs=20, name="tub")
    b.cyl(1.76, 1.76, 0.08, (0, 0, 1.46), mats["hot_water"], segs=20, name="water")
    # Steel barrel hoops
    for hz in (0.62, 1.18):
        b.cyl(1.98, 1.98, 0.06, (0, 0, hz), mats["steel"], segs=20, name="hoop")
    # Low deck corner posts + railing
    for sx in (-2.6, 2.6):
        for sy in (-2.6, 2.6):
            b.box((0.18, 0.18, 0.95), (sx, sy, 0.72), mats["wood_dark"], name="post")
    b.box((5.2, 0.14, 0.14), (0, 2.6, 1.12), mats["wood"], name="railb")
    b.box((0.14, 5.2, 0.14), (-2.6, 0, 1.12), mats["wood"], name="raill")
    b.box((0.14, 5.2, 0.14), (2.6, 0, 1.12), mats["wood"], name="railr")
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
        b.box((2.1, 0.18, 6.8), (bx, -12.35, 10.6), mats["crimson"], name="banner")
        b.box((2.1, 0.22, 0.45), (bx, -12.38, 7.2), mats["gold"], name="btrim")
    # Grand front congress banner sign
    b.box((14.8, 0.35, 3.8), (0, -12.38, 14.9), mats["crimson"], bevel=0.05, name="sback")
    b.sign_panel(14.0, 3.4, (0, -12.58, 14.9), mats["sign_congres"], name="sface")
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


# ---------------------------------------------------------------------------
# 3. NATURE & RESORT PROPS
# ---------------------------------------------------------------------------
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

    # Wooden Kicker Jump Ramp (low side facing +Y uphill, high launch lip facing -Y?
    # Wait: in Bevy player rolls toward -Z (downhill). Front of assets = Blender -Y = Bevy +Z.
    # So ramp low entry at Blender -Y (+Z in Bevy, uphill!) rising toward Blender +Y (-Z in Bevy, downhill!).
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


# ---------------------------------------------------------------------------
# 4. WHIMSICAL 1980s BYSTANDERS & STUCK TROPHIES
# ---------------------------------------------------------------------------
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
        # Cheerful tourist with waving arm and steaming mulled-wine mug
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


# ---------------------------------------------------------------------------
# Entry Point
# ---------------------------------------------------------------------------
def main():
    clear_scene()
    tex = generate_textures()
    mats = build_materials(tex)
    print("[models] Building high-fidelity 1980s Eastern Bloc GLB assets...")

    # Vehicles
    build_dacia(mats, mats["dacia_cream"], "dacia_cream.glb")
    build_dacia(mats, mats["dacia_blue"], "dacia_blue.glb")
    build_dacia(mats, mats["dacia_red"], "dacia_red.glb")
    build_lada_niva(mats)
    build_trabant(mats)
    build_ikarus_bus(mats)
    build_tractor_plow(mats)

    # Buildings & Mega-Landmarks
    build_kiosk_mici(mats)
    build_cabana_lodge(mats)
    build_hotel_panelak(mats)
    build_grand_arch(mats)
    build_gondola_tower(mats)
    build_gondola_cabin(mats)
    build_gazebo(mats)
    build_hottub(mats)
    build_palace_finale(mats)

    # Nature & Resort Props
    build_spruce(mats, 5.5, 5, "spruce_small.glb")
    build_spruce(mats, 11.5, 8, "spruce_tall.glb")
    build_props(mats)

    # Bystanders & Trophies
    build_bystander(mats, mats["parka_red"], mats["ski_red"], mats["skin_a"], mats["fur_brown"], True, "skier_red.glb")
    build_bystander(mats, mats["parka_teal"], mats["ski_teal"], mats["skin_b"], mats["fur_grey"], True, "skier_teal.glb")
    build_bystander(mats, mats["parka_mustard"], mats["ski_mustard"], mats["skin_a"], mats["fur_brown"], True, "skier_mustard.glb")
    build_bystander(mats, mats["parka_plum"], mats["ski_red"], mats["skin_a"], mats["fur_grey"], False, "tourist_plum.glb")
    build_bystander(mats, mats["parka_olive"], mats["ski_teal"], mats["skin_b"], mats["fur_brown"], False, "tourist_olive.glb")
    build_trophies(mats)

    print("[done] All textures and GLB assets exported cleanly.")


if __name__ == "__main__":
    main()
