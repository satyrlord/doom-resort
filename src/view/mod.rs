//! Desktop rendering systems for simulation entities.
pub mod camera;
pub(crate) mod caught;
pub mod debris;
mod models;
mod powder;
pub mod snowball;
mod spruce;
pub mod terrain;
pub(crate) mod track;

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
        if app.get_sub_app(bevy::render::RenderApp).is_some() {
            app.add_plugins(MaterialPlugin::<track::SnowSurface>::default());
        } else {
            app.init_asset::<track::SnowSurface>();
        }
        app.init_resource::<RequiredAssets>()
            .init_resource::<CameraRig>()
            .add_systems(
                Startup,
                (
                    setup_lighting_and_camera,
                    software_lighting.run_if(resource_exists::<crate::display::SoftwareRenderer>),
                    setup_terrain_visuals,
                    track::setup_track_shader,
                    setup_particles,
                    powder::setup,
                    setup_debris_pool,
                    load_resort_assets,
                    spruce::setup.run_if(resource_exists::<crate::display::SoftwareRenderer>),
                ),
            )
            .add_systems(PostStartup, setup_snowball)
            .add_systems(
                PostUpdate,
                powder::update
                    .after(bevy::render::camera::CameraUpdateSystem)
                    .before(bevy::ui::UiSystem::Layout),
            )
            .add_systems(
                Update,
                (
                    (reset_view, clear_run_effects).run_if(on_event::<WorldReset>),
                    (
                        support_buildings,
                        (
                            attach_resort_scenes,
                            clear_sightline.after(update_camera_rig),
                        )
                            .chain(),
                        update_snowfall,
                        roll_snowball,
                        (caught::catch_guest, caught::roll_guest)
                            .chain()
                            .after(attach_resort_scenes)
                            .after(roll_snowball)
                            .after(update_camera_rig),
                        update_zone_lighting,
                        (
                            update_camera_rig,
                            stream_terrain_chunks,
                            track::update_track,
                        )
                            .chain(),
                        (spawn_debris_bursts, update_debris).chain(),
                        (spawn_snow_bursts, spawn_slam_waves, update_particles)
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
    mut surfaces: ResMut<Assets<track::SnowSurface>>,
    mut rig: ResMut<CameraRig>,
    mut player: Single<(&Snowball, &mut Transform)>,
    mut slots: Query<&mut Visibility, With<TrophySlot>>,
    mut trophies: ResMut<TrophyAssets>,
) {
    reset_terrain_chunks(&mut commands, &mut visuals, &mut surfaces);
    *rig = CameraRig::default();
    let (ball, transform) = &mut *player;
    **transform = Transform::from_translation(ball.pos()).with_scale(Vec3::splat(ball.radius));
    trophies.next_slot = 0;
    for mut visibility in &mut slots {
        *visibility = Visibility::Hidden;
    }
}

type RunEffect = Or<(With<SlamRing>, With<caught::CaughtGuest>)>;

/// Remove short-lived effects so that they do not leak into the menu or next run.
fn clear_run_effects(
    mut commands: Commands,
    short_lived: Query<Entity, RunEffect>,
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
