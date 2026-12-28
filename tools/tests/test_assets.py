"""Check the model data that the desktop loads without starting Blender."""

import json
from pathlib import Path
import struct
import unittest


MODELS = Path(__file__).resolve().parents[2] / "assets" / "models"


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

    def test_water_is_visible_above_the_solid_tub(self):
        model = read_model(MODELS / "prop_hottub.glb")
        tops = {}
        for primitive in model["meshes"][0]["primitives"]:
            material = model["materials"][primitive["material"]]["name"]
            positions = model["accessors"][primitive["attributes"]["POSITION"]]
            tops[material] = positions["max"][1]
        self.assertGreater(tops["HotWater"], tops["Wood"])
        self.assertLess(tops["HotWater"] - tops["Wood"], 0.03)
