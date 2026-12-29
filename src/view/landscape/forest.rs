//! One batch of upright, tapered tree sprites per bank and terrain section.
use super::{cover, ground};
use bevy::{
    prelude::*,
    render::{
        mesh::{Indices, MeshAabb, PrimitiveTopology},
        primitives::Aabb,
    },
};
use doom_resort::{
    config::{CHUNK_LENGTH, PISTE_HALF_WIDTH},
    content::{Biome, MapBook},
    terrain::MountainTerrain,
};
use rand::{Rng, rngs::StdRng};

pub(crate) struct Grove {
    pub mesh: Mesh,
    pub bounds: Aabb,
}

#[derive(Default)]
pub(super) struct Woods {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    offsets: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
    widest: f32,
}

impl Woods {
    pub(super) fn plant(
        &mut self,
        root: Vec3,
        height: f32,
        narrow: bool,
        snow: f32,
        rng: &mut StdRng,
    ) {
        let spread = height * (if narrow { 0.19 } else { 0.27 }) * rng.gen_range(0.8..1.15);
        self.widest = self.widest.max(spread);
        let column = rng.gen_range(0..4) as f32;
        let row = if rng.gen_range(0.0..1.0) < snow {
            0.0
        } else {
            1.0
        };
        let flip = if rng.gen_bool(0.5) { -1.0 } else { 1.0 };
        let tint = Vec3::new(0.80, 1.02, 1.18)
            .lerp(Vec3::new(1.24, 1.08, 0.82), rng.gen_range(0.0..1.0))
            * rng.gen_range(0.86..1.30);
        let base = self.positions.len() as u32;
        // The narrow tip removes large transparent corners from the rasterizer.
        for (t, width) in [(0.0, 1.0), (0.38, 0.82), (1.0, 0.36)] {
            let shade = tint * (0.69 + 0.47 * t);
            let pivot = root + Vec3::Y * (height * (t * 1.13 - 0.07));
            for side in [-width, width] {
                self.positions.push(pivot.to_array());
                self.offsets.push([spread * side, side * 0.35]);
                self.uvs.push([
                    (column + 0.5 + side * flip * 0.5) * 0.25,
                    (row + 1.0 - t) * 0.5,
                ]);
                self.colors.push(shade.extend(1.0).to_array());
            }
        }
        for i in [base, base + 2] {
            self.indices.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2]);
        }
    }

    pub(super) fn finish(self) -> Option<Grove> {
        if self.positions.is_empty() {
            return None;
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.offsets)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices));
        let mut bounds = mesh.compute_aabb()?;
        // The shader can turn the full width along either axis.
        bounds.half_extents.x += self.widest;
        bounds.half_extents.z += self.widest;
        Some(Grove { mesh, bounds })
    }
}

/// Open glades between stands instead of spacing the trees in parallel rows.
pub(super) fn density(u: f32, d: f32) -> f32 {
    let light = (d * 0.057 + u * 0.09).sin() + 0.67 * (d * 0.028 - u * 0.17).cos();
    (0.72 + light * 0.59).clamp(0.05, 1.0)
}

pub(super) fn grove(
    woods: &mut Woods,
    terrain: &MountainTerrain,
    maps: &MapBook,
    rng: &mut StdRng,
    start: f32,
    side: f32,
    software: bool,
) {
    // Limit overlap on the back of a stand, especially on the CPU.
    let columns = if software { 5 } else { 7 };
    for row in 0..12 {
        for col in 0..columns {
            let d = start + (row as f32 + rng.gen_range(0.06..0.94)) * CHUNK_LENGTH / 12.0;
            let zone = maps.zone(terrain.mode, d);
            // Close the valley beyond the finish, well past the celebration camera.
            let beyond = ((d - terrain.mode.distance() - 115.0) / 135.0).clamp(0.0, 1.0);
            let inner = (PISTE_HALF_WIDTH + 11.0) * (1.0 - beyond);
            let u = side
                * (inner + (96.0 - inner) * col as f32 / columns as f32 + rng.gen_range(-2.2..2.2));
            let stand = density(u, d);
            if rng.gen_range(0.0..40.0) >= f32::from(zone.trees_per_100m) * stand {
                continue;
            }
            let narrow = zone.biome == Biome::FirWood;
            let height = rng.gen_range(5.5..15.5) * (0.78 + 0.38 * stand);
            let root = ground(terrain, u, d) - Vec3::Y * 0.24;
            woods.plant(root, height, narrow, cover(zone), rng);
        }
    }
}
