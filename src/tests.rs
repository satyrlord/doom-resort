mod common;
mod controls;
mod files;
mod options;
mod presentation;
mod runs;

use super::*;
use bevy::state::app::StatesPlugin;
pub(crate) use common::with_test_dir;
use common::*;
use std::time::Duration;

use doom_resort::scores::HighScoreStore;
use doom_resort::{
    bystanders, config,
    destructibles::{self, WorldEntity},
    snowball::Snowball,
    state::{self, *},
    world_gen::WorldDirector,
};
use input::{MenuInput, dispatch_rumble, read_player_input};
use particles::{Particle, SlamRing};
use ui::popups::FloatingPopup;
use view::{camera::CameraRig, debris::DebrisChunk, snowball::TrophySlot, terrain::TerrainVisuals};

fn state_app(state: AppState) -> App {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(20));
    app.add_plugins(StatesPlugin)
        .insert_state(state)
        .insert_resource(time);
    app
}

/// The complete game schedule without a window, GPU, audio device, or score file.
fn headless_menu(fps: f64) -> App {
    desktop_fixture(fps, false)
}

fn desktop_fixture(fps: f64, software: bool) -> App {
    use bevy::input::gamepad::GamepadRumbleRequest;
    use bevy::time::TimeUpdateStrategy;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, game_assets()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_asset::<Shader>()
        .init_asset::<Scene>()
        .init_resource::<ClearColor>()
        .init_resource::<AmbientLight>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_event::<GamepadRumbleRequest>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / fps,
        )))
        .add_plugins((
            SimulationPlugin { seed: Some(1984) },
            GameAudioPlugin { silent: true },
            ScorePlugin { path: None },
            ControlsPlugin,
            display::DisplayPlugin::default(),
            ResortViewPlugin,
            InterfacePlugin,
        ));
    if software {
        let device = display::AdapterChoice::Software;
        let profiles = display::VideoProfiles {
            adapter: device,
            ..default()
        };
        app.insert_resource(display::SoftwareRenderer)
            .insert_resource(profiles)
            .insert_resource(display::VideoSettings::software())
            .insert_resource(display::Adapters {
                startup: device,
                software: true,
                ..default()
            });
        app.world_mut()
            .spawn((display::game_window(&profiles), bevy::window::PrimaryWindow));
    }
    app.update();
    assert_eq!(state(&app), AppState::Menu);
    app
}

fn headless_game(mode: GameMode, fps: f64) -> App {
    let mut app = headless_menu(fps);
    app.world_mut().send_event(RunCommand::Start(mode));
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    app
}

/// Press a key for exactly one frame.
fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(key);
}
