"""Tileable terrain textures and resort signs with fixed noise seeds."""

import math
import os

import bpy
import numpy as np

from . import TEX_DIR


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
                        img[y0:y1, x0:x1] = color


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

    # 6. Retro 1980s Resort Billboards & Signage (512x256)
    def make_sign(bg, border, stripe, line1, line2, fg1, fg2, fname, seed):
        img = np.zeros((256, 512, 3), dtype=np.float32)
        img[:, :] = bg
        # Subtle paper grain
        g = tileable_fbm(256, 8, 3, seed)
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
        return save_png(img, os.path.join(TEX_DIR, fname))

    tex["sign_welcome"] = make_sign(
        bg=[0.95, 0.90, 0.78],
        border=[0.74, 0.12, 0.13],
        stripe=[0.14, 0.25, 0.45],
        line1="PISCU ROSU",
        line2="STATIUNEA '84",
        fg1=[0.74, 0.10, 0.11],
        fg2=[0.12, 0.22, 0.42],
        fname="sign_welcome.png",
        seed=90,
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
        seed=91,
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
        seed=92,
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
        seed=93,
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
