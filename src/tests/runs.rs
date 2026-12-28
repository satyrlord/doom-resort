use super::*;

#[test]
fn crossing_finish_without_a_palace_only_ends_the_tour() {
    for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
        let mut app = headless_game(mode, 60.0);
        clear_the_piste(&mut app);
        ball(&mut app).d = config::TOUR_DISTANCE - 1.0;
        app.update();
        assert!(app.world().resource::<RunStats>().distance_m < config::TOUR_DISTANCE);
        ball(&mut app).d = config::TOUR_DISTANCE + 0.1;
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
    let mut app = headless_game(GameMode::ResortTour, 50.0);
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
fn repeated_pause_finish_requests_record_one_score() {
    let mut app = headless_game(GameMode::EndlessCarnival, 50.0);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    for _ in 0..3 {
        app.world_mut().send_event(RunCommand::Finish);
        app.update();
    }
    let scores = &app.world().resource::<HighScoreStore>().entries;
    assert_eq!(scores.len(), 1);
    assert_eq!(scores[0].mode, GameMode::EndlessCarnival);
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
            phase: 0.0,
            speed_downhill: 0.0,
            weave_amp: 0.0,
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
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
fn collision_growth_unlocks_tiers_updates_diameter_and_freezes_across_pause() {
    use bevy::input::gamepad::GamepadRumbleRequest;
    use destructibles::Destructible;
    use state::{ItemCategory, SmashSfxKind};

    let mut app = headless_game(GameMode::ResortTour, 60.0);
    clear_the_piste(&mut app);
    let gamepad = app.world_mut().spawn(Gamepad::default()).id();
    let origin = {
        let mut snowball = ball(&mut app);
        snowball.radius = 1.60;
        snowball.pos()
    };
    app.world_mut().spawn((
        Transform::from_translation(origin),
        WorldEntity { spawn_d: -origin.z },
        Destructible {
            name: "Kiosk",
            category: ItemCategory::Building,
            lei_value: 260_000,
            score_value: 480,
            required_tier: 1,
            half_extents: Vec3::splat(2.0),
            material_sfx: SmashSfxKind::Wood,
            mass_gain: 0.14,
            is_finale_palace: false,
        },
    ));

    tap(&mut app, KeyCode::Escape);
    assert_eq!(app.world().resource::<GameSession>().last_tier, 2);
    assert!(app.world().resource::<RunStats>().max_diameter_m >= 3.48);
    let world = app.world_mut();
    let (grown, visual) = world.query::<(&Snowball, &Transform)>().single(world);
    assert_eq!(visual.scale, Vec3::splat(grown.radius));

    let shake_before_pause = app.world().resource::<CameraRig>().shake;
    assert!(shake_before_pause > 0.0);

    let rumbles = app.world().resource::<Events<GamepadRumbleRequest>>();
    let mut cursor = rumbles.get_cursor();
    let requests: Vec<_> = cursor.read(rumbles).collect();
    assert!(
        requests
            .iter()
            .all(|req| matches!(req, GamepadRumbleRequest::Stop { gamepad: gp } if *gp == gamepad))
    );
    assert!(!requests.is_empty());

    let world = app.world_mut();
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .any(|t| t.0 == "TIER 2 UNLOCKED!")
    );

    for _ in 0..180 {
        app.update();
    }
    assert_eq!(state(&app), AppState::Paused);
    assert_eq!(
        app.world().resource::<CameraRig>().shake,
        shake_before_pause
    );
    let world = app.world_mut();
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .any(|t| t.0 == "TIER 2 UNLOCKED!")
    );
}

#[test]
fn the_desktop_and_the_simulation_agree_through_a_complete_tour() {
    use bevy::time::TimeUpdateStrategy;
    let mut desktop = headless_game(GameMode::ResortTour, 20.0);
    let mut core = App::new();
    core.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        SimulationPlugin { seed: Some(1984) },
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
    core.update();
    core.world_mut()
        .send_event(RunCommand::Start(GameMode::ResortTour));
    core.update();
    core.update();
    for frame in 0..(20 * 600) {
        let mut keys = desktop.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        let hop = matches!(frame % 181, 56 | 65);
        let ram = frame % 159 < 60;
        for (down, key) in [(hop, KeyCode::Space), (ram, KeyCode::KeyW)] {
            if down {
                keys.press(key);
            } else {
                keys.release(key);
            }
        }
        *core.world_mut().resource_mut::<DriveInput>() = DriveInput {
            ram: if ram { 1.0 } else { 0.0 },
            hop_pressed: hop,
            ..default()
        };
        core.update();
        desktop.update();
        assert_eq!(state(&core), state(&desktop), "run state on frame {frame}");
        assert_eq!(
            ball(&mut core).pos(),
            ball(&mut desktop).pos(),
            "position on frame {frame}"
        );
        let a = core.world().resource::<RunStats>();
        let b = desktop.world().resource::<RunStats>();
        assert_eq!(
            (
                a.score,
                a.total_lei,
                a.bystanders_tumbled,
                a.hats_knocked_off
            ),
            (
                b.score,
                b.total_lei,
                b.bystanders_tumbled,
                b.hats_knocked_off
            ),
            "score on frame {frame}"
        );
        if state(&core) == AppState::Report {
            assert_eq!(a.itemized, b.itemized);
            assert!(a.bystanders_tumbled > 0 && a.score > 0);
            return;
        }
    }
    panic!("The tour did not end.");
}
