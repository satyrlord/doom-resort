//! CLI screenshot verification mode (`--capture-preview <dir>`).
//! Waits until key textures & GLB models finish loading, then captures 5 live 3D frames:
//!   1. `01_menu_vista.png`
//!   2. `02_zone1_piste.png`
//!   3. `03_zone2_cabanas_dacias.png`
//!   4. `04_zone3_hotels_dusk.png`
//!   5. `05_zone4_palace_finale.png`

use bevy::app::AppExit;
use bevy::asset::{LoadState, UntypedAssetId, UntypedAssetLoadFailedEvent};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::PathBuf;

use crate::config::{base_crush_tier, PALACE_DISTANCE};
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

#[allow(clippy::too_many_arguments)]
pub fn run_preview_capture(
    mut commands: Commands,
    time: Res<Time<Real>>,
    asset_server: Res<AssetServer>,
    required: Res<RequiredAssets>,
    mut failures: EventReader<UntypedAssetLoadFailedEvent>,
    mut cap: ResMut<PreviewCapture>,
    mut session: ResMut<GameSession>,
    mut visuals: ResMut<TerrainVisuals>,
    popups_q: Query<Entity, With<FloatingPopup>>,
    mut start_w: EventWriter<StartRunEvent>,
    mut ball_q: Query<&mut Snowball>,
    mut rig: ResMut<CameraRig>,
    terrain: Res<MountainTerrain>,
    mut exit_w: EventWriter<AppExit>,
) {
    if let Some(err) = cap.save_error.take() {
        error!("{err}");
        exit_w.send(AppExit::error());
        return;
    }
    if let Some(failure) = failures.read().next() {
        error!("Cannot load {}. {}", failure.path, failure.error);
        exit_w.send(AppExit::error());
        return;
    }
    cap.waited_secs += time.delta_secs();
    cap.frames_in_stage += 1;

    let mut stage_ball = |d: f32, radius: f32| {
        if let Ok(mut b) = ball_q.get_single_mut() {
            b.d = d;
            b.radius = radius;
            b.x = terrain.center_x(d);
            b.y = terrain.height_at(b.x, d) + radius;
            rig.initialized = false;
        }
        session.last_tier = base_crush_tier(radius);
        visuals.trench_rows.clear();
        visuals.last_trench_d = -999.0;
        for popup in &popups_q {
            commands.entity(popup).despawn_recursive();
        }
    };

    match cap.stage {
        0 => {
            match required.ready(&asset_server, cap.waited_secs) {
                Err(message) => {
                    error!("{message}");
                    exit_w.send(AppExit::error());
                    return;
                }
                Ok(false) => return,
                Ok(true) => {}
            }
            if cap.waited_secs < 2.5 || cap.frames_in_stage < 25 {
                return;
            }
            if !cap.stage0_saved {
                spawn_capture(&mut commands, cap.dir.join("01_menu_vista.png"));
                cap.stage0_saved = true;
                cap.frames_in_stage = 25;
            } else if cap.frames_in_stage >= 32 {
                start_w.send(StartRunEvent {
                    mode: GameMode::ResortTour,
                });
                cap.stage = 1;
                cap.frames_in_stage = 0;
            }
        }
        1 => {
            if cap.frames_in_stage == 1 {
                stage_ball(12.0, crate::config::START_RADIUS);
            }
            if cap.frames_in_stage == 35 {
                spawn_capture(&mut commands, cap.dir.join("02_zone1_piste.png"));
            } else if cap.frames_in_stage >= 42 {
                cap.stage = 2;
                cap.frames_in_stage = 0;
            }
        }
        2 => {
            if cap.frames_in_stage == 1 {
                stage_ball(1520.0, 2.2);
            }
            if cap.frames_in_stage == 42 {
                spawn_capture(&mut commands, cap.dir.join("03_zone2_cabanas_dacias.png"));
            } else if cap.frames_in_stage >= 48 {
                cap.stage = 3;
                cap.frames_in_stage = 0;
            }
        }
        3 => {
            if cap.frames_in_stage == 1 {
                stage_ball(2920.0, 3.8);
            }
            if cap.frames_in_stage == 42 {
                spawn_capture(&mut commands, cap.dir.join("04_zone3_hotels_dusk.png"));
            } else if cap.frames_in_stage >= 48 {
                cap.stage = 4;
                cap.frames_in_stage = 0;
            }
        }
        4 => {
            if cap.frames_in_stage == 1 {
                stage_ball(PALACE_DISTANCE - 95.0, 5.2);
            }
            if cap.frames_in_stage == 46 {
                spawn_capture(&mut commands, cap.dir.join("05_zone4_palace_finale.png"));
            } else if cap.frames_in_stage >= 54 {
                cap.stage = 5;
                cap.frames_in_stage = 0;
            }
        }
        _ => {
            if cap.saved_shots >= 5 {
                exit_w.send(AppExit::Success);
            } else if cap.frames_in_stage > 180 {
                error!(
                    "Preview screenshot save timed out ({}/5 saved).",
                    cap.saved_shots
                );
                exit_w.send(AppExit::error());
            }
        }
    }
}
