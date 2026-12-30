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


def read_glb(path):
    with path.open("rb") as model:
        magic, version, size, length, kind = struct.unpack("<4sIII4s", model.read(20))
        if (magic, version, kind) != (b"glTF", 2, b"JSON") or path.stat().st_size != size:
            raise ValueError(f"Invalid GLB header in {path.name}.")
        data = json.loads(model.read(length))
        bin_len, bin_kind = struct.unpack("<I4s", model.read(8))
        if bin_kind != b"BIN\x00":
            raise ValueError(f"Invalid BIN chunk in {path.name}.")
        return data, model.read(bin_len)


def read_model(path):
    return read_glb(path)[0]


def read_accessor(gltf, blob, index):
    acc = gltf["accessors"][index]
    view = gltf["bufferViews"][acc["bufferView"]]
    offset = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    fmt = {5126: "f", 5123: "H", 5125: "I", 5121: "B"}[acc["componentType"]]
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[acc["type"]]
    stride = view.get("byteStride", struct.calcsize(fmt) * width)
    unpack = struct.Struct(f"<{width}{fmt}").unpack_from
    return [unpack(blob, offset + i * stride) if width > 1 else unpack(blob, offset + i * stride)[0] for i in range(acc["count"])]


def inv_rotate(quat, point):
    qx, qy, qz, qw = -quat[0], -quat[1], -quat[2], quat[3]
    tx = 2.0 * (qy * point[2] - qz * point[1])
    ty = 2.0 * (qz * point[0] - qx * point[2])
    tz = 2.0 * (qx * point[1] - qy * point[0])
    return (
        point[0] + qw * tx + (qy * tz - qz * ty),
        point[1] + qw * ty + (qz * tx - qx * tz),
        point[2] + qw * tz + (qx * ty - qy * tx),
    )


def triangle_hits_box(v0, v1, v2, low, high):
    center = [(low[i] + high[i]) * 0.5 for i in range(3)]
    half = [(high[i] - low[i]) * 0.5 for i in range(3)]
    u0 = [v0[i] - center[i] for i in range(3)]
    u1 = [v1[i] - center[i] for i in range(3)]
    u2 = [v2[i] - center[i] for i in range(3)]
    for i in range(3):
        if max(u0[i], u1[i], u2[i]) < -half[i] or min(u0[i], u1[i], u2[i]) > half[i]:
            return False
    edges = (
        [u1[i] - u0[i] for i in range(3)],
        [u2[i] - u1[i] for i in range(3)],
        [u0[i] - u2[i] for i in range(3)],
    )
    normal = [
        edges[0][1] * edges[1][2] - edges[0][2] * edges[1][1],
        edges[0][2] * edges[1][0] - edges[0][0] * edges[1][2],
        edges[0][0] * edges[1][1] - edges[0][1] * edges[1][0],
    ]
    if abs(sum(normal[i] * u0[i] for i in range(3))) > sum(half[i] * abs(normal[i]) for i in range(3)):
        return False
    for edge in edges:
        for axis in ((0.0, -edge[2], edge[1]), (edge[2], 0.0, -edge[0]), (-edge[1], edge[0], 0.0)):
            proj = (
                axis[0] * u0[0] + axis[1] * u0[1] + axis[2] * u0[2],
                axis[0] * u1[0] + axis[1] * u1[1] + axis[2] * u1[2],
                axis[0] * u2[0] + axis[1] * u2[1] + axis[2] * u2[2],
            )
            radius = half[0] * abs(axis[0]) + half[1] * abs(axis[1]) + half[2] * abs(axis[2])
            if max(proj) < -radius or min(proj) > radius:
                return False
    return True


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

    def test_cabana_is_a_single_closed_exterior(self):
        model = read_model(MODELS / "cabana_lodge.glb")
        self.assertEqual(len(model["nodes"]), 1)
        self.assertEqual(len(model["meshes"]), 1)
        parts = model["meshes"][0]["primitives"]
        self.assertLessEqual(sum(model["accessors"][p["indices"]]["count"] // 3 for p in parts), 1600)
        self.assertIn("Wood", {mat["name"] for mat in model["materials"]})

    def test_only_the_two_civic_halls_have_removable_facades_and_loose_furnishings(self):
        halls = {
            "palace_finale": (["CongressSeat"] * 10, 3.52, 14),
            "town_hall": (["WaitingBench"] * 6 + ["Palm"] * 2, 1.425, 11),
        }
        for path in MODELS.glob("*.glb"):
            model = read_model(path)
            names = [node["name"].split(".")[0] for node in model["nodes"]]
            if path.stem not in halls:
                self.assertFalse({"Interior", "CongressSeat", "WaitingBench", "Palm"}.intersection(names), path)
                continue
            loose, floor, width = halls[path.stem]
            self.assertCountEqual(names, ["Facade", "Structure", "Interior", *loose])
            triangles = 0
            locations = set()
            for node, name in zip(model["nodes"], names):
                parts = model["meshes"][node["mesh"]]["primitives"]
                triangles += sum(model["accessors"][p["indices"]]["count"] // 3 for p in parts)
                if name not in loose:
                    self.assertEqual(node.get("translation", [0, 0, 0]), [0, 0, 0])
                    continue
                self.assertEqual(len(parts), 1)
                self.assertIn("COLOR_0", parts[0]["attributes"])
                x, y, z = node["translation"]
                bounds = model["accessors"][parts[0]["attributes"]["POSITION"]]
                self.assertAlmostEqual(bounds["min"][1] + y, floor, delta=0.01)
                self.assertLess(abs(x) + bounds["max"][0], width)
                self.assertLessEqual(max(abs(v) for key in ("min", "max") for v in bounds[key]), 1.3)
                self.assertNotIn((x, z), locations)
                locations.add((x, z))
            self.assertLessEqual(triangles, 12000)

    def test_street_furniture_uses_solid_lettering_and_one_paint_material(self):
        for name, limit in (("newsstand", 1200), ("phone_booth", 700)):
            model = read_model(MODELS / f"{name}.glb")
            self.assertEqual(len(model["materials"]), 1)
            parts = model["meshes"][0]["primitives"]
            self.assertEqual(len(parts), 1)
            self.assertIn("COLOR_0", parts[0]["attributes"])
            self.assertLessEqual(model["accessors"][parts[0]["indices"]]["count"] // 3, limit)
            position = model["accessors"][parts[0]["attributes"]["POSITION"]]
            self.assertAlmostEqual(position["min"][1], 0.0, places=4)
        bus = read_model(MODELS / "ikarus_bus.glb")
        self.assertLessEqual(len(bus["materials"]), 10)
        self.assertIn("BusPaint", {mat["name"] for mat in bus["materials"]})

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

    def test_each_host_building_has_one_sign_anchor_and_a_small_budget(self):
        data = read_model(MODELS / "hosts.glb")
        self.assertEqual(len(data["scenes"]), 24)
        self.assertLessEqual(len(data["materials"]), 8)

        def branch(index):
            node = data["nodes"][index]
            return [node] + [n for child in node.get("children", []) for n in branch(child)]

        for scene in data["scenes"]:
            nodes = [n for root in scene["nodes"] for n in branch(root)]
            anchors = [n for n in nodes if n["name"].startswith("Sign")]
            self.assertEqual(len(anchors), 0 if "_sign_" in scene["name"] else 1, scene["name"])
            triangles = sum(
                data["accessors"][part["indices"]]["count"] // 3
                for n in nodes
                if "mesh" in n
                for part in data["meshes"][n["mesh"]]["primitives"]
            )
            self.assertLessEqual(triangles, 4_500, scene["name"])

    def test_host_signs_stay_clear_of_their_buildings_and_rest_on_both_posts(self):
        data, blob = read_glb(MODELS / "hosts.glb")
        panels = {
            "hotel": ([-3.35, -0.10, -0.08], [3.35, 2.20, 0.14]),
            "hostel": ([-3.35, -0.08, -0.08], [3.35, 2.15, 0.12]),
            "motel": ([-3.45, -0.24, -0.08], [4.16, 2.34, 0.10]),
            "pensiune": ([-3.40, -0.10, -0.07], [3.40, 2.20, 0.17]),
        }
        for scene in data["scenes"]:
            if "_sign_" in scene["name"]:
                continue
            kind = scene["name"].split("_")[1]
            nodes = [data["nodes"][index] for index in scene["nodes"]]
            anchor = next(node for node in nodes if node["name"].startswith("Sign"))
            body = next(node for node in nodes if "mesh" in node)
            origin = anchor.get("translation", [0.0, 0.0, 0.0])
            rotation = anchor.get("rotation", [0.0, 0.0, 0.0, 1.0])
            panel_low, panel_high = panels[kind]
            posts = [False, False]
            for part in data["meshes"][body["mesh"]]["primitives"]:
                positions = read_accessor(data, blob, part["attributes"]["POSITION"])
                indices = read_accessor(data, blob, part["indices"])
                for i in range(0, len(indices), 3):
                    tri = [
                        inv_rotate(
                            rotation,
                            (
                                positions[indices[i + k]][0] - origin[0],
                                positions[indices[i + k]][1] - origin[1],
                                positions[indices[i + k]][2] - origin[2],
                            ),
                        )
                        for k in range(3)
                    ]
                    self.assertFalse(
                        triangle_hits_box(*tri, panel_low, panel_high),
                        f"{scene['name']} clips its sign panel",
                    )
                    self.assertFalse(
                        triangle_hits_box(*tri, [-3.0, 0.05, 0.08], [3.0, 2.05, 0.50]),
                        f"{scene['name']} blocks its sign lettering",
                    )
                    for idx, px in enumerate((-2.4, 2.4)):
                        if triangle_hits_box(*tri, [px - 0.08, -0.95, -0.15], [px + 0.08, 0.95, -0.01]):
                            posts[idx] = True
            self.assertEqual(posts, [True, True], f"{scene['name']} sign post lacks support")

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
