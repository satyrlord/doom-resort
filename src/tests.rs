use super::*;
use bevy::state::app::StatesPlugin;
use std::time::Duration;

fn run_app(state: AppState, mode: GameMode) -> App {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(20));
    app.add_plugins(StatesPlugin)
        .insert_state(state)
        .insert_resource(time)
        .insert_resource(GameSession { mode, ..default() })
        .init_resource::<RunStats>()
        .init_resource::<HighScoreStore>()
        .add_event::<FinishRunEvent>()
        .add_systems(PostUpdate, handle_finish_run)
        .add_systems(OnEnter(AppState::Report), record_score);
    app
}

#[test]
fn pause_toggles_preserve_levels_and_source_across_resume() {
    use ui::menu::{MenuNav, PauseAction};

    let mut app = run_app(AppState::Paused, GameMode::ResortTour);
    app.add_plugins(GameAudioPlugin { silent: true })
        .init_resource::<PlayerInput>()
        .add_event::<StartRunEvent>()
        .add_systems(Startup, spawn_menu_ui)
        .add_systems(Update, handle_pause_and_music_hotkeys);
    app.world_mut()
        .resource_mut::<AudioEngine>()
        .custom_tracks
        .push("test-track.wav".into());
    app.world_mut().resource_mut::<GameSession>().music_mode = state::MusicMode::CustomPlaylist;
    app.update();

    let confirm = |app: &mut App, action: PauseAction| {
        app.world_mut().resource_mut::<MenuNav>().pause_index = action as usize;
        app.world_mut().resource_mut::<PlayerInput>().menu_confirm = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().menu_confirm = false;
    };
    confirm(&mut app, PauseAction::ToggleMusic);
    let session = app.world().resource::<GameSession>();
    assert!(!session.music_enabled && session.sound_enabled);

    let world = app.world_mut();
    let sound = world
        .query::<(Entity, &PauseAction)>()
        .iter(world)
        .find(|(_, action)| **action == PauseAction::ToggleSound)
        .unwrap()
        .0;
    *world.get_mut::<Interaction>(sound).unwrap() = Interaction::Pressed;
    app.update();
    let session = app.world().resource::<GameSession>();
    assert!(!session.music_enabled && !session.sound_enabled);
    assert_eq!(session.music_volume, 0.65);
    assert_eq!(session.sfx_volume, 0.85);

    confirm(&mut app, PauseAction::ToggleMusic);
    confirm(&mut app, PauseAction::Resume);
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );
    let session = app.world().resource::<GameSession>();
    assert!(session.music_enabled && !session.sound_enabled);
    assert_eq!(session.music_mode, state::MusicMode::CustomPlaylist);
    assert_eq!(session.music_volume, 0.65);
}

#[test]
fn crossing_finish_without_a_palace_only_ends_the_tour() {
    for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
        let mut app = run_app(AppState::Playing, mode);
        app.world_mut().resource_mut::<RunStats>().distance_m = config::TOUR_DISTANCE - 0.1;
        app.update();
        app.world_mut().resource_mut::<RunStats>().distance_m = config::TOUR_DISTANCE + 0.1;
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Playing
        );
        app.update();
        let state = app.world().resource::<State<AppState>>().get();
        let scores = &app.world().resource::<HighScoreStore>().entries;
        if mode == GameMode::ResortTour {
            assert_eq!(*state, AppState::Report);
            assert_eq!(scores.len(), 1);
        } else {
            assert_eq!(*state, AppState::Playing);
            assert!(scores.is_empty());
        }
    }
}

#[test]
fn finale_records_exactly_once_after_the_countdown() {
    let mut app = run_app(AppState::Playing, GameMode::ResortTour);
    app.add_systems(
        Update,
        |mut session: ResMut<GameSession>,
         mut next: ResMut<NextState<AppState>>,
         mut hit: Local<bool>| {
            if !*hit {
                session.finale_timer = 0.03;
                next.set(AppState::Paused);
                *hit = true;
            }
        },
    );
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::FinaleClimax
    );
    app.update();
    assert!(app.world().resource::<HighScoreStore>().entries.is_empty());
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(app.world().resource::<HighScoreStore>().entries.len(), 1);
}

#[test]
fn trench_bounds_follow_new_rows_downhill() {
    use bevy::render::{primitives::Aabb, view::visibility::calculate_bounds};

    let mut app = run_app(AppState::Playing, GameMode::ResortTour);
    let trench = app.world_mut().spawn(Aabb::default()).id();
    let mut ball = Snowball::default();
    ball.d = 3002.0;
    app.world_mut().spawn(ball);
    app.init_resource::<MountainTerrain>()
        .init_resource::<Assets<Mesh>>()
        .insert_resource(TerrainVisuals {
            snow_material: default(),
            chunks: default(),
            trench_entity: Some(trench),
            trench_rows: vec![(0.0, 3000.0, 1.0, true)],
            last_trench_d: 3000.0,
        })
        .add_systems(Update, (update_trench_ribbon, calculate_bounds).chain());
    app.update();
    let bounds = app.world().get::<Aabb>(trench).unwrap();
    assert_eq!(bounds.center.z, -3001.0);
    assert_eq!(bounds.half_extents.z, 1.0);
}

#[test]
fn repeated_pause_finish_requests_record_one_score() {
    let mut app = run_app(AppState::Paused, GameMode::EndlessCarnival);
    for _ in 0..3 {
        app.world_mut().send_event(FinishRunEvent);
        app.update();
    }
    let scores = &app.world().resource::<HighScoreStore>().entries;
    assert_eq!(scores.len(), 1);
    assert_eq!(scores[0].mode, GameMode::EndlessCarnival);
}

#[test]
fn returning_to_menu_restores_opening_chunks_and_resets_the_director() {
    let mut app = run_app(AppState::Paused, GameMode::EndlessCarnival);
    app.add_event::<StartRunEvent>()
        .init_resource::<MountainTerrain>()
        .init_resource::<CameraRig>()
        .init_resource::<Assets<Mesh>>()
        .insert_resource(TerrainVisuals {
            snow_material: default(),
            chunks: default(),
            trench_entity: None,
            trench_rows: vec![],
            last_trench_d: 3000.0,
        })
        .insert_resource(WorldDirector {
            next_d: 3400.0,
            seg_count: 35,
            ..default()
        })
        .add_systems(
            Update,
            (reset_world_on_start_or_menu, stream_terrain_chunks).chain(),
        );
    let mut ball = Snowball::default();
    ball.d = 3000.0;
    let player = app.world_mut().spawn((ball, Transform::default())).id();
    let old = app.world_mut().spawn(WorldEntity { spawn_d: 3000.0 }).id();
    app.update();
    assert!(
        !app.world()
            .resource::<TerrainVisuals>()
            .chunks
            .contains_key(&1)
    );
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Menu);
    app.update();
    assert!(app.world().get_entity(old).is_err());
    assert_eq!(app.world().get::<Snowball>(player).unwrap().d, 0.0);
    assert_eq!(app.world().resource::<WorldDirector>().seg_count, 0);
    assert!(
        app.world()
            .resource::<TerrainVisuals>()
            .chunks
            .contains_key(&1)
    );
}

/// The complete game schedule without a window, GPU, audio device, or score file.
fn headless_game(mode: GameMode, fps: f64) -> App {
    use bevy::input::gamepad::GamepadRumbleRequest;
    use bevy::time::TimeUpdateStrategy;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, game_assets()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_asset::<Scene>()
        .init_resource::<ClearColor>()
        .init_resource::<AmbientLight>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<HighScoreStore>()
        .add_event::<GamepadRumbleRequest>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / fps,
        )))
        .insert_state(AppState::Menu)
        .insert_resource(GameSession::default())
        .add_plugins(GameAudioPlugin { silent: true })
        .add_systems(OnEnter(AppState::Report), record_score);
    add_gameplay(&mut app);
    app.update();
    app.world_mut().send_event(StartRunEvent { mode });
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    app
}

fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

fn ball(app: &mut App) -> Mut<'_, Snowball> {
    let world = app.world_mut();
    let entity = world
        .query_filtered::<Entity, With<Snowball>>()
        .single(world);
    world.get_mut::<Snowball>(entity).unwrap()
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

fn clear_the_piste(app: &mut App) {
    let world = app.world_mut();
    let entities: Vec<Entity> = world
        .query_filtered::<Entity, With<WorldEntity>>()
        .iter(world)
        .collect();
    for entity in entities {
        world.entity_mut(entity).despawn_recursive();
    }
    world.resource_mut::<WorldDirector>().next_d = f32::MAX;
}

#[test]
fn a_slam_scores_even_if_pause_lands_on_the_same_frame() {
    use bystanders::{Bystander, BystanderKind};

    let mut app = headless_game(GameMode::ResortTour, 60.0);
    clear_the_piste(&mut app);
    let mut snowball = ball(&mut app);
    snowball.grounded = false;
    snowball.slamming = true;
    snowball.vy = -34.0;
    // Outside the direct hit range and inside the shockwave.
    let (x, d) = (snowball.x + 6.0, snowball.d);
    app.world_mut().spawn((
        Transform::from_xyz(x, 0.0, -d),
        WorldEntity { spawn_d: d },
        Bystander {
            kind: BystanderKind::Tourist,
            label: "Tourist",
            lei_value: 100,
            score_value: 10,
            base_x: x,
            d,
            y_offset: 0.0,
            phase: 0.0,
            speed_downhill: 0.0,
            weave_amp: 0.0,
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
            tumble_age: 0.0,
        },
    ));
    tap(&mut app, KeyCode::Escape);
    let stats = app.world().resource::<RunStats>();
    assert_eq!((stats.bystanders_tumbled, stats.total_lei), (1, 100));
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    assert_eq!(app.world().resource::<RunStats>().total_lei, 100);
}

#[test]
fn skiers_stay_until_the_snowball_has_passed_them() {
    use bystanders::Bystander;
    use std::collections::HashMap;

    let mut app = headless_game(GameMode::EndlessCarnival, 20.0);
    let mut seen: HashMap<Entity, f32> = HashMap::new();
    let mut passed = 0;
    for _ in 0..20 * 90 {
        // Keep the slowest speed, so that skiers get the longest way downhill.
        ball(&mut app).speed = config::BRAKE_MIN_SPEED;
        app.update();
        let player_d = ball(&mut app).d;
        let world = app.world_mut();
        let now: HashMap<Entity, f32> = world
            .query_filtered::<(Entity, &Transform), With<Bystander>>()
            .iter(world)
            .map(|(entity, tf)| (entity, -tf.translation.z))
            .collect();
        for (entity, d) in seen {
            if !now.contains_key(&entity) {
                assert!(
                    d < player_d - 80.0,
                    "Removed at {d} m, ball at {player_d} m"
                );
                passed += 1;
            }
        }
        seen = now;
    }
    assert!(passed > 20);
}

#[test]
fn ramp_launch_does_not_depend_on_side_entry_or_frame_rate() {
    for fps in [30.0, 60.0, 144.0] {
        for side_entry in [false, true] {
            let mut app = headless_game(GameMode::ResortTour, fps);
            clear_the_piste(&mut app);
            let (start, length, half_w) = (300.0, 12.4, 3.0);
            let mut terrain = app.world_mut().resource_mut::<MountainTerrain>();
            let x = terrain.center_x(start);
            terrain.terraces.clear();
            terrain.ramps.clear();
            terrain.add_ramp(x, start, length, half_w, 3.65);
            let d = if side_entry {
                start + length - 15.0 / fps as f32 * 1.5
            } else {
                start - 1.0
            };
            let y = terrain.height_at(x, d);
            let mut snowball = ball(&mut app);
            snowball.reset(x, y);
            snowball.d = d;
            snowball.speed = 15.0;
            snowball.y = y + snowball.radius * 0.94;
            if side_entry {
                snowball.x = x + half_w + 0.01;
                snowball.vx = -12.0;
            }
            let mut fastest = 0.0_f32;
            let mut flew = false;
            for _ in 0..fps as usize {
                app.update();
                let snowball = ball(&mut app);
                fastest = fastest.max(snowball.vy);
                flew |= !snowball.grounded;
            }
            assert!(flew, "{fps} fps, side entry {side_entry}");
            assert!(
                (5.0..9.0).contains(&fastest),
                "{fps} fps, side entry {side_entry}: {fastest} m/s"
            );
        }
    }
}

#[test]
fn slam_reaches_wide_buildings_at_the_edge_of_the_ring() {
    use destructibles::Destructible;
    use state::{ItemCategory, SmashSfxKind};

    let mut app = headless_game(GameMode::EndlessCarnival, 60.0);
    clear_the_piste(&mut app);
    let mut snowball = ball(&mut app);
    snowball.radius = config::MAX_ENDLESS_RADIUS;
    let origin = snowball.pos();
    let max_radius = snowball.radius * 3.0 + 4.8;
    let half_extents = Vec3::new(12.0, 4.0, 2.0);
    let gap = max_radius + half_extents.x - 1.0;
    app.world_mut().spawn((
        Transform::from_translation(origin - Vec3::Z * gap),
        WorldEntity { spawn_d: gap },
        Destructible {
            name: "Hotel",
            category: ItemCategory::Building,
            lei_value: 500,
            score_value: 50,
            required_tier: 1,
            half_extents,
            material_sfx: SmashSfxKind::Concrete,
            mass_gain: 0.1,
            is_finale_palace: false,
            debris_color: Color::WHITE,
            crushed: false,
        },
    ));
    app.world_mut()
        .send_event(GroundSlamWaveEvent { origin, max_radius });
    app.update();
    assert_eq!(app.world().resource::<RunStats>().total_lei, 500);
}

#[test]
fn endless_lap_follows_the_zone_wrap_without_a_palace_hit() {
    for (mode, lap) in [(GameMode::EndlessCarnival, 2), (GameMode::ResortTour, 1)] {
        let mut app = headless_game(mode, 60.0);
        clear_the_piste(&mut app);
        ball(&mut app).d = config::TOUR_DISTANCE - 1.0;
        app.update();
        assert_eq!(app.world().resource::<GameSession>().lap, 1);
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().resource::<GameSession>().lap, lap);
        assert_eq!(app.world().resource::<RunStats>().palaces_flattened, 0);
    }
}

#[test]
fn a_late_hop_does_not_skip_the_report_and_restart_clears_effects() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
    clear_the_piste(&mut app);
    ball(&mut app).d = config::TOUR_DISTANCE;
    app.update();
    tap(&mut app, KeyCode::Space);
    assert_eq!(state(&app), AppState::Report);
    for _ in 0..40 {
        app.update();
        assert_eq!(state(&app), AppState::Report);
    }
    assert_eq!(app.world().resource::<HighScoreStore>().entries.len(), 1);
    let popup = app
        .world_mut()
        .spawn(FloatingPopup {
            age: 0.0,
            max_age: 9.0,
        })
        .id();
    tap(&mut app, KeyCode::Space);
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    assert!(app.world().get_entity(popup).is_err());
}

#[test]
fn both_modes_run_headless_from_start_to_finish() {
    for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
        let mut app = headless_game(mode, 20.0);
        for _ in 0..20 * 600 {
            app.update();
            let snowball = ball(&mut app);
            assert!(snowball.pos().is_finite() && snowball.vy.abs() < 60.0);
            if state(&app) == AppState::Report || app.world().resource::<GameSession>().lap == 2 {
                break;
            }
        }
        let endless = mode == GameMode::EndlessCarnival;
        assert_eq!(state(&app) == AppState::Report, !endless);
        assert_eq!(app.world().resource::<GameSession>().lap == 2, endless);
        assert!(app.world().resource::<RunStats>().score > 0);
        assert!(app.world().resource::<RunStats>().distance_m > 5000.0);
    }
}

#[test]
fn output_flags_need_a_path() {
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let flag = "--export-audio-preview";
    assert_eq!(path_after(&args(&["game"]), flag), Ok(None));
    assert_eq!(
        path_after(&args(&["game", flag, "a.wav"]), flag),
        Ok(Some("a.wav"))
    );
    assert!(path_after(&args(&["game", flag]), flag).is_err());
    assert!(path_after(&args(&["game", flag, "--silent"]), flag).is_err());
}

#[test]
fn all_spawned_ui_text_fits_the_embedded_ascii_font() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
    app.add_systems(OnEnter(AppState::Report), populate_report_on_enter);
    {
        let mut stats = app.world_mut().resource_mut::<RunStats>();
        stats.record_property("Dacia 1310", 75_000, 340);
        stats.max_diameter_m = 8.4;
        stats.distance_m = config::TOUR_DISTANCE;
    }
    ball(&mut app).d = config::TOUR_DISTANCE;
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Report);

    let world = app.world_mut();
    let mut texts = world.query::<&Text>();
    let count = texts.iter(world).count();
    assert!(count >= 20);
    for text in texts.iter(world) {
        assert!(
            text.0.chars().all(|c| c.is_ascii_graphic() || c == ' '),
            "Non-ASCII or control glyph in UI text: {:?}",
            text.0
        );
    }
}

#[test]
fn diagonal_gamepad_stick_and_menu_confirm_click_do_not_cancel_or_double_toggle() {
    use ui::menu::{HighScoresPanel, MenuAction, MenuBtn, MenuNav};

    let mut app = headless_game(GameMode::ResortTour, 60.0);
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Menu);
    app.update();
    assert_eq!(state(&app), AppState::Menu);

    // Diagonal up-right deflection (45 deg) picks the dominant axis and moves focus by 1.
    let mut gp = Gamepad::default();
    gp.analog_mut().set(GamepadAxis::LeftStickX, 0.70);
    gp.analog_mut().set(GamepadAxis::LeftStickY, 0.74);
    let gp_entity = app.world_mut().spawn(gp).id();
    app.world_mut().resource_mut::<MenuNav>().main_index = 2;
    app.update();
    assert_eq!(app.world().resource::<MenuNav>().main_index, 1);

    // Simultaneous keyboard confirm + mouse press on ToggleScores opens the drawer in one frame.
    app.world_mut().entity_mut(gp_entity).despawn();
    app.world_mut().resource_mut::<MenuNav>().main_index = 2;
    let world = app.world_mut();
    let scores_btn = world
        .query::<(Entity, &MenuBtn)>()
        .iter(world)
        .find(|(_, b)| b.action == MenuAction::ToggleScores)
        .unwrap()
        .0;
    *world.get_mut::<Interaction>(scores_btn).unwrap() = Interaction::Pressed;
    tap(&mut app, KeyCode::Enter);

    assert!(app.world().resource::<MenuNav>().showing_scores);
    let world = app.world_mut();
    let panel_node = world
        .query_filtered::<&Node, With<HighScoresPanel>>()
        .single(world);
    assert_eq!(panel_node.display, Display::Flex);
}

#[test]
fn pause_displays_and_expires_music_toast() {
    use ui::menu::PauseMusicLabel;

    let mut app = run_app(AppState::Paused, GameMode::ResortTour);
    app.add_plugins(GameAudioPlugin { silent: true })
        .init_resource::<PlayerInput>()
        .add_event::<StartRunEvent>()
        .add_systems(Startup, spawn_menu_ui)
        .add_systems(Update, handle_pause_and_music_hotkeys);
    app.world_mut().resource_mut::<GameSession>().status_toast =
        Some(("No files in assets/music/".to_string(), 0.03));
    app.update();

    let read_label = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<PauseMusicLabel>>()
            .single(world)
            .0
            .clone()
    };
    assert_eq!(read_label(&mut app), "No files in assets/music/");

    app.world_mut()
        .resource_mut::<Time<()>>()
        .advance_by(Duration::from_millis(40));
    app.update();
    assert_eq!(read_label(&mut app), "Source: Resort Soundtrack");
    assert!(app.world().resource::<GameSession>().status_toast.is_none());
}

#[test]
fn returning_to_menu_clears_active_debris_particles_rings_and_popups() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
    {
        let world = app.world_mut();
        let (mut chunk, mut vis) = world
            .query::<(&mut DebrisChunk, &mut Visibility)>()
            .iter_mut(world)
            .next()
            .unwrap();
        chunk.active = true;
        *vis = Visibility::Visible;

        let (mut particle, mut p_vis) = world
            .query_filtered::<(&mut Particle, &mut Visibility), Without<DebrisChunk>>()
            .iter_mut(world)
            .next()
            .unwrap();
        particle.active = true;
        *p_vis = Visibility::Visible;
    }
    let ring = app
        .world_mut()
        .spawn(SlamRing {
            max_radius: 8.0,
            age: 0.1,
            duration: 0.5,
        })
        .id();
    let popup = app
        .world_mut()
        .spawn(FloatingPopup {
            age: 0.1,
            max_age: 2.0,
        })
        .id();

    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Menu);
    app.update();
    assert_eq!(state(&app), AppState::Menu);
    assert!(app.world().get_entity(ring).is_err());
    assert!(app.world().get_entity(popup).is_err());

    let world = app.world_mut();
    assert!(
        world
            .query::<(&DebrisChunk, &Visibility)>()
            .iter(world)
            .all(|(c, v)| !c.active && *v == Visibility::Hidden)
    );
    assert!(
        world
            .query_filtered::<(&Particle, &Visibility), Without<DebrisChunk>>()
            .iter(world)
            .all(|(p, v)| !p.active && *v == Visibility::Hidden)
    );
}

#[test]
fn multi_tier_growth_emits_all_crossed_tiers_and_trench_skips_teleports() {
    use bevy::render::{primitives::Aabb, view::visibility::calculate_bounds};

    let mut app = headless_game(GameMode::EndlessCarnival, 60.0);
    clear_the_piste(&mut app);
    ball(&mut app).radius = 4.1;
    app.update();
    let events = app.world().resource::<Events<TierUpEvent>>();
    let mut reader = events.get_cursor();
    let unlocked: Vec<u8> = reader.read(events).map(|e| e.new_tier).collect();
    assert_eq!(unlocked, vec![2, 3, 4]);

    let mut trench_app = run_app(AppState::Playing, GameMode::ResortTour);
    let trench = trench_app.world_mut().spawn(Aabb::default()).id();
    let mut b = Snowball::default();
    b.d = 1520.0;
    let ball_ent = trench_app.world_mut().spawn(b).id();
    trench_app
        .init_resource::<MountainTerrain>()
        .init_resource::<Assets<Mesh>>()
        .insert_resource(TerrainVisuals {
            snow_material: default(),
            chunks: default(),
            trench_entity: Some(trench),
            trench_rows: vec![(0.0, 18.0, 1.0, true), (0.0, 20.0, 1.0, true)],
            last_trench_d: 20.0,
        })
        .add_systems(Update, (update_trench_ribbon, calculate_bounds).chain());
    trench_app.update();
    trench_app
        .world_mut()
        .get_mut::<Snowball>(ball_ent)
        .unwrap()
        .d = 1522.0;
    trench_app.update();
    let bounds = trench_app.world().get::<Aabb>(trench).unwrap();
    // Stale rows at 18..20 m are dropped across the jump; bounds cover only 1520..1522 m.
    assert_eq!(bounds.center.z, -1521.0);
    assert_eq!(bounds.half_extents.z, 1.0);
}

#[test]
fn preview_dir_error_and_failed_score_save_clean_up() {
    let dir = std::env::temp_dir().join(format!("doom-resort-io-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let regular_file = dir.join("not-a-dir");
    std::fs::write(&regular_file, b"file").unwrap();
    assert!(PreviewCapture::create(regular_file).is_err());

    // Renaming a temp score file onto an existing directory fails and removes `.tmp`.
    let as_dir = dir.join("scores_dir.json");
    std::fs::create_dir_all(&as_dir).unwrap();
    let mut store = HighScoreStore::default();
    assert!(store.save_to_path(&as_dir).is_err());
    assert!(!dir.join("scores_dir.json.tmp").exists());

    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn dismissing_pause_on_its_first_frame_keeps_pause_labels_populated() {
    use ui::menu::{PauseAction, PauseMusicLabel, PauseRoot};

    let mut app = headless_game(GameMode::ResortTour, 60.0);
    tap(&mut app, KeyCode::Escape);

    // Dismiss Pause on its first visible frame while toggling music at the same time.
    let mut gp = Gamepad::default();
    gp.digital_mut().press(GamepadButton::East);
    app.world_mut().spawn(gp);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyM);
    app.update();
    assert_eq!(state(&app), AppState::Paused);

    let world = app.world_mut();
    let pause_display = world
        .query_filtered::<&Node, With<PauseRoot>>()
        .single(world)
        .display;
    assert_eq!(pause_display, Display::Flex);

    let source_text = world
        .query_filtered::<&Text, With<PauseMusicLabel>>()
        .single(world)
        .0
        .clone();
    assert_ne!(source_text, "Music: Resort Soundtrack");
    assert!(!source_text.is_empty());

    let toggle_texts: Vec<String> = world
        .query::<(&Children, &PauseAction)>()
        .iter(world)
        .filter(|(_, action)| matches!(action, PauseAction::ToggleMusic | PauseAction::ToggleSound))
        .map(|(children, _)| world.get::<Text>(children[0]).unwrap().0.clone())
        .collect();
    assert_eq!(toggle_texts.len(), 2);
    assert!(toggle_texts.iter().any(|t| t.starts_with("MUSIC ")));
    assert!(toggle_texts.iter().any(|t| t.starts_with("SOUND ")));

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(KeyCode::KeyM);
    app.update();
    assert_eq!(state(&app), AppState::Playing);
}
