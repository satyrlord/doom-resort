mod audio;
mod bystanders;
mod config;
mod destructibles;
mod input;
mod lighting;
mod particles;
mod preview;
mod snowball;
mod state;
mod terrain;
#[cfg(test)]
mod tests;
mod ui;
mod world_gen;

use bevy::asset::io::file::FileAssetReader;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::path::PathBuf;

use audio::foley::SfxKind;
use audio::{AudioEngine, GameAudioPlugin, export_audio_preview};
use bystanders::{handle_bystander_reactions, update_bystanders_and_collisions};
use destructibles::{
    DebrisChunk, WorldEntity, resolve_destructible_collisions, setup_debris_pool,
    spawn_debris_bursts, update_debris_and_remnants, update_gondolas,
};
use input::{PlayerInput, RumbleEvent, dispatch_rumble, read_player_input};
use lighting::{setup_lighting_and_camera, update_zone_lighting};
use particles::{
    Particle, SlamRing, setup_particles, spawn_slam_waves, spawn_snow_bursts, update_particles,
};
use preview::{PreviewCapture, RequiredAssets, run_preview_capture};
use snowball::{
    CameraRig, Snowball, TrophySlot, attach_trophies, clear_stuck_trophies, setup_snowball,
    step_snowball_physics, update_camera_rig,
};
use state::{
    AppState, BystanderReactionEvent, DebrisBurstEvent, DestructionPopupEvent, FinishRunEvent,
    GameMode, GameSession, GroundSlamWaveEvent, HIGHSCORE_PATH, HighScoreEntry, HighScoreStore,
    RunStats, ScreenShakeEvent, SnowBurstEvent, StartRunEvent, TierUpEvent, TrophyAttachEvent,
};
use terrain::{
    MountainTerrain, TerrainVisuals, reset_terrain_chunks, setup_terrain_visuals,
    stream_terrain_chunks, update_trench_ribbon,
};
use ui::hud::{FloatingPopup, spawn_hud_ui, spawn_popups, tick_popups, update_hud};
use ui::menu::{
    handle_menu_input, handle_pause_and_music_hotkeys, refresh_highscores_list, spawn_menu_ui,
    update_menu_visibility,
};
use ui::report::{populate_report_on_enter, spawn_report_ui, update_report_ui};
use world_gen::{WorldDirector, clear_world_entities, load_resort_assets, stream_world_segments};

#[derive(SystemParam)]
struct RunWorld<'w, 's> {
    commands: Commands<'w, 's>,
    terrain: ResMut<'w, MountainTerrain>,
    visuals: ResMut<'w, TerrainVisuals>,
    meshes: ResMut<'w, Assets<Mesh>>,
    director: ResMut<'w, WorldDirector>,
    rig: ResMut<'w, CameraRig>,
    ball: Query<'w, 's, (&'static mut Snowball, &'static mut Transform)>,
    entities: Query<'w, 's, Entity, With<WorldEntity>>,
    trophies: Query<'w, 's, (&'static mut TrophySlot, &'static mut Visibility)>,
}

fn reset_world_on_start_or_menu(
    mut world: RunWorld,
    mut events: EventReader<StartRunEvent>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut session: ResMut<GameSession>,
    mut stats: ResMut<RunStats>,
) {
    if let Some(ev) = events.read().last() {
        session.mode = ev.mode;
        session.run_seed = rand::random();
        next_state.set(AppState::Playing);
    } else if state.is_changed() && *state.get() == AppState::Menu {
        session.run_seed = GameSession::default().run_seed;
    } else {
        return;
    }

    let seed = session.run_seed;
    session.lap = 1;
    session.finale_timer = 0.0;
    session.ski_school_hits = 0;
    session.ski_school_awarded = false;
    session.last_tier = 1;
    session.status_toast = None;

    stats.reset();
    clear_world_entities(&mut world.commands, &world.entities);
    clear_stuck_trophies(world.trophies);
    reset_terrain_chunks(&mut world.commands, &mut world.visuals, &mut world.meshes);

    *world.terrain = MountainTerrain::new(seed);
    *world.director = WorldDirector {
        next_d: 36.0,
        seg_count: 0,
        palace_spawned_lap: 0,
        rng: rand::SeedableRng::seed_from_u64(seed as u64),
    };

    if let Ok((mut ball, mut transform)) = world.ball.get_single_mut() {
        let sx = world.terrain.center_x(0.0);
        let sy = world.terrain.height_at(sx, 0.0);
        ball.reset(sx, sy);
        *transform = Transform::from_translation(ball.pos()).with_scale(Vec3::splat(ball.radius));
    }
    *world.rig = CameraRig::default();
}

type RunEffect = Or<(With<SlamRing>, With<FloatingPopup>)>;

/// Remove short-lived effects so that they do not leak into the menu or next run.
fn clear_run_effects(
    mut commands: Commands,
    mut events: EventReader<StartRunEvent>,
    state: Res<State<AppState>>,
    short_lived: Query<Entity, RunEffect>,
    mut particles: Query<(&mut Particle, &mut Visibility), Without<DebrisChunk>>,
    mut debris: Query<(&mut DebrisChunk, &mut Visibility)>,
) {
    let returning_to_menu = state.is_changed() && *state.get() == AppState::Menu;
    if events.read().last().is_none() && !returning_to_menu {
        return;
    }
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

fn handle_finish_run(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut session: ResMut<GameSession>,
    stats: Res<RunStats>,
    mut events: EventReader<FinishRunEvent>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let requested = events.read().last().is_some();
    let finished = match state.get() {
        // Resolve a palace hit after Update, even if Pause was pressed on the same frame.
        AppState::Playing if session.finale_timer > 0.0 => {
            next_state.set(AppState::FinaleClimax);
            return;
        }
        AppState::Playing => {
            session.mode == GameMode::ResortTour && stats.distance_m >= config::TOUR_DISTANCE
        }
        AppState::FinaleClimax => {
            session.finale_timer -= time.delta_secs();
            session.finale_timer <= 0.0
        }
        AppState::Paused => requested,
        _ => false,
    };
    if finished {
        next_state.set(AppState::Report);
    }
}

fn record_score(
    session: Res<GameSession>,
    stats: Res<RunStats>,
    mut store: ResMut<HighScoreStore>,
) {
    store.record(HighScoreEntry {
        mode: session.mode,
        score: stats.score,
        total_lei: stats.total_lei,
        bystanders: stats.bystanders_tumbled,
        max_combo: stats.max_combo,
        elapsed_secs: stats.elapsed_secs.round() as u32,
    });
}

fn save_score(mut store: ResMut<HighScoreStore>, audio: Res<AudioEngine>) {
    if let Err(error) = store.save_to_path(HIGHSCORE_PATH) {
        eprintln!("Cannot save scores to {HIGHSCORE_PATH}. {error}");
    }
    audio.play_sfx(SfxKind::ReceiptPrint);
}

fn game_assets() -> AssetPlugin {
    let mut plugin = AssetPlugin::default();
    // Keep explicit Bevy roots and assets packaged next to the executable.
    if std::env::var_os("BEVY_ASSET_ROOT").is_none()
        && !FileAssetReader::get_base_path()
            .join("assets/models")
            .is_dir()
        && let Ok(assets) = std::fs::canonicalize("assets")
    {
        plugin.file_path = assets.to_string_lossy().into_owned();
    }
    plugin
}

/// Read the path after `flag`. A missing path must not start a normal game.
fn path_after<'a>(args: &'a [String], flag: &str) -> Result<Option<&'a str>, String> {
    let Some(idx) = args.iter().position(|arg| arg == flag) else {
        return Ok(None);
    };
    match args.get(idx + 1) {
        Some(path) if !path.starts_with("--") => Ok(Some(path)),
        _ => Err(format!("Specify an output path after {flag}.")),
    }
}

/// Register everything except the window, audio device, saved scores, and app state.
///
/// Updates run in producer-to-consumer order. Pause can then never land between
/// an impact and its score, popup, or effect.
fn add_gameplay(app: &mut App) {
    app.init_resource::<RequiredAssets>()
        .insert_resource(RunStats::default())
        .insert_resource(MountainTerrain::new(1984))
        .insert_resource(PlayerInput::default())
        .add_event::<RumbleEvent>()
        .add_event::<DestructionPopupEvent>()
        .add_event::<TierUpEvent>()
        .add_event::<BystanderReactionEvent>()
        .add_event::<DebrisBurstEvent>()
        .add_event::<ScreenShakeEvent>()
        .add_event::<GroundSlamWaveEvent>()
        .add_event::<SnowBurstEvent>()
        .add_event::<TrophyAttachEvent>()
        .add_event::<StartRunEvent>()
        .add_event::<FinishRunEvent>()
        .add_systems(
            Startup,
            (
                setup_lighting_and_camera,
                setup_terrain_visuals,
                setup_snowball,
                setup_particles,
                setup_debris_pool,
                load_resort_assets,
                spawn_menu_ui,
                spawn_hud_ui,
                spawn_report_ui,
            ),
        )
        .add_systems(PostUpdate, handle_finish_run)
        .add_systems(
            Update,
            (
                (
                    read_player_input,
                    dispatch_rumble,
                    reset_world_on_start_or_menu,
                    clear_run_effects,
                    step_snowball_physics,
                    update_camera_rig,
                    stream_terrain_chunks,
                    update_trench_ribbon,
                    update_zone_lighting,
                    stream_world_segments,
                )
                    .chain(),
                (
                    update_gondolas,
                    resolve_destructible_collisions,
                    update_bystanders_and_collisions,
                    handle_bystander_reactions,
                    spawn_debris_bursts,
                    update_debris_and_remnants,
                    spawn_snow_bursts,
                    spawn_slam_waves,
                    update_particles,
                    attach_trophies,
                )
                    .chain(),
                (
                    refresh_highscores_list,
                    handle_menu_input,
                    handle_pause_and_music_hotkeys,
                    update_report_ui,
                    update_menu_visibility,
                    tick_popups,
                    spawn_popups,
                    update_hud,
                )
                    .chain(),
            )
                .chain(),
        );
}

fn main() -> AppExit {
    let args: Vec<String> = std::env::args().collect();

    let paths = path_after(&args, "--export-audio-preview")
        .and_then(|wav| Ok((wav, path_after(&args, "--capture-preview")?)));
    let (audio_path, preview_dir) = match paths {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("{error}");
            return AppExit::error();
        }
    };

    // Offline WAV audio preview export for direct listening verification.
    if let Some(out_path) = audio_path {
        if let Err(err) = export_audio_preview(out_path) {
            eprintln!("Failed to export audio preview: {err}");
            return AppExit::error();
        }
        println!("Exported finale music and effects preview to {out_path}");
        return AppExit::Success;
    }
    let preview_capture = match preview_dir.map(PathBuf::from) {
        Some(dir) => match PreviewCapture::create(dir) {
            Ok(cap) => Some(cap),
            Err(err) => {
                eprintln!("Cannot prepare preview directory: {err}");
                return AppExit::error();
            }
        },
        None => None,
    };
    let silent =
        cfg!(test) || preview_capture.is_some() || args.iter().any(|arg| arg == "--silent");

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(game_assets())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Doom Resort: Piscu Rosu '84".into(),
                    resolution: (1280.0_f32, 720.0_f32).into(),
                    ..default()
                }),
                ..default()
            })
            .build()
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .add_plugins(GameAudioPlugin { silent })
    .init_state::<AppState>()
    .insert_resource(GameSession {
        music_enabled: !silent,
        sound_enabled: !silent,
        ..default()
    })
    .insert_resource(HighScoreStore::load_from_path(HIGHSCORE_PATH))
    .add_systems(
        OnEnter(AppState::Report),
        (record_score, save_score, populate_report_on_enter).chain(),
    );
    add_gameplay(&mut app);

    if let Some(capture) = preview_capture {
        app.insert_resource(capture).add_systems(
            Update,
            run_preview_capture.before(reset_world_on_start_or_menu),
        );
    }

    app.run()
}
