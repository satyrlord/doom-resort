"""
Generate Doom Resort models and textures with Blender 5.3.1.
See README.md for the command. Output goes to the assets folder next to tools.

Coordinate convention:
  - Origin at bottom-center (0, 0, 0) resting on Z = 0 in Blender (Y = 0 in Bevy).
  - Front of every building/arch/billboard/vehicle faces Blender -Y (Bevy +Z, facing uphill
    toward the approaching snowball and camera). Rotate by PI around Y in Bevy when an entity
    faces downhill (-Z).
  - Real-world meter scale.
"""

from pathlib import Path
import sys

import bpy

# Blender does not put the directory of a --python script on its module path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from resort_assets import MODELS_DIR, TEX_DIR, buildings, props, town, vehicles
from resort_assets.materials import build_materials
from resort_assets.textures import generate_textures


def main():
    MODELS_DIR.mkdir(parents=True, exist_ok=True)
    TEX_DIR.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    tex = generate_textures()
    mats = build_materials(tex)
    print("[models] Building GLB models...")

    # Vehicles
    vehicles.build_dacia(mats, mats["dacia_cream"], "dacia_cream.glb")
    vehicles.build_dacia(mats, mats["dacia_blue"], "dacia_blue.glb")
    vehicles.build_dacia(mats, mats["dacia_red"], "dacia_red.glb")
    vehicles.build_lada_niva(mats)
    vehicles.build_trabant(mats)
    vehicles.build_ikarus_bus(mats)
    vehicles.build_tractor_plow(mats)

    # Buildings & Mega-Landmarks
    buildings.build_kiosk_mici(mats)
    buildings.build_cabana_lodge(mats)
    buildings.build_hotel_panelak(mats)
    buildings.build_grand_arch(mats)
    buildings.build_gondola_tower(mats)
    buildings.build_gondola_cabin(mats)
    buildings.build_gazebo(mats)
    buildings.build_hottub(mats)
    buildings.build_palace_finale(mats)
    town.build_town(mats)

    # Nature & Resort Props
    props.build_spruce(mats, 5.5, 5, "spruce_small.glb")
    props.build_spruce(mats, 11.5, 8, "spruce_tall.glb")
    props.build_props(mats)

    # Bystanders & Trophies
    props.build_bystander(mats, mats["parka_red"], mats["ski_red"], mats["skin_a"], mats["fur_brown"], True, "skier_red.glb")
    props.build_bystander(mats, mats["parka_teal"], mats["ski_teal"], mats["skin_b"], mats["fur_grey"], True, "skier_teal.glb")
    props.build_bystander(mats, mats["parka_mustard"], mats["ski_mustard"], mats["skin_a"], mats["fur_brown"], True, "skier_mustard.glb")
    props.build_bystander(mats, mats["parka_plum"], mats["ski_red"], mats["skin_a"], mats["fur_grey"], False, "tourist_plum.glb")
    props.build_bystander(mats, mats["parka_olive"], mats["ski_teal"], mats["skin_b"], mats["fur_brown"], False, "tourist_olive.glb")
    props.build_trophies(mats)

    print("[done] Export complete.")


if __name__ == "__main__":
    main()
