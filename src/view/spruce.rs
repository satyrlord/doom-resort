//! Each spruce has two meshes with the same root, height and branch layout.

use super::landscape::Facets;
use crate::{display::SoftwareRenderer, preview::RequiredAssets};
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy::render::view::visibility::VisibilityRange;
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
    fn software(meshes: &mut Assets<Mesh>, height: f32, tiers: usize) -> Self {
        Self {
            near: meshes.add(spruce(height, tiers, 14)),
            far: meshes.add(spruce(height, tiers, 7)),
            // At 540p the same apparent tree height occurs at 3/4 of the
            // distance used by the 720p graphics card profile.
            transition: height * 10.5..height * 12.0,
        }
    }

    fn load(server: &AssetServer, required: &mut RequiredAssets, size: &str, height: f32) -> Self {
        // The generator bakes the snow and needles into one coloured primitive.
        let mut mesh = |suffix: &str| {
            let label = GltfAssetLabel::Primitive {
                mesh: 0,
                primitive: 0,
            };
            let handle = server.load(label.from_asset(format!("models/spruce_{size}{suffix}.glb")));
            required.track(&handle);
            handle
        };
        Self {
            near: mesh(""),
            far: mesh("_far"),
            transition: height * 14.0..height * 16.0,
        }
    }
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
    software: Option<Res<SoftwareRenderer>>,
    preview: Option<Res<crate::preview::PreviewCapture>>,
) {
    let mut tree = |size, height, tiers| {
        if software.is_some() {
            if preview.is_some() {
                Tree::load(&server, &mut required, size, height);
            }
            Tree::software(&mut meshes, height, tiers)
        } else {
            Tree::load(&server, &mut required, size, height)
        }
    };
    commands.insert_resource(Spruces {
        small: tree("small", 5.5, 5),
        tall: tree("tall", 11.5, 8),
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

const BARK: Vec3 = Vec3::new(0.22, 0.14, 0.09);
const PINE: Vec3 = Vec3::new(0.09, 0.24, 0.13);
const DARK: Vec3 = Vec3::new(0.06, 0.18, 0.10);
const SNOW: Vec3 = Vec3::new(0.92, 0.95, 0.99);

impl Facets {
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
    let mut tree = Facets::default();
    for i in 0..6 {
        let a = radial(i, 6, 0.0) * 0.058;
        let b = radial((i + 1) % 6, 6, 0.0) * 0.058;
        tree.triangle(a, Vec3::Y * 0.95, b, BARK);
        tree.triangle(Vec3::ZERO, a, b, BARK);
    }
    for level in 0..tiers {
        tree.tier(level, tiers, sides);
    }
    tree.mesh().scaled_by(Vec3::splat(height))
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
