//! Scenery outside the ski run. All samples use world coordinates, including
//! the last row of one chunk and the first row of the next.
mod forest;
mod ridges;

use bevy::{prelude::*, render::mesh::PrimitiveTopology};
use doom_resort::{
    config::{CHUNK_LENGTH, PISTE_HALF_WIDTH, TERRAIN_HALF_WIDTH},
    content::{Biome, MapBook, Season, Zone},
    terrain::MountainTerrain,
};
use rand::{Rng, SeedableRng, rngs::StdRng};

const SNOW: Vec3 = Vec3::new(0.73, 0.81, 0.94);

/// Keep the entire row at 52 m and the trees planted by the simulation.
/// Only the outermost 26 m of the bank can drop below the original surface.
fn drift(u: f32, d: f32, mountain: f32) -> f32 {
    let shore = ((u.abs() - 53.0) / 19.0).clamp(0.0, 1.0);
    let outer = ((u.abs() - 72.0) / (TERRAIN_HALF_WIDTH - 72.0)).clamp(0.0, 1.0);
    let wind = 0.45 + 0.31 * (u * 0.34 + d * 0.13).sin() + 0.23 * (u * 0.21 - d * 0.24).sin();
    let snow = wind.max(0.0) * shore * (0.86 + outer * 5.0);
    let cut = 0.55 + 0.45 * (d * 0.021 + 0.74 * (d * 0.046).cos() + u.signum() * 1.9).sin();
    snow - outer * outer * cut * (6.0 + 29.0 * mountain)
}

pub(super) fn snow_row(terrain: &MountainTerrain, d: f32) -> impl Fn(f32) -> (f32, Vec3) + '_ {
    let row = terrain.surface_row(d);
    let center = terrain.center_x(d);
    let slope = terrain.center_slope_dx(d);
    let mountain = 1.0 - terrain.mode.progress(d);
    move |x| {
        let u = x - center;
        let (height, normal) = row(x);
        if u.abs() <= 52.5 {
            return (height, normal);
        }
        // Add the drift's gradient at fixed world X, including through bends.
        let sample = |dx, dd| drift(u + dx - slope * dd, d + dd, mountain);
        let dx = sample(-0.5, 0.0) - sample(0.5, 0.0);
        let dz = sample(0.0, 0.5) - sample(0.0, -0.5);
        let tilted = normal / normal.y + Vec3::new(dx, 0.0, dz);
        (height + sample(0.0, 0.0), tilted.normalize())
    }
}

fn ground(terrain: &MountainTerrain, u: f32, d: f32) -> Vec3 {
    let x = terrain.center_x(d) + u;
    let y = terrain.height_at(x, d) + drift(u, d, 1.0 - terrain.mode.progress(d));
    Vec3::new(x, y, -d)
}

#[derive(Default)]
pub(super) struct Facets {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Facets {
    fn face(&mut self, points: [Vec3; 3], colors: [Vec3; 3]) {
        self.positions.extend(points.map(|v| v.to_array()));
        self.colors.extend(colors.map(|c| c.extend(1.0).to_array()));
    }

    pub(super) fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Vec3) {
        self.face([a, b, c], [color; 3]);
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_computed_flat_normals()
    }
}

fn cover(zone: &Zone) -> f32 {
    match zone.season {
        Season::Winter => 1.0,
        Season::Spring => 0.42,
        Season::Autumn => 0.16,
        Season::Summer => 0.0,
    }
}

/// Split limestone along tilted beds. The pale upper faces carry a ledge of
/// snow. Recessed faces below the ledge receive less light.
fn limestone(mesh: &mut Facets, root: Vec3, size: Vec3, snow: f32, rng: &mut StdRng) {
    let rock = Vec3::new(0.205, 0.19, 0.18) * rng.gen_range(0.62..1.36);
    let tilt = rng.gen_range(-0.39..0.39);
    let outline: [Vec3; 7] = std::array::from_fn(|i| {
        let angle = std::f32::consts::TAU * i as f32 / 7.0 + rng.gen_range(-0.21..0.21);
        let (s, c) = angle.sin_cos();
        Vec3::new(c, s * tilt + rng.gen_range(-0.18..0.18), s) * rng.gen_range(0.69..1.23)
    });
    let mut lower = outline.map(|p| root + size * (p - Vec3::Y));
    for (rise, width, tint) in [
        (0.37, 1.0, rock * 0.77),
        (0.50, 0.77, rock.lerp(SNOW, snow * 0.77)),
        (0.89, 0.57, rock),
        (0.97, 0.43, rock.lerp(SNOW, snow)),
    ] {
        let upper = outline.map(|p| {
            let shift = Vec3::new(tilt * rise, rise, tilt * 0.46 * rise);
            root + size * (shift + p * (width + rng.gen_range(-0.12..0.12)))
        });
        for i in 0..outline.len() {
            let j = (i + 1) % outline.len();
            let shade = tint * rng.gen_range(0.77..1.06);
            mesh.triangle(lower[i], upper[i], lower[j], shade);
            mesh.triangle(lower[j], upper[i], upper[j], tint);
        }
        lower = upper;
    }
    let top = root + size * Vec3::new(tilt, 1.08, 0.0);
    for i in 0..outline.len() {
        mesh.triangle(
            lower[i],
            top,
            lower[(i + 1) % outline.len()],
            rock.lerp(SNOW, snow),
        );
    }
}

fn crags(
    mesh: &mut Facets,
    terrain: &MountainTerrain,
    maps: &MapBook,
    rng: &mut StdRng,
    start: f32,
    side: f32,
) {
    let d = start + rng.gen_range(0.23..0.77) * CHUNK_LENGTH;
    let zone = maps.zone(terrain.mode, d);
    let chance = match zone.biome {
        Biome::Ridge => 0.86,
        Biome::Forest | Biome::FirWood => 0.48,
        Biome::Meadow => 0.24,
        Biome::Park | Biome::Streets => 0.0,
    };
    if !rng.gen_bool(chance) {
        return;
    }
    let height = rng.gen_range(11.0..25.0) * (1.0 - terrain.mode.progress(d) * 0.75);
    for _ in 0..9 {
        let u = rng.gen_range(65.0..91.0);
        let root = ground(terrain, side * u, d + rng.gen_range(-17.0..17.0));
        let scale = (u - 56.0) / 35.0;
        let size = Vec3::new(12.0, height * rng.gen_range(0.46..1.22), 16.0) * scale;
        limestone(mesh, root, size, cover(zone), rng);
    }
}

/// Cool the snow under dense stands without a second shadow pass.
pub(super) fn forest_shade(zone: &Zone, u: f32, d: f32) -> Vec3 {
    let edge = ((u.abs() - PISTE_HALF_WIDTH) / 12.0).clamp(0.0, 1.0);
    let density = forest::density(u, d) * f32::from(zone.trees_per_100m) / 40.0;
    Vec3::new(0.16, 0.12, 0.06) * edge * density
}

pub(super) struct Landscape {
    pub stone: Mesh,
    pub trees: Vec<forest::Grove>,
}

pub(super) fn banks(
    terrain: &MountainTerrain,
    maps: &MapBook,
    start: f32,
    software: bool,
) -> Landscape {
    let mut mesh = Facets::default();
    let mut trees = Vec::with_capacity(2);
    let mut uv = Vec::new();
    let seed = u64::from(start.to_bits()) + terrain.mode as u64;
    let mut rng = StdRng::seed_from_u64(seed);
    for side in [-1.0, 1.0] {
        let mut woods = forest::Woods::default();
        let first = mesh.positions.len();
        crags(&mut mesh, terrain, maps, &mut rng, start, side);
        let ridge = mesh.positions.len();
        ridges::build(&mut mesh, &mut woods, terrain, maps, start, side, software);
        // Project the beds uphill on both sides. High peaks use finer grain.
        for (i, &[x, y, z]) in mesh.positions.iter().enumerate().skip(first) {
            let scale = if i < ridge { 24.0 } else { 13.0 };
            uv.push([
                (z + side * x * 0.19) / scale,
                (0.12 * z - y - side * x * 0.68) / scale,
            ]);
        }
        // Forest detail must not change the rocks on the opposite bank.
        let mut plants = StdRng::seed_from_u64(seed ^ (u64::from(side.to_bits()) << 32));
        forest::grove(
            &mut woods,
            terrain,
            maps,
            &mut plants,
            start,
            side,
            software,
        );
        trees.extend(woods.finish());
    }
    let stone = mesh
        .mesh()
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    Landscape { stone, trees }
}

#[cfg(test)]
mod tests {
    use super::*;
    use doom_resort::routes::GameMode;

    fn positions(mesh: &Mesh) -> &[[f32; 3]] {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
    }

    #[test]
    fn each_bank_uses_one_sprite_batch_with_four_triangles_per_tree() {
        use bevy::render::mesh::VertexAttributeValues;
        let terrain = MountainTerrain::new(GameMode::Extended);
        let maps = MapBook::default();
        for cpu in [false, true] {
            let woods = banks(&terrain, &maps, 240.0, cpu).trees;
            assert_eq!(woods.len(), 2);
            for grove in woods {
                let mesh = grove.mesh;
                let p = positions(&mesh);
                assert_eq!(p.len() % 6, 0);
                assert_eq!(mesh.indices().unwrap().len(), p.len() * 2);
                for part in p.as_chunks::<6>().0 {
                    assert!(
                        part.iter()
                            .all(|v| v[0] == part[0][0] && v[2] == part[0][2])
                    );
                    assert!(part[4][1] > part[0][1]);
                }
                let Some(VertexAttributeValues::Float32x2(uv)) =
                    mesh.attribute(Mesh::ATTRIBUTE_UV_0)
                else {
                    panic!("missing atlas coordinates")
                };
                assert!(uv.iter().flatten().all(|n| (0.0..=1.0).contains(n)));
                let Some(VertexAttributeValues::Float32x2(offsets)) =
                    mesh.attribute(Mesh::ATTRIBUTE_UV_1)
                else {
                    panic!("missing card offsets")
                };
                for (&point, &[offset, _]) in p.iter().zip(offsets) {
                    let center = Vec3::from(grove.bounds.center);
                    let extent = Vec3::from(grove.bounds.half_extents);
                    let delta = (Vec3::from_array(point) - center).abs()
                        + Vec3::new(offset.abs(), 0.0, offset.abs());
                    assert!(delta.cmple(extent + Vec3::splat(1e-4)).all());
                }
            }
        }
    }

    #[test]
    fn drifts_leave_the_piste_and_its_outer_rows_unchanged() {
        for mode in GameMode::ALL {
            let terrain = MountainTerrain::new(mode);
            for d in (0..=mode.distance() as u32).step_by(3) {
                let d = d as f32;
                let visual = snow_row(&terrain, d);
                let original = terrain.surface_row(d);
                for u in [-52.0, -50.0, -40.0, 0.0, 40.0, 50.0, 52.0] {
                    let x = terrain.center_x(d) + u;
                    assert_eq!(visual(x), original(x));
                }
                for u in [-90.0, -72.0, 62.0, 80.0] {
                    let x = terrain.center_x(d) + u;
                    let (y, n) = visual(x);
                    assert!(n.is_normalized() && n.y > 0.0);
                    assert!((y - ground(&terrain, u, d).y).abs() < 0.0001);
                }
            }
        }
    }

    #[test]
    fn scenery_stays_outside_the_playable_banks_on_every_bend() {
        let maps = MapBook::default();
        for mode in GameMode::ALL {
            let terrain = MountainTerrain::new(mode);
            for chunk in 0..=(mode.distance() / CHUNK_LENGTH).ceil() as i32 {
                let Landscape { stone, trees } =
                    banks(&terrain, &maps, chunk as f32 * CHUNK_LENGTH, false);
                for &[x, y, z] in positions(&stone) {
                    assert!(y.is_finite() && (x - terrain.center_x(-z)).abs() > 52.0);
                }
                for grove in trees {
                    use bevy::render::mesh::VertexAttributeValues;
                    let Some(VertexAttributeValues::Float32x2(offsets)) =
                        grove.mesh.attribute(Mesh::ATTRIBUTE_UV_1)
                    else {
                        panic!("missing card offsets")
                    };
                    for (&[x, y, z], &[width, _]) in positions(&grove.mesh).iter().zip(offsets) {
                        for dz in [-width.abs(), 0.0, width.abs()] {
                            assert!(
                                y.is_finite()
                                    && (x - terrain.center_x(-z + dz)).abs() - width.abs()
                                        > doom_resort::config::PISTE_HALF_WIDTH,
                                "{mode:?} at {x}, {z}"
                            );
                        }
                    }
                }
            }
        }
    }
}
