//! Capture the menu and one live frame in each zone after the required assets load.

use bevy::app::AppExit;
use bevy::asset::{LoadState, UntypedAssetLoadFailedEvent, UntypedHandle};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::PathBuf;

use crate::ui::popups::FloatingPopup;
use crate::view::camera::CameraRig;
use crate::view::terrain::TerrainVisuals;
use doom_resort::config::base_crush_tier;
use doom_resort::snowball::Snowball;
use doom_resort::state::{AppState, GameMode, GameSession, RunCommand};
use doom_resort::terrain::MountainTerrain;

#[derive(Resource, Default)]
pub struct RequiredAssets(Vec<UntypedHandle>);

impl RequiredAssets {
    pub fn track<A: Asset>(&mut self, handle: &Handle<A>) {
        // A software preview still validates the packaged graphics card meshes.
        self.0.push(handle.clone().untyped());
    }

    fn ready(&self, server: &AssetServer, elapsed: f32) -> Result<bool, String> {
        let mut pending = None;
        for handle in &self.0 {
            let id = handle.id();
            if let LoadState::Failed(err) = server.load_state(id) {
                return Err(format!("Cannot load preview asset. {err}"));
            }
            if !server.is_loaded_with_dependencies(id) {
                pending = Some(id);
            }
        }
        if let Some(id) = pending {
            if elapsed >= 8.0 {
                return Err(format!(
                    "Preview asset load timed out. {:?}",
                    server.get_path(id)
                ));
            }
            return Ok(false);
        }
        Ok(true)
    }
}

#[derive(Resource)]
pub struct PreviewCapture {
    pub dir: PathBuf,
    pub stage: u32,
    pub frames_in_stage: u32,
    pub waited_secs: f32,
    pub stage0_saved: bool,
    pub saved_shots: u32,
    pub save_error: Option<String>,
}

#[cfg(test)]
#[test]
fn pending_assets_fail_at_the_preview_deadline() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    let server = app.world().resource::<AssetServer>();
    let mut required = RequiredAssets::default();
    required.track(&Handle::<Scene>::default());
    assert_eq!(required.ready(server, 7.9), Ok(false));
    assert!(required.ready(server, 8.0).is_err());
}

impl PreviewCapture {
    pub fn create(dir: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            stage: 0,
            frames_in_stage: 0,
            waited_secs: 0.0,
            stage0_saved: false,
            saved_shots: 0,
            save_error: None,
        })
    }
}

fn spawn_capture(commands: &mut Commands, path: PathBuf) {
    commands.spawn(Screenshot::primary_window()).observe(
        move |trigger: Trigger<ScreenshotCaptured>, mut cap: ResMut<PreviewCapture>| {
            let result = trigger
                .event()
                .0
                .clone()
                .try_into_dynamic()
                .map_err(|err| format!("Cannot convert {}: {err}", path.display()))
                .and_then(|img| {
                    img.to_rgb8()
                        .save(&path)
                        .map_err(|err| format!("Cannot save {}: {err}", path.display()))
                });
            match result {
                Ok(()) => {
                    info!("Screenshot saved to {}", path.display());
                    cap.saved_shots += 1;
                }
                Err(err) => cap.save_error = Some(err),
            }
        },
    );
}

#[derive(SystemParam)]
pub struct PreviewScene<'w, 's> {
    state: Res<'w, State<AppState>>,
    session: ResMut<'w, GameSession>,
    visuals: ResMut<'w, TerrainVisuals>,
    popups: Query<'w, 's, Entity, With<FloatingPopup>>,
    ball: Query<'w, 's, &'static mut Snowball>,
    rig: ResMut<'w, CameraRig>,
    terrain: Res<'w, MountainTerrain>,
}

struct ZoneShot {
    map: GameMode,
    distance: f32,
    radius: f32,
    filename: &'static str,
}

const fn shot(map: GameMode, distance: f32, radius: f32, filename: &'static str) -> ZoneShot {
    ZoneShot {
        map,
        distance,
        radius,
        filename,
    }
}

use GameMode::*;

const ZONES: &[ZoneShot] = &[
    shot(Direct, 8.0, 0.98, "02_direct_summit.png"),
    shot(Direct, 301.0, 1.5, "03_direct_cliffs.png"),
    shot(Direct, 1559.0, 4.1, "04_direct_town.png"),
    shot(Standard, 172.0, 1.35, "05_standard_lift.png"),
    shot(Standard, 1600.0, 2.8, "06_standard_village.png"),
    shot(Standard, 2870.0, 4.6, "07_standard_town.png"),
    shot(Scenic, 375.0, 1.6, "08_scenic_ridge.png"),
    shot(Scenic, 1810.0, 2.8, "09_scenic_chalet.png"),
    shot(Scenic, 3380.0, 3.9, "10_scenic_boulevard.png"),
    shot(Scenic, 4782.0, 5.2, "11_scenic_town.png"),
    shot(Extended, 211.0, 1.3, "12_extended_summit.png"),
    shot(Extended, 2050.0, 2.4, "13_extended_village.png"),
    shot(Extended, 3510.0, 3.6, "14_extended_boulevard.png"),
    shot(Extended, 6180.0, 5.3, "15_extended_congress.png"),
    shot(Extended, 6950.0, 5.6, "16_extended_town.png"),
    shot(Extended, 7878.0, 6.1, "17_extended_hall.png"),
];

const TOTAL: u32 = ZONES.len() as u32 + 1;

impl PreviewScene<'_, '_> {
    fn stage_ball(&mut self, commands: &mut Commands, zone: &ZoneShot) {
        if let Ok(mut ball) = self.ball.get_single_mut() {
            let x = self.terrain.center_x(zone.distance);
            let ground_y = self.terrain.height_at(x, zone.distance);
            ball.stage(zone.map, x, ground_y, zone.distance, zone.radius);
            self.rig.initialized = false;
            self.rig.overlook = 0.0;
        }
        self.session.last_tier = base_crush_tier(zone.radius);
        self.visuals.last_track_d = None;
        for popup in &self.popups {
            commands.entity(popup).despawn_recursive();
        }
    }
}

#[derive(SystemParam)]
pub struct PreviewAssets<'w, 's> {
    server: Res<'w, AssetServer>,
    required: Res<'w, RequiredAssets>,
    failures: EventReader<'w, 's, UntypedAssetLoadFailedEvent>,
}

impl PreviewCapture {
    fn next_stage(&mut self) {
        self.stage += 1;
        self.frames_in_stage = 0;
    }

    fn menu(
        &mut self,
        commands: &mut Commands,
        assets: &PreviewAssets,
        start: &mut EventWriter<RunCommand>,
    ) -> Result<(), String> {
        if !assets.required.ready(&assets.server, self.waited_secs)?
            || self.waited_secs < 2.5
            || self.frames_in_stage < 25
        {
            return Ok(());
        }
        if !self.stage0_saved {
            spawn_capture(commands, self.dir.join("01_menu_vista.png"));
            self.stage0_saved = true;
            self.frames_in_stage = 25;
        } else if self.frames_in_stage >= 32 {
            start.send(RunCommand::Start(ZONES[0].map));
            self.next_stage();
        }
        Ok(())
    }

    fn zone(
        &mut self,
        commands: &mut Commands,
        scene: &mut PreviewScene,
        zone: &ZoneShot,
        start: &mut EventWriter<RunCommand>,
    ) {
        // Use the ordinary state transitions so each new map gets a clean world.
        if scene.session.mode != zone.map || *scene.state.get() != AppState::Playing {
            let command = match scene.state.get() {
                AppState::Playing => RunCommand::Pause,
                AppState::Menu => RunCommand::Start(zone.map),
                _ => RunCommand::MainMenu,
            };
            start.send(command);
            self.frames_in_stage = 0;
            return;
        }
        if self.frames_in_stage <= 2 {
            scene.stage_ball(commands, zone);
        }
        if self.frames_in_stage == 35 {
            spawn_capture(commands, self.dir.join(zone.filename));
        } else if self.frames_in_stage >= 42 {
            self.next_stage();
        }
    }
}

pub fn run_preview_capture(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut assets: PreviewAssets,
    mut cap: ResMut<PreviewCapture>,
    mut scene: PreviewScene,
    mut start: EventWriter<RunCommand>,
    mut exit: EventWriter<AppExit>,
) {
    if let Some(err) = cap.save_error.take() {
        error!("{err}");
        exit.send(AppExit::error());
        return;
    }
    if let Some(failure) = assets.failures.read().next() {
        error!("Cannot load {}. {}", failure.path, failure.error);
        exit.send(AppExit::error());
        return;
    }
    cap.waited_secs += time.delta_secs();
    cap.frames_in_stage += 1;
    if cap.stage == 0 {
        if let Err(message) = cap.menu(&mut commands, &assets, &mut start) {
            error!("{message}");
            exit.send(AppExit::error());
        }
    } else if let Some(zone) = ZONES.get(cap.stage as usize - 1) {
        cap.zone(&mut commands, &mut scene, zone, &mut start);
    } else if cap.saved_shots >= TOTAL {
        exit.send(AppExit::Success);
    } else if cap.frames_in_stage > 180 {
        error!(
            "Preview screenshot save timed out ({}/{TOTAL} saved).",
            cap.saved_shots
        );
        exit.send(AppExit::error());
    }
}

#[cfg(test)]
#[test]
fn staging_a_zone_clears_airborne_motion_and_seats_on_terraces() {
    let mut app = App::new();
    let mut terrain = MountainTerrain::default();
    let zone = &ZONES[3];
    let cx = terrain.center_x(zone.distance);
    let pad_y = terrain.add_terrace(cx, zone.distance - 10.0, 34.0, 28.0);

    let mut ball = Snowball::default();
    ball.grounded = false;
    ball.slamming = true;
    ball.airborne_time = 0.6;
    ball.vx = 9.5;
    ball.vy = 26.0;
    ball.bounce_cooldown = 0.4;
    let ball_ent = app.world_mut().spawn(ball).id();

    app.insert_resource(State::new(AppState::Playing))
        .insert_resource(GameSession::default())
        .insert_resource(terrain)
        .insert_resource(CameraRig {
            initialized: true,
            overlook: 0.75,
            ..default()
        })
        .insert_resource(TerrainVisuals {
            last_track_d: Some(10.0),
            ..default()
        })
        .add_systems(Update, |mut commands: Commands, mut scene: PreviewScene| {
            scene.stage_ball(&mut commands, &ZONES[3]);
        });
    app.update();

    let staged = app.world().get::<Snowball>(ball_ent).unwrap();
    assert!(staged.grounded && !staged.slamming);
    assert_eq!(
        (
            staged.vx,
            staged.vy,
            staged.airborne_time,
            staged.bounce_cooldown
        ),
        (0.0, 0.0, 0.0, 0.0)
    );
    assert!((staged.y - (pad_y + zone.radius * 0.94)).abs() < 1e-3);
    assert!(!app.world().resource::<CameraRig>().initialized);
    assert_eq!(app.world().resource::<CameraRig>().overlook, 0.0);
    assert!(
        app.world()
            .resource::<TerrainVisuals>()
            .last_track_d
            .is_none()
    );
}
