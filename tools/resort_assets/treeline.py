"""Render the spruce silhouettes used outside the playable strip."""

import math

import bpy
from mathutils import Vector

from . import TEX_DIR
from .geometry import reset_objects
from .materials import vertex_material
from .spruce import Spruce


def plant(column, row, material):
    # More branches than the playable meshes. These only exist during the bake.
    height, tiers, lean = [(10, 10, -0.02), (12, 17, 0.045), (7, 12, 0.02), (15, 20, -0.065)][column]
    snow = [1.09, 1.0, 0.79, 1.04][column] if row else 0.0
    tree = Spruce(False, snow)
    tree.grow(height, tiers)
    for p in tree.points:
        p.x += lean * p.z * p.z / height
    # Leave transparent guard bands between adjacent cells, including at the tip.
    width = max(abs(p.x) for p in tree.points)
    obj = tree.object(material)
    obj.scale = (0.455 / width, 1.24 / height, 1.24 / height)
    obj.location = (column - 1.5, 0.0, row * 1.5 - 1.4)


def bake():
    scene = bpy.context.scene
    material = vertex_material("Treeline", roughness=0.85)
    for col in range(4):
        for row in range(2):
            plant(col, row, material)

    camera = bpy.data.cameras.new("Treeline")
    camera.type = "ORTHO"
    camera.ortho_scale = 4.0
    scene.camera = bpy.data.objects.new("Camera", camera)
    scene.collection.objects.link(scene.camera)
    scene.camera.location = (0.0, -6.0, 0.0)
    scene.camera.rotation_euler = (math.pi / 2, 0.0, 0.0)

    # A broad overhead light gives the branches depth. The game applies the
    # current district's light colour, exposure and fog to the sprites.
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.color = (0.69, 0.76, 0.90)
    lamp = bpy.data.lights.new("Soft sun", "SUN")
    lamp.energy = 2.4
    lamp.angle = 0.45
    sun = bpy.data.objects.new("Sun", lamp)
    scene.collection.objects.link(sun)
    sun.rotation_euler = Vector((-0.45, 0.52, -1.0)).to_track_quat("-Z", "Y").to_euler()
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 16
    scene.cycles.max_bounces = 1
    scene.cycles.use_denoising = True
    scene.cycles.use_adaptive_sampling = False
    scene.render.film_transparent = True
    scene.render.resolution_x = 2048
    scene.render.resolution_y = 1536
    scene.render.resolution_percentage = 100
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(TEX_DIR / "treeline.png")
    bpy.ops.render.render(write_still=True)
    reset_objects()
