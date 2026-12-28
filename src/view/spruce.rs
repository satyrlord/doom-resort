//! Snow-covered spruces for the software renderer. Both levels share the
//! original tree's origin, height and colors, with a single material per tree.

use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy::render::{mesh::PrimitiveTopology, view::visibility::VisibilityRange};
use doom_resort::world_gen::Model;
use std::ops::Range;

#[derive(Resource)]
pub(super) struct Spruces {
    small: Tree,
    tall: Tree,
    material: Handle<StandardMaterial>,
}

struct Tree {
    near: Handle<Mesh>,
    far: Handle<Mesh>,
    transition: Range<f32>,
}

impl Tree {
    fn new(meshes: &mut Assets<Mesh>, height: f32, tiers: usize) -> Self {
        Self {
            near: meshes.add(spruce(height, tiers, 14)),
            far: meshes.add(spruce(height, tiers, 7)),
            // Both sizes change at the same apparent height in the view.
            transition: height * 16.0..height * 20.0,
        }
    }
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Spruces {
        small: Tree::new(&mut meshes, 5.5, 5),
        tall: Tree::new(&mut meshes, 11.5, 8),
        material: materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            ..default()
        }),
    });
}

impl Spruces {
    pub fn attach(&self, object: &mut EntityCommands, model: Model) -> bool {
        let tree = match model {
            Model::SpruceSmall => &self.small,
            Model::SpruceTall => &self.tall,
            _ => return false,
        };
        // Keep the physics transform on the parent, including during a tumble.
        object.insert(Visibility::Inherited).with_children(|root| {
            for (mesh, start_margin, end_margin) in [
                (&tree.near, 0.0..0.0, tree.transition.clone()),
                (&tree.far, tree.transition.clone(), 270.0..335.0),
            ] {
                root.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(self.material.clone()),
                    VisibilityRange {
                        start_margin,
                        end_margin,
                        use_aabb: false,
                    },
                ));
            }
        });
        true
    }
}

const BARK: [f32; 4] = [0.22, 0.14, 0.09, 1.0];
const PINE: [f32; 4] = [0.09, 0.24, 0.13, 1.0];
const DARK: [f32; 4] = [0.06, 0.18, 0.10, 1.0];
const SNOW: [f32; 4] = [0.92, 0.95, 0.99, 1.0];

#[derive(Default)]
struct Branches {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Branches {
    fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) {
        self.positions
            .extend([a.to_array(), b.to_array(), c.to_array()]);
        self.colors.extend([color; 3]);
    }

    fn tier(&mut self, level: usize, tiers: usize, sides: usize) {
        let step = 0.94 / tiers as f32;
        let y = 0.045 + step * level as f32;
        let radius = 0.30 * (1.0 - (y - 0.045) * 0.92);
        let tip = Vec3::Y * (y + step * 1.65).min(1.05);
        let green = if level.is_multiple_of(2) { PINE } else { DARK };
        // The distant mesh keeps every branch tip and snow line. The near
        // mesh adds a shallow recess between tips and closes the underside.
        let edge = |i: usize| {
            let spoke = i * (14 / sides);
            let outer = spoke.is_multiple_of(2);
            let r = if outer { radius } else { radius * 0.76 };
            let rise = if outer { 0.0 } else { radius * 0.12 };
            let p = radial(spoke, 14, level as f32 * 1.33) * r;
            (
                p + Vec3::Y * (y + rise),
                p * 0.88 + Vec3::Y * (y + rise + step * 0.45),
            )
        };
        for i in 0..sides {
            let (a, top_a) = edge(i);
            let (b, top_b) = edge((i + 1) % sides);
            if sides == 14 {
                self.triangle(Vec3::Y * y, a, b, DARK);
            }
            self.triangle(a, top_a, b, green);
            self.triangle(b, top_a, top_b, green);
            self.triangle(top_a, tip, top_b, SNOW);
        }
    }
}

fn radial(i: usize, sides: usize, angle: f32) -> Vec3 {
    let a = angle + std::f32::consts::TAU * i as f32 / sides as f32;
    Vec3::new(a.cos(), 0.0, a.sin())
}

fn spruce(height: f32, tiers: usize, sides: usize) -> Mesh {
    let mut tree = Branches::default();
    for i in 0..6 {
        let a = radial(i, 6, 0.0) * 0.058;
        let b = radial((i + 1) % 6, 6, 0.0) * 0.058;
        tree.triangle(a, Vec3::Y * 0.95, b, BARK);
        tree.triangle(Vec3::ZERO, a, b, BARK);
    }
    for level in 0..tiers {
        tree.tier(level, tiers, sides);
    }
    for p in &mut tree.positions {
        *p = p.map(|x| x * height);
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, tree.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, tree.colors)
        .with_computed_flat_normals()
}

/// One combined mesh per chunk for the forest outside the playable banks.
pub(super) fn tree_line(
    terrain: &doom_resort::terrain::MountainTerrain,
    maps: &doom_resort::content::MapBook,
    start: f32,
) -> Option<Mesh> {
    use doom_resort::{config::CHUNK_LENGTH, content::Season};
    use rand::{Rng, SeedableRng};
    let mut rng =
        rand::rngs::StdRng::seed_from_u64(u64::from(start.to_bits()) + terrain.mode as u64);
    let mut woods = Branches::default();
    for side in [-1.0, 1.0] {
        for _ in 0..69 {
            let d = start + rng.gen_range(0.0..CHUNK_LENGTH);
            let zone = maps.zone(terrain.mode, d);
            if rng.gen_range(0..40) >= zone.trees_per_100m {
                continue;
            }
            let edge = 66.0 + (d * 0.021 + side).sin() * 7.0;
            let x = terrain.center_x(d) + side * rng.gen_range(edge..96.0);
            let root = Vec3::new(x, terrain.height_at(x, d) - 1.4, -d);
            let height = rng.gen_range(6.5..15.5);
            woods.fir(root, height, zone.season == Season::Winter);
        }
    }
    if woods.positions.is_empty() {
        return None;
    }
    Some(
        Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, woods.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, woods.colors)
            .with_computed_flat_normals(),
    )
}

impl Branches {
    fn fir(&mut self, root: Vec3, height: f32, snow: bool) {
        for level in 0..4 {
            let base = root + Vec3::Y * height * level as f32 * 0.21;
            let tip = base + Vec3::Y * height * 0.386;
            let width = height * (0.221 - level as f32 * 0.035);
            let edge = |i| base + radial(i, 6, level as f32 * 1.14) * width;
            for i in 0..6 {
                let (a, b) = (edge(i), edge((i + 1) % 6));
                let color = if level % 2 == 0 {
                    [0.026, 0.086, 0.043, 1.0]
                } else {
                    [0.013, 0.065, 0.046, 1.0]
                };
                self.triangle(a, tip, b, color);
                if snow {
                    let top = tip + Vec3::Y * 0.18;
                    let cap = |p: Vec3| p.lerp(tip, 0.41) + (p - base) * 0.06;
                    self.triangle(cap(a), top, cap(b), [0.39, 0.48, 0.54, 1.0]);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn distant_trees_keep_the_near_trees_tips_and_snow_lines() {
    use bevy::render::mesh::VertexAttributeValues;
    for (height, tiers) in [(5.5, 5), (11.5, 8)] {
        let near = spruce(height, tiers, 14);
        let far = spruce(height, tiers, 7);
        let positions = |mesh: &Mesh| {
            let Some(VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("Missing branch positions");
            };
            p.iter()
                .map(|point| point.map(f32::to_bits))
                .collect::<std::collections::HashSet<_>>()
        };
        assert!(positions(&far).is_subset(&positions(&near)));
    }
}
