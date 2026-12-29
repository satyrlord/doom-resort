"""Check the model, sign, and font data that the desktop loads without starting Blender."""

import json
from pathlib import Path
import struct
import unittest


ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / "assets" / "models"
TEXTURES = ROOT / "assets" / "textures"
FONTS = (
    ROOT / "src" / "ui" / "fonts" / "DoomResort-Slogan.ttf",
    ROOT / "src" / "ui" / "fonts" / "DoomResort-Text.ttf",
    ROOT / "src" / "ui" / "fonts" / "DoomResort-Slab.ttf",
    ROOT / "tools" / "resort_assets" / "fonts" / "DoomResort-Enamel.ttf",
)
EXPECTED_GLYPHS = {
    *range(0x20, 0x7F),
    *range(0xA0, 0x149),
    *range(0x14A, 0x17F),
    *range(0x218, 0x21C),
    *map(ord, "–—‘’“”„…"),
}


def read_ttf_cmap_and_advances(path: Path):
    data = path.read_bytes()
    num_tables = struct.unpack(">H", data[4:6])[0]
    tables = {}
    for i in range(num_tables):
        tag, _, offset, length = struct.unpack(">4sIII", data[12 + i * 16 : 28 + i * 16])
        tables[tag.decode("latin1")] = data[offset : offset + length]

    num_hmetrics = struct.unpack(">H", tables["hhea"][34:36])[0]
    hmtx = tables["hmtx"]
    advances = [struct.unpack(">H", hmtx[i * 4 : i * 4 + 2])[0] for i in range(num_hmetrics)]
    num_glyphs = struct.unpack(">H", tables["maxp"][4:6])[0]
    if num_glyphs > num_hmetrics:
        advances.extend([advances[-1]] * (num_glyphs - num_hmetrics))

    cmap = tables["cmap"]
    _, subtables = struct.unpack(">HH", cmap[:4])
    mapping = {}
    for i in range(subtables):
        platform, encoding, offset = struct.unpack(">HHI", cmap[4 + i * 8 : 12 + i * 8])
        fmt = struct.unpack(">H", cmap[offset : offset + 2])[0]
        if (platform, encoding, fmt) == (3, 1, 4):
            seg_count = struct.unpack(">H", cmap[offset + 6 : offset + 8])[0] // 2
            pos = offset + 14
            ends = struct.unpack(f">{seg_count}H", cmap[pos : pos + 2 * seg_count])
            pos += 2 * seg_count + 2
            starts = struct.unpack(f">{seg_count}H", cmap[pos : pos + 2 * seg_count])
            pos += 2 * seg_count
            deltas = struct.unpack(f">{seg_count}h", cmap[pos : pos + 2 * seg_count])
            pos += 2 * seg_count
            range_off_base = pos
            range_offs = struct.unpack(f">{seg_count}H", cmap[pos : pos + 2 * seg_count])
            for idx in range(seg_count):
                if starts[idx] == 0xFFFF:
                    break
                for code in range(starts[idx], ends[idx] + 1):
                    if range_offs[idx] == 0:
                        gid = (code + deltas[idx]) & 0xFFFF
                    else:
                        gpos = range_off_base + idx * 2 + range_offs[idx] + (code - starts[idx]) * 2
                        gid = struct.unpack(">H", cmap[gpos : gpos + 2])[0]
                        if gid != 0:
                            gid = (gid + deltas[idx]) & 0xFFFF
                    if gid != 0:
                        mapping[code] = gid
            break
    return mapping, advances


def read_png_size(path: Path):
    header = path.read_bytes()[:24]
    if header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR":
        raise ValueError(f"Invalid PNG header in {path.name}.")
    return struct.unpack(">II", header[16:24])


def read_model(path):
    with path.open("rb") as model:
        magic, version, size, length, kind = struct.unpack("<4sIII4s", model.read(20))
        if (magic, version, kind) != (b"glTF", 2, b"JSON") or path.stat().st_size != size:
            raise ValueError(f"Invalid GLB header in {path.name}.")
        return json.loads(model.read(length))


class ModelTests(unittest.TestCase):
    def test_scene_zero_and_embedded_images_are_available(self):
        for path in MODELS.glob("*.glb"):
            with self.subTest(model=path.name):
                model = read_model(path)
                self.assertTrue(model["scenes"][0]["nodes"])
                for image in model.get("images", []):
                    self.assertEqual(image["mimeType"], "image/png")
                    self.assertIn("bufferView", image)

    def test_scenery_triangle_budgets(self):
        def triangles(name):
            model = read_model(MODELS / f"{name}.glb")
            return sum(
                model["accessors"][part["indices"]]["count"] // 3
                for mesh in model["meshes"]
                for part in mesh["primitives"]
            )

        for model, original in (
            ("snow_fir", "spruce_tall"),
            ("pine", "spruce_tall"),
            ("spa_hotel", "hotel_panelak"),
            ("outcrop", "spruce_tall"),
            ("iron_lamp", "prop_lamp"),
        ):
            with self.subTest(model=model):
                self.assertLess(triangles(model), triangles(original))
        for model, limit in (("chalet", 2000), ("shelter", 930)):
            with self.subTest(model=model):
                self.assertLessEqual(triangles(model), limit)

    def test_spruce_levels_keep_one_coloured_mesh_and_a_matching_outline(self):
        def spruce(name):
            model = read_model(MODELS / f"{name}.glb")
            self.assertEqual(len(model["meshes"]), 1)
            parts = model["meshes"][0]["primitives"]
            self.assertEqual(len(parts), 1)
            attributes = parts[0]["attributes"]
            self.assertIn("NORMAL", attributes)
            self.assertIn("COLOR_0", attributes)
            bounds = model["accessors"][attributes["POSITION"]]
            count = model["accessors"][parts[0]["indices"]]["count"] // 3
            return count, bounds["min"] + bounds["max"]

        for size, limit in (("small", 2928), ("tall", 4848)):
            with self.subTest(size=size):
                near, detailed = spruce(f"spruce_{size}")
                far, simple = spruce(f"spruce_{size}_far")
                self.assertLessEqual(near, limit)
                self.assertLess(far, near / 4)
                self.assertEqual(simple, detailed)

    def test_water_is_visible_above_the_solid_tub(self):
        model = read_model(MODELS / "prop_hottub.glb")
        tops = {}
        for primitive in model["meshes"][0]["primitives"]:
            material = model["materials"][primitive["material"]]["name"]
            positions = model["accessors"][primitive["attributes"]["POSITION"]]
            tops[material] = positions["max"][1]
        self.assertGreater(tops["HotWater"], tops["Wood"])
        self.assertLess(tops["HotWater"] - tops["Wood"], 0.03)

    def test_embedded_and_sign_fonts_cover_expected_glyphs_with_tabular_digits(self):
        for font in FONTS:
            with self.subTest(font=font.name):
                self.assertTrue(font.is_file())
                cmap, advances = read_ttf_cmap_and_advances(font)
                missing = EXPECTED_GLYPHS - cmap.keys()
                self.assertEqual(missing, set())
                digit_widths = {advances[cmap[ord(ch)]] for ch in "0123456789"}
                self.assertEqual(len(digit_widths), 1)

    def test_treeline_contains_two_rows_of_four_rgba_sprites(self):
        atlas = TEXTURES / "treeline.png"
        self.assertEqual(read_png_size(atlas), (4 * 512, 2 * 768))
        self.assertEqual(atlas.read_bytes()[24:26], bytes([8, 6]))

    def test_the_ball_has_its_own_snow_maps(self):
        for channel in ("albedo", "normal"):
            ball = TEXTURES / f"ball_{channel}.png"
            piste = TEXTURES / f"snow_{channel}.png"
            self.assertEqual(read_png_size(ball), (512, 512))
            self.assertNotEqual(ball.read_bytes(), piste.read_bytes())

    def test_guest_sizes_share_ground_level_and_small_guests_have_yellow_trim(self):
        def height(name):
            model = read_model(MODELS / f"{name}.glb")
            parts = model["meshes"][0]["primitives"]
            positions = [model["accessors"][p["attributes"]["POSITION"]] for p in parts]
            self.assertAlmostEqual(min(a["min"][1] for a in positions), 0.0, places=4)
            if name.endswith("_small"):
                self.assertIn("ParkaMustard", {m["name"] for m in model["materials"]})
            return max(a["max"][1] for a in positions)

        for role in ("skier", "walker", "onlooker", "indoor_tourist"):
            self.assertAlmostEqual(height(f"{role}_small") / height(f"{role}_big"), 0.68, places=3)
        for role in ("sledder", "bobsledder", "cop"):
            self.assertGreater(height(role), 1.0)

    def test_visitors_share_one_vertex_coloured_cloth_per_model(self):
        names = ["cop", "sledder", "bobsledder"]
        for role in ("skier", "walker", "onlooker", "indoor_tourist"):
            names.extend([f"{role}_big", f"{role}_small"])
        total = 0
        for name in names:
            model = read_model(MODELS / f"{name}.glb")
            materials = model["materials"]
            total += len(materials)
            parts = model["meshes"][0]["primitives"]
            cloth = [part for part in parts if materials[part["material"]]["name"] == "WinterCloth"]
            self.assertEqual(len(cloth), 1, name)
            self.assertIn("COLOR_0", cloth[0]["attributes"], name)
        # Each StandardMaterial consumes six slots in the D3D12 sampler heap.
        self.assertLessEqual(total, 46)

    def test_resort_sign_textures_match_their_panel_dimensions(self):
        expected = {
            "sign_arch.png": (1024, 252),
            "sign_welcome.png": (768, 360),
            "sign_prost.png": (768, 360),
            "sign_aterizat.png": (768, 360),
            "sign_congres.png": (768, 360),
            "sign_palat.png": (1024, 248),
            "sign_mici.png": (768, 210),
            "sign_hotel.png": (768, 316),
            "sign_primaria.png": (1024, 192),
        }
        for name, size in expected.items():
            with self.subTest(sign=name):
                self.assertEqual(read_png_size(TEXTURES / name), size)
