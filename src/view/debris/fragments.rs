//! Broken edges, bent panels and snowy boughs. Build each mesh once.
use super::super::landscape::Facets;
use bevy::prelude::*;

pub(super) fn tint(mut mesh: Mesh, color: Vec3) -> Mesh {
    use bevy::render::mesh::VertexAttributeValues;
    let tint = color.extend(1.0);
    if let Some(VertexAttributeValues::Float32x4(colors)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for c in colors {
            *c = (Vec4::from_array(*c) * tint).to_array();
        }
    } else {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![tint.to_array(); mesh.count_vertices()],
        );
    }
    mesh
}

/// Cut around a counterclockwise outline in the XY plane. The front and
/// back meet the broken edge at different angles.
fn shard<const N: usize>(outline: [[f32; 2]; N], depth: f32, bevel: f32) -> Mesh {
    let edge = outline.map(|[x, y]| Vec3::new(x, y, depth * x * y));
    let inset = edge.map(|p| p * (1.0 - bevel) + Vec3::Z * depth);
    let mut faces = Facets::default();
    for i in 0..N {
        let j = (i + 1) % N;
        let (a, b) = (edge[i], edge[j]);
        let (c, d) = (inset[i], inset[j]);
        let side = Vec3::splat(0.58 + 0.12 * (i % 3) as f32);
        faces.triangle(Vec3::Z * (depth * 1.24), c, d, Vec3::ONE);
        faces.triangle(a, b, d, side);
        faces.triangle(a, d, c, side);
        faces.triangle(-Vec3::Z * (depth * 0.38), b, a, Vec3::splat(0.82));
    }
    faces.mesh()
}

pub(super) fn wood() -> Mesh {
    shard(
        [
            [-0.8, -0.13],
            [0.59, -0.14],
            [0.92, -0.04],
            [0.67, 0.01],
            [0.84, 0.14],
            [-0.7, 0.13],
            [-0.6, 0.04],
        ],
        0.115,
        0.06,
    )
}

pub(super) fn glass() -> Mesh {
    shard(
        [[-0.46, -0.22], [0.48, -0.11], [-0.06, 0.34], [-0.39, 0.08]],
        0.023,
        0.04,
    )
}

pub(super) fn masonry() -> Mesh {
    shard(
        [
            [-0.5, -0.07],
            [-0.23, -0.31],
            [0.28, -0.34],
            [0.45, 0.1],
            [0.21, 0.35],
            [-0.34, 0.28],
        ],
        0.48,
        0.37,
    )
}

pub(super) fn panel() -> Mesh {
    shard(
        [
            [-0.66, -0.26],
            [0.52, -0.28],
            [0.65, 0.11],
            [0.4, 0.32],
            [-0.52, 0.30],
        ],
        0.14,
        0.15,
    )
}

/// Two leaves folded down the spine, with a masthead and columns on each side.
pub(super) fn newspaper() -> Mesh {
    let mut faces = Facets::default();
    let paper = Vec3::new(0.92, 0.85, 0.65);
    for sign in [-1.0, 1.0] {
        let point = |x: f32, y| Vec3::new(x * sign, y, x * 0.42);
        for (start, end, color) in [
            (-0.38, -0.07, paper),
            (-0.07, 0.12, Vec3::splat(0.19)),
            (0.12, 0.19, paper),
            (0.19, 0.30, Vec3::new(0.68, 0.04, 0.02)),
            (0.30, 0.38, paper),
        ] {
            let a = point(0.0, start);
            let b = point(0.49, start);
            let c = point(0.49, end);
            let d = point(0.0, end);
            faces.triangle(a, b, c, color);
            faces.triangle(a, c, d, color);
            faces.triangle(a, c, b, color);
            faces.triangle(a, d, c, color);
        }
    }
    faces.mesh()
}

pub(super) fn branch() -> Mesh {
    let mut faces = Facets::default();
    let pine = Vec3::new(0.04, 0.17, 0.10);
    let snow = Vec3::new(0.82, 0.90, 1.0);
    for i in 0..4 {
        let x = -0.75 + 0.33 * i as f32;
        let root = Vec3::X * x;
        let tip = Vec3::new(x + 0.65, 0.09, 0.0);
        let width = 0.38 - 0.055 * i as f32;
        let left = root - Vec3::Z * width;
        let right = root + Vec3::Z * width;
        let top = root + Vec3::Y * 0.19;
        faces.triangle(left, top, tip, pine);
        faces.triangle(right, tip, top, snow);
        faces.triangle(left, tip, right, pine * 0.53);
        faces.triangle(left, right, top, pine * 0.79);
    }
    faces.mesh()
}

#[cfg(test)]
#[test]
fn broken_edges_have_finite_normals_and_face_outwards() {
    use bevy::render::mesh::VertexAttributeValues;
    for mesh in [wood(), glass(), masonry(), panel(), branch()] {
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("Missing normals")
        };
        assert!(normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
        let Some(VertexAttributeValues::Float32x3(vertices)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("Missing vertices")
        };
        let volume: f32 = vertices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| {
                Vec3::from_array(p[0]).dot(Vec3::from_array(p[1]).cross(Vec3::from_array(p[2])))
            })
            .sum();
        assert!(volume > 0.0);
    }
    let paper = newspaper();
    let Some(VertexAttributeValues::Float32x3(normals)) = paper.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("Missing newspaper normals")
    };
    assert!(normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
}
