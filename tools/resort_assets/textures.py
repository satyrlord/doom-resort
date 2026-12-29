"""Tileable terrain textures with fixed noise seeds, and the resort signs."""

import math
import os

import bpy
import numpy as np

from . import TEX_DIR


def save_png(rgb, filepath, colorspace="sRGB"):
    h, w, _ = rgb.shape
    # Blender stores the first row at the bottom of the image.
    rgba = np.ones((h, w, 4), dtype=np.float32)
    rgba[:, :, :3] = np.clip(np.flipud(rgb), 0.0, 1.0)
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


def limestone(res):
    """Broken beds of limestone. Mesh colours set the tint and snow cover."""
    fault = tileable_fbm(res, 4, 6, 109)
    grain = tileable_fbm(res, 29, 4, 110)
    edge = tileable_fbm(res, 9, 5, 111)
    y, x = np.mgrid[0:res, 0:res].astype(np.float32) / res
    beds = (11 * y + x + fault * 2.85 + grain * 0.72) % 1.0
    cuts = (8 * x - 3 * y + edge * 1.28 + grain * 0.35) % 1.0
    joints = np.exp(-135 * (cuts - 0.5) ** 2) * np.clip(fault * 2 - 0.43, 0, 1)
    cracks = np.exp(-85 * (beds - 0.5) ** 2) * edge
    ledge = np.exp(-45 * (beds - 0.75) ** 2) * grain
    shade = 0.49 + 0.42 * grain + 0.23 * fault + 0.14 * ledge - 0.29 * joints - 0.46 * cracks
    return shade[:, :, None] * np.array([1.0, 0.99, 0.98])


def generate_textures():
    print("[textures] Generating procedural PBR textures and retro signs...")
    tex = {}

    # 1. Snow albedo / normal / roughness (512x512 seamless)
    n = 512
    macro = tileable_fbm(n, base_freq=4, octaves=5, seed=11)
    micro = tileable_fbm(n, base_freq=32, octaves=2, seed=22)
    xx = np.arange(n, dtype=np.float32) / float(n)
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

    # The rolling ball picks up clumps of powder, without the grooming ridges.
    clumps = tileable_fbm(n, base_freq=12, octaves=4, seed=84)
    powder = 0.65 * clumps + 0.35 * micro
    ball_albedo = np.array([0.69, 0.76, 0.86]) + powder[:, :, None] * np.array([0.40, 0.34, 0.22])
    save_png(ball_albedo, os.path.join(TEX_DIR, "ball_albedo.png"), "sRGB")
    save_png(height_to_normal(powder, 8.0), os.path.join(TEX_DIR, "ball_normal.png"), "Non-Color")

    # 2. Compacted trench snow albedo / normal (256x256 seamless)
    m = 256
    tm = tileable_fbm(m, base_freq=6, octaves=4, seed=33)
    tx = np.arange(m, dtype=np.float32) / float(m)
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

    # 6. Resort signs from tools/build_signs.py
    for name in ("sign_arch", "sign_welcome", "sign_prost", "sign_aterizat", "sign_congres", "sign_palat", "sign_mici", "sign_hotel", "sign_primaria"):
        tex[name] = bpy.data.images.load(os.path.join(TEX_DIR, f"{name}.png"))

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
    save_png(limestone(512), os.path.join(TEX_DIR, "limestone.png"))

    return tex
