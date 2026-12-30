//! Each spruce has two meshes with the same root, height and branch layout.

use crate::loading::RequiredAssets;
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
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
) {
    commands.insert_resource(Spruces {
        small: Tree::load(&server, &mut required, "small", 5.5),
        tall: Tree::load(&server, &mut required, "tall", 11.5),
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
