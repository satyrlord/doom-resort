//! Desktop rendering systems for simulation entities.
pub mod camera;
pub mod debris;
mod models;
pub mod snowball;
pub mod terrain;

use crate::{lighting::*, particles::*, preview::RequiredAssets};
use bevy::prelude::*;
use doom_resort::{GameSet, snowball::Snowball, state::WorldReset};

use camera::*;
use debris::*;
use models::*;
use snowball::*;
use terrain::*;

pub struct ResortViewPlugin;

impl Plugin for ResortViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RequiredAssets>()
            .init_resource::<CameraRig>()
            .add_systems(
                Startup,
                (
                    setup_lighting_and_camera,
                    setup_terrain_visuals,
                    setup_particles,
                    setup_debris_pool,
                    load_resort_assets,
                ),
            )
            .add_systems(PostStartup, setup_snowball)
            .add_systems(
                Update,
                (
                    (reset_view, clear_run_effects).run_if(on_event::<WorldReset>),
                    (
                        attach_resort_scenes,
                        roll_snowball,
                        update_zone_lighting,
                        (
                            update_camera_rig,
                            refresh_terraces,
                            stream_terrain_chunks,
                            update_trench_ribbon,
                        )
                            .chain(),
                        (spawn_debris_bursts, update_debris).chain(),
                        (
                            snow_trail,
                            spawn_snow_bursts,
                            spawn_slam_waves,
                            update_particles,
                        )
                            .chain()
                            .after(update_camera_rig),
                        attach_trophies,
                    ),
                )
                    .chain()
                    .in_set(GameSet::Present),
            );
    }
}

fn reset_view(
    mut commands: Commands,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rig: ResMut<CameraRig>,
    mut player: Single<(&Snowball, &mut Transform)>,
    mut slots: Query<&mut Visibility, With<TrophySlot>>,
    mut trophies: ResMut<TrophyAssets>,
) {
    reset_terrain_chunks(&mut commands, &mut visuals, &mut meshes);
    *rig = CameraRig::default();
    let (ball, transform) = &mut *player;
    **transform = Transform::from_translation(ball.pos()).with_scale(Vec3::splat(ball.radius));
    trophies.next_slot = 0;
    for mut visibility in &mut slots {
        *visibility = Visibility::Hidden;
    }
}

/// Remove short-lived effects so that they do not leak into the menu or next run.
fn clear_run_effects(
    mut commands: Commands,
    short_lived: Query<Entity, With<SlamRing>>,
    mut particles: Query<(&mut Particle, &mut Visibility), Without<DebrisChunk>>,
    mut debris: Query<(&mut DebrisChunk, &mut Visibility)>,
) {
    for entity in &short_lived {
        commands.entity(entity).despawn_recursive();
    }
    for (mut particle, mut visibility) in &mut particles {
        particle.active = false;
        *visibility = Visibility::Hidden;
    }
    for (mut chunk, mut visibility) in &mut debris {
        chunk.active = false;
        *visibility = Visibility::Hidden;
    }
}
