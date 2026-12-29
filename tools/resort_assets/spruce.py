"""Build each Norway spruce twice from one set of branches."""

import math
import random

import bpy
from mathutils import Vector

from .geometry import AssetBuilder
from .materials import make_mat

UP = Vector((0, 0, 1))
SNOW = Vector((0.82, 0.89, 0.98))


class Spruce:
    def __init__(self, distant):
        self.distant = distant
        self.points = []
        self.tints = []
        self.faces = []

    def vertex(self, point, tint):
        self.points.append(point)
        self.tints.extend((*tint, 1.0))
        return len(self.points) - 1

    def plume(self, start, end, across, up, tint, sides):
        """Taper a tuft of needles or a cap of snow along a drooping branch."""
        first = self.vertex(start, tint * 0.52)
        last = self.vertex(end, tint)
        previous = None
        # A single broad cross section keeps the crown full at a distance.
        sections = [(0.63, 1.23)] if self.distant else [(0.33, 0.91), (0.72, 1.0)]
        for t, width in sections:
            middle = start.lerp(end, t) + up * 0.36
            ring = []
            for i in range(sides):
                angle = math.tau * i / sides
                lift = math.sin(angle)
                point = middle + (across * math.cos(angle) + up * lift) * width
                ring.append(self.vertex(point, tint * (0.78 + 0.22 * lift)))
            for i, index in enumerate(ring):
                if previous is None:
                    self.faces.append((first, index, ring[i - 1]))
                else:
                    self.faces.append((previous[i - 1], previous[i], index, ring[i - 1]))
            previous = ring
        for i, index in enumerate(previous):
            self.faces.append((previous[i - 1], index, last))

    def branch(self, start, axis, length, thickness, drop, spread, tint, cover):
        across = UP.cross(axis)
        end = start + (axis - UP * drop) * length
        width = across * (spread * length)
        deep = UP * thickness

        def shoots(t):
            base = start.lerp(end, t)
            outer = base + (end - start) * 0.29 - deep * 0.92
            return base, (outer - width, outer + width)

        if self.distant:
            # Keep both drooping outer tips. Removing them changes the outline
            # against the snow as the camera approaches.
            centre = start.lerp(end, 0.63) + deep * 0.36
            _, tips = shoots(0.65)
            ring = (centre + width, centre + deep, centre - width, *tips)
            self.tuft(start, end, ring, tint)
        else:
            self.plume(start, end, width, deep, tint, 6)
            for t in (0.42, 0.65):
                base, tips = shoots(t)
                for tip in tips:
                    self.spike(base, tip, width * 0.42, deep * 0.65, tint)
        self.plume(
            start + deep * 0.63,
            start.lerp(end, cover) + deep * 0.88,
            width * 0.89,
            deep * 0.87,
            SNOW * cover,
            5 if self.distant else 7,
        )

    def spike(self, base, tip, width, deep, tint):
        middle = base.lerp(tip, 0.44)
        self.tuft(base, tip, (middle + v for v in (width, deep, -width, -deep)), tint)

    def tuft(self, base, tip, points, tint):
        a = self.vertex(base, tint * 0.55)
        b = self.vertex(tip, tint * 0.83)
        ring = [self.vertex(point, tint) for point in points]
        for i, index in enumerate(ring):
            self.faces.extend([(a, index, ring[i - 1]), (ring[i - 1], index, b)])

    def grow(self, height, tiers):
        rng = random.Random(int(height * 100) + tiers * 17)
        east = Vector((height, 0, 0))
        north = Vector((0, height, 0))
        pine = Vector((0.033, 0.129, 0.082))
        self.plume(
            -UP * 0.055 * height, UP * 0.98 * height, east * 0.033, north * 0.033,
            Vector((0.18, 0.093, 0.047)), 6,
        )
        for level in range(tiers):
            t = level / (tiers - 1)
            radius = height * (0.30 - 0.229 * t)
            count = min(7, tiers - level + 4)
            angle = level * 2.4 + rng.random()
            for i in range(count):
                a = angle + math.tau * i / count + rng.uniform(-0.15, 0.15)
                z = height * (0.19 + 0.75 * t + rng.uniform(-0.019, 0.019))
                self.branch(
                    UP * z, Vector((math.cos(a), math.sin(a), 0)),
                    radius * rng.uniform(0.82, 1.16),
                    height * (0.052 - 0.022 * t),
                    rng.uniform(0.34, 0.57), rng.uniform(0.25, 0.39),
                    pine * rng.uniform(0.65, 1.35), rng.uniform(0.70, 0.97),
                )
        self.spike(UP * height * 0.83, UP * height * 1.03, east * 0.061, north * 0.061, pine)
        self.spike(UP * height * 0.93, UP * height * 1.05, east * 0.042, north * 0.042, SNOW)

    def export(self, filename, mat):
        mesh = bpy.data.meshes.new("Spruce")
        mesh.from_pydata(self.points, [], self.faces)
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        colors = mesh.color_attributes.new(name="Tint", type="FLOAT_COLOR", domain="POINT")
        colors.data.foreach_set("color", self.tints)
        mesh.materials.append(mat)
        obj = bpy.data.objects.new("Spruce", mesh)
        bpy.context.collection.objects.link(obj)
        builder = AssetBuilder("spruce")
        builder.objs.append(obj)
        builder.export(filename)


def build_spruces():
    mat = make_mat("Spruce", roughness=0.85)
    nodes = mat.node_tree.nodes
    color = nodes.new("ShaderNodeVertexColor")
    color.layer_name = "Tint"
    mat.node_tree.links.new(color.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
    for size, height, tiers in (("small", 5.5, 5), ("tall", 11.5, 8)):
        for suffix in ("", "_far"):
            tree = Spruce(distant=bool(suffix))
            tree.grow(height, tiers)
            tree.export(f"spruce_{size}{suffix}.glb", mat)
