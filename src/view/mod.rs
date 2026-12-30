//! Desktop rendering systems for simulation entities.
pub(crate) mod avalanche;
pub mod camera;
pub(crate) mod caught;
pub mod debris;
mod host_signs;
mod lamps;
mod landscape;
mod models;
mod occlusion;
pub(crate) mod powder;
mod reflections;
pub mod snowball;
mod spruce;
pub mod terrain;
pub(crate) mod track;
pub(crate) mod treeline;

use crate::{
    lighting::*,
    loading::{RequiredAssets, UntilReady},
    particles::*,
};
use bevy::prelude::*;
use bevy::{pbr::NotShadowCaster, render::view::NoFrustumCulling};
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
            app.add_plugins((
                occlusion::OcclusionPlugin,
                MaterialPlugin::<track::SnowSurface>::default(),
                MaterialPlugin::<lamps::Shaft> {
                    prepass_enabled: false,
                    shadows_enabled: false,
                    ..default()
                },
                MaterialPlugin::<treeline::Treeline> {
                    prepass_enabled: false,
                    shadows_enabled: false,
                    ..default()
                },
            ));
        } else {
            app.init_asset::<track::SnowSurface>()
                .init_asset::<lamps::Shaft>()
                .init_asset::<treeline::Treeline>();
        }
        app.init_resource::<RequiredAssets>()
            .init_resource::<CameraRig>()
            .add_observer(prepare_impacts)
            .add_observer(prepare_halls)
            .add_systems(
                Startup,
                (
                    setup_lighting_and_camera,
                    lamps::setup,
                    (setup_terrain_visuals, treeline::setup).chain(),
                    track::setup_track_shader,
                    setup_particles,
                    setup_debris_pool,
                    load_resort_assets,
                    host_signs::setup,
                    spruce::setup,
                ),
            )
            .add_systems(PostStartup, (setup_snowball, powder::setup))
            .add_systems(
                OnEnter(doom_resort::state::AppState::FinaleClimax),
                powder::clear,
            )
            .add_systems(OnEnter(doom_resort::state::AppState::Report), powder::clear)
            .add_systems(
                Update,
                (
                    (reset_view, clear_run_effects, powder::clear).run_if(on_event::<WorldReset>),
                    (
                        support_buildings,
                        (
                            attach_resort_scenes,
                            host_signs::attach_host_signs,
                            clear_sightline.after(update_camera_rig),
                        )
                            .chain(),
                        update_snowfall,
                        (cut_away_shell, light_halls).after(update_camera_rig),
                        powder::update.after(update_camera_rig),
                        avalanche::update.after(update_camera_rig),
                        roll_snowball,
                        (caught::catch_guest, caught::roll_guest)
                            .chain()
                            .after(attach_resort_scenes)
                            .after(roll_snowball)
                            .after(update_camera_rig),
                        update_zone_lighting,
                        lamps::update
                            .after(attach_resort_scenes)
                            .after(update_zone_lighting),
                        reflections::update
                            .after(stream_terrain_chunks)
                            .after(update_zone_lighting),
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

// Use the real mesh layouts and materials. Bevy skips hidden entities, so
// submit these samples behind the menu camera while the poster is up.
fn loading_sample() -> impl Bundle {
    (
        UntilReady,
        NoFrustumCulling,
        NotShadowCaster,
        Transform::from_xyz(0.0, 0.0, 100.0),
    )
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
