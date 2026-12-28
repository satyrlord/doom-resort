"""Mesh construction, material assignment and GLB export."""

import math
import os

import bmesh
import bpy
from mathutils import Euler, Matrix

from . import MODELS_DIR


def reset_objects():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for mesh in list(bpy.data.meshes):
        if mesh.users == 0:
            bpy.data.meshes.remove(mesh)


def apply_box_uv(bm, scale=0.35):
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        n = face.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in face.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * scale, co.z * scale)
            else:
                loop[uv_layer].uv = (co.x * scale, co.z * scale)


class AssetBuilder:
    def __init__(self, name):
        self.name = name
        self.objs = []

    def _finish_bm(self, bm, mat, part_name="part", smooth=False, uv_scale=0.35, custom_uv=False):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if not custom_uv:
            apply_box_uv(bm, uv_scale)
        mesh = bpy.data.meshes.new(f"{self.name}_{part_name}")
        bm.to_mesh(mesh)
        bm.free()
        if smooth:
            mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        obj = bpy.data.objects.new(f"{self.name}_{part_name}", mesh)
        obj.data.materials.append(mat)
        bpy.context.collection.objects.link(obj)
        self.objs.append(obj)
        return obj

    def box(self, size, loc, mat, rot=(0, 0, 0), bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="box"):
        bm = bmesh.new()
        sx, sy, sz = size
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((sx, sy, sz, 1.0))
        bmesh.ops.create_cube(bm, size=1.0, matrix=m)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def sign_panel(self, width, height, loc, mat, rot=(0, 0, 0), name="sign"):
        """Flat panel facing -Y in Blender with exact [0,1] UV mapping so sign text reads upright."""
        bm = bmesh.new()
        hw, hh = width * 0.5, height * 0.5
        v0 = bm.verts.new((-hw, 0.0, -hh))
        v1 = bm.verts.new((hw, 0.0, -hh))
        v2 = bm.verts.new((hw, 0.0, hh))
        v3 = bm.verts.new((-hw, 0.0, hh))
        f = bm.faces.new((v0, v1, v2, v3))
        uv_layer = bm.loops.layers.uv.verify()
        uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        for loop, uv in zip(f.loops, uvs):
            loop[uv_layer].uv = uv
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
        bmesh.ops.transform(bm, matrix=m, verts=bm.verts)
        return self._finish_bm(bm, mat, name, smooth=False, custom_uv=True)

    def cyl(self, r1, r2, depth, loc, mat, segs=16, rot=(0, 0, 0), smooth=True, uv_scale=0.35, name="cyl"):
        bm = bmesh.new()
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()
        bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            cap_tris=False,
            segments=segs,
            radius1=r1,
            radius2=r2,
            depth=depth,
            matrix=m,
        )
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def sphere(self, radius, loc, mat, segs=16, rings=10, scale=(1, 1, 1), rot=(0, 0, 0), smooth=True, name="sph"):
        bm = bmesh.new()
        m = Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((*scale, 1.0))
        bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=radius, matrix=m)
        # Blender can return UV sphere faces in a different order each run.
        faces = sorted(bm.faces, key=lambda face: tuple(face.calc_center_median()))
        for index, face in enumerate(faces):
            face.index = index
        bm.faces.sort()
        return self._finish_bm(bm, mat, name, smooth=smooth)

    def wheel(self, radius, width, loc, m_rubber, m_rim, rot=(0, math.pi / 2, 0), name="wheel"):
        self.cyl(radius, radius, width, loc, m_rubber, segs=18, rot=rot, smooth=True, name=f"{name}_tire")
        self.cyl(radius * 0.56, radius * 0.56, width + 0.03, loc, m_rim, segs=12, rot=rot, smooth=True, name=f"{name}_rim")

    def prism_y(self, pts_xz, length_y, loc, mat, bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="prism"):
        """Extrude a 2D polygon in the XZ plane along Y centered at loc."""
        bm = bmesh.new()
        hy = length_y * 0.5
        front = [bm.verts.new((px, -hy, pz)) for (px, pz) in pts_xz]
        back = [bm.verts.new((px, hy, pz)) for (px, pz) in pts_xz]
        bm.faces.new(front)
        bm.faces.new(list(reversed(back)))
        n = len(pts_xz)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((front[i], back[i], back[j], front[j]))
        bmesh.ops.transform(bm, matrix=Matrix.Translation(loc), verts=bm.verts)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def prism_x(self, pts_yz, width_x, loc, mat, bevel=0.0, segs=2, smooth=False, uv_scale=0.35, name="prismx"):
        """Extrude a 2D polygon in the YZ plane along X centered at loc."""
        bm = bmesh.new()
        hx = width_x * 0.5
        left = [bm.verts.new((-hx, py, pz)) for (py, pz) in pts_yz]
        right = [bm.verts.new((hx, py, pz)) for (py, pz) in pts_yz]
        bm.faces.new(list(reversed(left)))
        bm.faces.new(right)
        n = len(pts_yz)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((left[i], left[j], right[j], right[i]))
        bmesh.ops.transform(bm, matrix=Matrix.Translation(loc), verts=bm.verts)
        if bevel > 0.0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segs, affect="EDGES", clamp_overlap=True)
        return self._finish_bm(bm, mat, name, smooth=smooth, uv_scale=uv_scale)

    def export(self, filename):
        bpy.ops.object.select_all(action="DESELECT")
        for o in self.objs:
            o.select_set(True)
        if self.objs:
            bpy.context.view_layer.objects.active = self.objs[0]
        # Keep each model in a single object with separate material slots.
        if len(self.objs) > 1:
            bpy.ops.object.join()
        out_path = os.path.join(MODELS_DIR, filename)
        bpy.ops.export_scene.gltf(
            filepath=out_path,
            export_format="GLB",
            use_selection=True,
            export_apply=True,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
            export_yup=True,
        )
        size_kb = os.path.getsize(out_path) / 1024.0
        print(f"  -> {filename} ({size_kb:.1f} KB)")
        reset_objects()
