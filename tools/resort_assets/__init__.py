"""Blender asset builders for the current checkout."""

from pathlib import Path


ASSETS = Path(__file__).resolve().parents[2] / "assets"
MODELS_DIR = ASSETS / "models"
TEX_DIR = ASSETS / "textures"
