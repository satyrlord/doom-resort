"""
Generate Doom Resort models and textures with Blender 5.3.1.
See README.md for the command. Output goes to the assets folder and src/view/sign_glyphs.json.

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
from resort_assets import ASSETS, MODELS_DIR, TEX_DIR, buildings, cabana, hosts, people, props, spruce, street, town, treeline, vehicles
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
    cabana.build(mats)
    street.build(mats)
    buildings.build_hotel_panelak(mats)
    buildings.build_grand_arch(mats)
    buildings.build_gondola_tower(mats)
    buildings.build_gondola_cabin(mats)
    buildings.build_gazebo(mats)
    buildings.build_hottub(mats)
    buildings.build_palace_finale(mats)
    town.build_town(mats)

    # Nature & Resort Props
    spruce.build_spruces()
    props.build_props(mats)

    # Bystanders & Trophies
    people.build_people(mats)
    props.build_trophies(mats)
    treeline.bake()

    # The host builder replaces every scene in the file, so it runs last.
    hosts.build_hosts(mats)
    hosts.build_glyphs(
        str(ASSETS.parent / "src" / "ui" / "fonts" / "DoomResort-Slogan.ttf"),
        ASSETS.parent / "src" / "view" / "sign_glyphs.json",
    )

    print("[done] Export complete.")


if __name__ == "__main__":
    main()
