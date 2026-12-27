//! CLI screenshot verification mode (`--capture-preview <dir>`).
//! Waits until key textures & GLB models finish loading, then captures 5 live 3D frames:
//!   1. `01_menu_vista.png`
//!   2. `02_zone1_piste.png`
//!   3. `03_zone2_cabanas_dacias.png`
//!   4. `04_zone3_hotels_dusk.png`
//!   5. `05_zone4_palace_finale.png`

use bevy::app::AppExit;
use bevy::asset::{LoadState, UntypedAssetId, UntypedAssetLoadFailedEvent};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::PathBuf;

use crate::config::{PALACE_DISTANCE, base_crush_tier};
use crate::snowball::{CameraRig, Snowball};
use crate::state::{GameMode, GameSession, StartRunEvent};
use crate::terrain::{MountainTerrain, TerrainVisuals};
use crate::ui::hud::FloatingPopup;

#[derive(Resource, Default)]
pub struct RequiredAssets(Vec<UntypedAssetId>);

impl RequiredAssets {
    pub fn track<A: Asset>(&mut self, handle: &Handle<A>) {
        self.0.push(handle.id().untyped());
    }

    fn ready(&self, server: &AssetServer, elapsed: f32) -> Result<bool, String> {
        let mut pending = None;
        for &id in &self.0 {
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
    session: ResMut<'w, GameSession>,
    visuals: ResMut<'w, TerrainVisuals>,
    popups: Query<'w, 's, Entity, With<FloatingPopup>>,
    ball: Query<'w, 's, &'static mut Snowball>,
    rig: ResMut<'w, CameraRig>,
    terrain: Res<'w, MountainTerrain>,
}

struct ZoneShot {
    distance: f32,
    radius: f32,
    capture_frame: u32,
    last_frame: u32,
    filename: &'static str,
}

const ZONES: [ZoneShot; 4] = [
    ZoneShot {
        distance: 12.0,
        radius: crate::config::START_RADIUS,
        capture_frame: 35,
        last_frame: 42,
        filename: "02_zone1_piste.png",
    },
    ZoneShot {
        distance: 1520.0,
        radius: 2.2,
        capture_frame: 42,
        last_frame: 48,
        filename: "03_zone2_cabanas_dacias.png",
    },
    ZoneShot {
        distance: 2920.0,
        radius: 3.8,
        capture_frame: 42,
        last_frame: 48,
        filename: "04_zone3_hotels_dusk.png",
    },
    ZoneShot {
        distance: PALACE_DISTANCE - 95.0,
        radius: 5.2,
        capture_frame: 46,
        last_frame: 54,
        filename: "05_zone4_palace_finale.png",
    },
];

impl PreviewScene<'_, '_> {
    fn stage_ball(&mut self, commands: &mut Commands, zone: &ZoneShot) {
        if let Ok(mut ball) = self.ball.get_single_mut() {
            let x = self.terrain.center_x(zone.distance);
            let ground_y = self.terrain.height_at(x, zone.distance);
            ball.stage(x, ground_y, zone.distance, zone.radius);
            self.rig.initialized = false;
        }
        self.session.last_tier = base_crush_tier(zone.radius);
        self.visuals.trench_rows.clear();
        self.visuals.last_trench_d = -999.0;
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
        start: &mut EventWriter<StartRunEvent>,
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
            start.send(StartRunEvent {
                mode: GameMode::ResortTour,
            });
            self.next_stage();
        }
        Ok(())
    }

    fn zone(&mut self, commands: &mut Commands, scene: &mut PreviewScene, zone: &ZoneShot) {
        // Frame 1 streams the target zone's segments; frame 2 seats the ball on its terraces.
        if self.frames_in_stage <= 2 {
            scene.stage_ball(commands, zone);
        }
        if self.frames_in_stage == zone.capture_frame {
            spawn_capture(commands, self.dir.join(zone.filename));
        } else if self.frames_in_stage >= zone.last_frame {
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
    mut start: EventWriter<StartRunEvent>,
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
        cap.zone(&mut commands, &mut scene, zone);
    } else if cap.saved_shots >= 5 {
        exit.send(AppExit::Success);
    } else if cap.frames_in_stage > 180 {
        error!(
            "Preview screenshot save timed out ({}/5 saved).",
            cap.saved_shots
        );
        exit.send(AppExit::error());
    }
}

#[cfg(test)]
#[test]
fn staging_a_zone_clears_airborne_motion_and_seats_on_terraces() {
    let mut app = App::new();
    let mut terrain = MountainTerrain::new(1984);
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

    app.insert_resource(GameSession::default())
        .insert_resource(terrain)
        .insert_resource(CameraRig {
            initialized: true,
            ..default()
        })
        .insert_resource(TerrainVisuals {
            snow_material: default(),
            chunks: default(),
            trench_entity: None,
            trench_rows: vec![(0.0, 10.0, 1.0, true)],
            last_trench_d: 10.0,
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
}
