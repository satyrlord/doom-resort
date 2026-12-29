use super::*;
use view::caught::CaughtGuest;

#[test]
fn crossing_the_line_ends_each_map_even_without_the_town_hall() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        clear_the_piste(&mut app);
        ball(&mut app).d = mode.distance() - 1.0;
        app.update();
        assert!(app.world().resource::<RunStats>().distance_m < mode.distance());
        ball(&mut app).d = mode.distance() - 0.01;
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), AppState::Report);
        assert_eq!(app.world().resource::<HighScoreStore>().entries.len(), 1);
    }
}

#[test]
fn the_town_hall_scores_before_the_line_but_only_celebrates_at_the_finish() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 30.0);
        let d = mode.distance() - 48.0;
        let terrain = app
            .world()
            .resource::<doom_resort::terrain::MountainTerrain>();
        let x = terrain.center_x(d);
        let y = terrain.height_at(x, d);
        ball(&mut app).stage(mode, x, y, d, 5.8);
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Playing);
        let stats = app.world().resource::<RunStats>();
        assert!(stats.town_hall_crushed && stats.score >= 15_000);
        assert_eq!(stats.itemized["Primăria"].0, 1);
        {
            let mut player = ball(&mut app);
            player.grounded = false;
            player.y += 6.0;
            player.vy = 7.0;
            player.vx = 4.0;
        }
        ball(&mut app).d = mode.distance() - 0.01;
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), AppState::FinaleClimax);
        assert!(app.world().resource::<HighScoreStore>().entries.is_empty());
        assert_eq!(ball(&mut app).vx, 0.0);
        let visible = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&ui::hud::FinishBanner>().iter(world).count()
        };
        assert_eq!(visible(&mut app), 1);
        for _ in 0..95 {
            app.update();
        }
        assert!(app.world().resource::<CameraRig>().pos.z < -mode.distance());
        let world = app.world_mut();
        assert!(world.query::<&Particle>().iter(world).any(|p| p.active));
        for _ in 0..17 {
            app.update();
        }
        assert_eq!(visible(&mut app), 0);
        assert_eq!(state(&app), AppState::Report);
        assert!(ball(&mut app).grounded);
        assert_eq!(app.world().resource::<HighScoreStore>().entries.len(), 1);
        assert_eq!(
            app.world().resource::<RunStats>().distance_m,
            mode.distance()
        );
    }
}

#[test]
fn reentering_celebration_after_an_interrupted_beat_zero_still_fires_opening_bursts() {
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    for _ in 0..2 {
        app.world_mut().resource_mut::<RunStats>().town_hall_crushed = true;
        ball(&mut app).d = GameMode::Direct.distance();
        app.update();
        app.world_mut()
            .resource_mut::<Events<SnowBurstEvent>>()
            .clear();
        app.update();
        assert_eq!(state(&app), AppState::FinaleClimax);
        let bursts = app.world().resource::<Events<SnowBurstEvent>>();
        assert_eq!(bursts.get_cursor().read(bursts).count(), 2);
        // Leave before beat 1 (0.53 s) so the local beat tracker stays at 0.
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Report);
        app.update();
        app.world_mut().send_event(RunCommand::Restart);
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Playing);
        clear_the_piste(&mut app);
    }
}

#[test]
fn repeated_pause_finish_requests_record_one_score() {
    let mut app = headless_game(GameMode::Extended, 50.0);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    for _ in 0..3 {
        app.world_mut().send_event(RunCommand::Finish);
        app.update();
    }
    let scores = &app.world().resource::<HighScoreStore>().entries;
    assert_eq!(scores.len(), 1);
    assert_eq!(
        scores[0].mode,
        doom_resort::scores::ScoreMap::Map(GameMode::Extended)
    );
}

fn place_tourist(app: &mut App, side: f32, phase: f32) -> Entity {
    use bystanders::{BystanderKind, GuestSize};
    place_guest(app, BystanderKind::Onlooker(GuestSize::Big), side, phase)
}

fn place_guest(app: &mut App, kind: bystanders::BystanderKind, side: f32, phase: f32) -> Entity {
    let snowball = ball(app);
    let (x, d) = (snowball.x + side, snowball.d + 0.4);
    app.world_mut()
        .spawn((
            doom_resort::world_gen::Model::Person(kind),
            Transform::from_xyz(x, 0.0, -d),
            WorldEntity { spawn_d: d },
            bystanders::Bystander::new(kind, x, d, phase, 100),
        ))
        .id()
}

fn passenger(app: &mut App) -> Option<(&CaughtGuest, &Transform)> {
    let world = app.world_mut();
    let mut query = world.query::<(&CaughtGuest, &Transform)>();
    let mut guests = query.iter(world);
    let first = guests.next();
    assert!(guests.next().is_none());
    first
}

#[test]
fn small_guests_tumble_clear_and_pay_double_once_even_on_landings() {
    use bystanders::{Bystander, BystanderKind::*, GuestSize::*};
    for role in [Skier, Walker, Onlooker, IndoorTourist] {
        for landing in [false, true] {
            let score = |size| {
                let mut app = headless_game(GameMode::Direct, 60.0);
                clear_the_piste(&mut app);
                // The second combo step exposes rounding errors in the size bonus.
                app.world_mut()
                    .resource_mut::<RunStats>()
                    .record_property("Fence", 0, 0);
                if landing {
                    let mut ball = ball(&mut app);
                    ball.grounded = false;
                    ball.slamming = true;
                    ball.airborne_time = 0.5;
                    ball.vy = -34.0;
                }
                let guest = place_guest(&mut app, role(size), 0.0, 0.0);
                app.update();
                assert!(app.world().get::<Bystander>(guest).unwrap().tumbled);
                if size == Small {
                    assert!(passenger(&mut app).is_none());
                    assert_ne!(
                        app.world().get::<Visibility>(guest),
                        Some(&Visibility::Hidden)
                    );
                } else {
                    assert_eq!(passenger(&mut app).unwrap().0.legs_out, landing);
                }
                app.update();
                let stats = app.world().resource::<RunStats>();
                assert_eq!(
                    (stats.combo, stats.bystanders_tumbled, stats.total_lei),
                    (2, 1, 100)
                );
                stats.score
            };
            let regular = score(Big);
            assert!(regular > 0);
            assert_eq!(score(Small), regular * 2);
        }
    }
}

#[test]
fn a_small_guest_never_takes_the_eligible_passengers_slot() {
    use bystanders::{BystanderKind::*, GuestSize::*};
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let small = place_guest(&mut app, Walker(Small), -0.5, 0.0);
    let big = place_guest(&mut app, Walker(Big), 0.5, 0.0);
    app.update();
    assert!(passenger(&mut app).is_some());
    assert_ne!(
        app.world().get::<Visibility>(small),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().get::<Visibility>(big),
        Some(&Visibility::Hidden)
    );
    assert_eq!(app.world().resource::<RunStats>().bystanders_tumbled, 2);
}

#[test]
fn caught_guest_turns_sinks_and_scores_once_on_each_map() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 30.0);
        clear_the_piste(&mut app);
        let guest = place_tourist(&mut app, 0.0, 0.1);
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(guest),
            Some(&Visibility::Hidden)
        );
        let (rider, start) = passenger(&mut app).unwrap();
        assert!(!rider.legs_out);
        let anchor = start.translation.normalize();
        let mut peak = 0.0_f32;
        for _ in 0..90 {
            app.update();
            let (rider, pose) = passenger(&mut app).unwrap();
            assert!(pose.translation.normalize().abs_diff_eq(anchor, 0.001));
            peak = peak.max(rider.exposure);
        }
        let (rider, pose) = passenger(&mut app).unwrap();
        assert!(peak > 0.65 && rider.exposure < 0.5);
        assert!(pose.translation.length() < 0.3);
        for _ in 0..31 {
            app.update();
        }
        assert!(passenger(&mut app).is_none());
        assert_eq!(app.world().resource::<RunStats>().bystanders_tumbled, 1);
    }
}

#[test]
fn direct_landings_catch_boots_and_restart_clears_the_paused_guest() {
    for height in [0.0, 1.4] {
        let mut app = headless_game(GameMode::Direct, 60.0);
        clear_the_piste(&mut app);
        let mut snowball = ball(&mut app);
        snowball.grounded = false;
        snowball.slamming = true;
        snowball.airborne_time = 0.5;
        snowball.vy = -34.0;
        snowball.y += height;
        place_tourist(&mut app, 0.0, 4.0);
        place_tourist(&mut app, 1.1, 0.0);
        tap(&mut app, KeyCode::Escape);
        let (guest, pose) = passenger(&mut app).unwrap();
        assert!(guest.legs_out && pose.translation.length() > 1.6);
        assert!(pose.translation.dot(pose.rotation * Vec3::Y) < 0.0);
        let age = guest.age;
        app.update();
        assert_eq!(passenger(&mut app).unwrap().0.age, age);
        assert_eq!(app.world().resource::<RunStats>().bystanders_tumbled, 2);
        app.world_mut().send_event(RunCommand::Restart);
        app.update();
        assert!(passenger(&mut app).is_none());
    }
}

#[test]
fn a_slam_scores_even_if_pause_lands_on_the_same_frame() {
    let mut app = headless_game(GameMode::Standard, 60.0);
    clear_the_piste(&mut app);
    let mut snowball = ball(&mut app);
    snowball.grounded = false;
    snowball.slamming = true;
    snowball.vy = -34.0;
    // Outside the direct hit range and inside the shockwave.
    place_tourist(&mut app, 6.0, 0.0);
    tap(&mut app, KeyCode::Escape);
    assert!(passenger(&mut app).is_none());
    let stats = app.world().resource::<RunStats>();
    assert_eq!((stats.bystanders_tumbled, stats.total_lei), (1, 100));
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    assert_eq!(app.world().resource::<RunStats>().total_lei, 100);
}

#[test]
fn a_late_hop_does_not_skip_the_report_and_restart_clears_effects() {
    let mut app = headless_game(GameMode::Standard, 60.0);
    clear_the_piste(&mut app);
    ball(&mut app).d = GameMode::Standard.distance();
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

    let mut app = headless_game(GameMode::Standard, 60.0);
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
            is_town_hall: false,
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
    let mut desktop = headless_game(GameMode::Standard, 20.0);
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
        .send_event(RunCommand::Start(GameMode::Standard));
    core.update();
    core.update();
    for frame in 0..(20 * 600) {
        let mut keys = desktop.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        let hop = matches!(frame % 181, 56 | 65);
        let ram = frame % 159 < 60;
        let avalanche = frame % 780 == 95;
        for (down, key) in [
            (hop, KeyCode::Space),
            (ram, KeyCode::KeyW),
            (avalanche, KeyCode::KeyE),
        ] {
            if down {
                keys.press(key);
            } else {
                keys.release(key);
            }
        }
        *core.world_mut().resource_mut::<DriveInput>() = DriveInput {
            ram: if ram { 1.0 } else { 0.0 },
            hop_pressed: hop,
            avalanche_pressed: avalanche,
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
        assert_eq!(ball(&mut core).avalanche(), ball(&mut desktop).avalanche());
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

#[test]
fn avalanche_sweeps_guests_clear_and_an_early_report_restores_the_ball() {
    use bystanders::{BystanderKind::Onlooker, GuestSize::Small};
    let mut app = headless_game(GameMode::Standard, 60.0);
    clear_the_piste(&mut app);
    let initial = ball(&mut app).radius;
    place_tourist(&mut app, 0.0, 0.0);
    place_guest(&mut app, Onlooker(Small), 5.0, 0.0);
    tap(&mut app, KeyCode::KeyE);
    for _ in 1..30 {
        app.update();
    }
    assert!(passenger(&mut app).is_none());
    assert_eq!(app.world().resource::<RunStats>().bystanders_tumbled, 2);
    assert_eq!(app.world().resource::<RunStats>().score, 194 + 209 * 2);
    assert!(ball(&mut app).radius < initial);
    let has_label = |app: &mut App, label: &str| {
        let world = app.world_mut();
        world.query::<&Text>().iter(world).any(|t| t.0 == label)
    };
    assert!(has_label(&mut app, "AVALANCHE: ALL TIERS"));
    assert!(has_label(&mut app, "3.5 s"));
    tap(&mut app, KeyCode::Escape);
    app.update();
    app.world_mut().send_event(RunCommand::Finish);
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Report);
    let world = app.world_mut();
    let (player, pose) = world.query::<(&Snowball, &Transform)>().single(world);
    assert_eq!(player.radius, initial);
    assert_eq!(pose.scale, Vec3::splat(initial));
    assert_eq!(pose.translation, player.pos());
    assert_eq!(world.resource::<HighScoreStore>().entries.len(), 1);
    world.send_event(RunCommand::NextMap);
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    assert_eq!(app.world().resource::<GameSession>().mode, GameMode::Scenic);
    assert!(ball(&mut app).avalanche_ready());
    assert!(has_label(&mut app, "READY  [E] / X"));
    assert_eq!(app.world().resource::<RunStats>().score, 0);
}

#[test]
fn an_avalanche_on_the_finish_frame_misses_town_hall_and_still_records_once() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        clear_the_piste(&mut app);
        let start = ball(&mut app).radius;
        ball(&mut app).d = mode.distance() - 0.01;
        tap(&mut app, KeyCode::KeyE);
        assert!(ball(&mut app).avalanche().is_none());
        assert_eq!(ball(&mut app).radius, start);
        app.update();
        assert_eq!(state(&app), AppState::Report);
        assert!(!app.world().resource::<RunStats>().town_hall_crushed);
        assert_eq!(app.world().resource::<HighScoreStore>().entries.len(), 1);
    }
}

#[test]
fn avalanche_requires_a_fresh_press_after_recovery_and_recharge() {
    let mut app = headless_game(GameMode::Direct, 20.0);
    clear_the_piste(&mut app);
    let status = |app: &mut App, label: &str| {
        let world = app.world_mut();
        assert!(
            world.query::<&Text>().iter(world).any(|t| t.0 == label),
            "Missing {label}"
        );
    };
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyE);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    for _ in 1..80 {
        app.update();
    }
    let after_wave = ball(&mut app).d;
    status(&mut app, "Ball recovery");
    status(&mut app, "500 m");
    assert!(ball(&mut app).radius < config::START_RADIUS);
    ball(&mut app).d = after_wave + 500.0;
    app.update();
    status(&mut app, "Recharge");
    assert!(ball(&mut app).avalanche().is_none());
    ball(&mut app).d = after_wave + 1000.0;
    app.update();
    app.update();
    status(&mut app, "READY  [E] / X");
    assert!(ball(&mut app).avalanche_ready());
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(KeyCode::KeyE);
    let mut gamepad = Gamepad::default();
    gamepad.digital_mut().press(GamepadButton::West);
    app.world_mut().spawn(gamepad);
    app.update();
    assert!(ball(&mut app).avalanche().is_some());
}

#[test]
fn the_avalanche_limits_popups_but_every_property_still_scores() {
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let pos = ball(&mut app).pos();
    for x in -2..=2 {
        app.world_mut().spawn((
            Transform::from_translation(pos + Vec3::X * x as f32),
            destructibles::Destructible {
                name: "Fence",
                category: ItemCategory::Prop,
                lei_value: 100,
                score_value: 100,
                required_tier: 2,
                half_extents: Vec3::splat(0.35),
                material_sfx: SmashSfxKind::Wood,
                mass_gain: 0.1,
                is_town_hall: false,
            },
        ));
    }
    tap(&mut app, KeyCode::KeyE);
    let world = app.world_mut();
    let stats = world.resource::<RunStats>();
    assert_eq!((stats.combo, stats.total_lei, stats.score), (5, 500, 620));
    assert_eq!(world.query::<&FloatingPopup>().iter(world).count(), 2);
}

#[test]
fn the_crush_meter_marks_only_the_shrunken_balls_tiers_as_permanent() {
    let mut app = headless_game(GameMode::Extended, 30.0);
    clear_the_piste(&mut app);
    ball(&mut app).radius = 3.0;
    tap(&mut app, KeyCode::KeyE);
    for _ in 1..30 {
        app.update();
    }
    let fills = |app: &mut App, value| {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<ui::hud::TierBox>>()
            .iter(world)
            .filter(|node| node.height == Val::Percent(value))
            .count()
    };
    assert_eq!(fills(&mut app, 100.0), 2);
    assert_eq!(fills(&mut app, 50.0), 3);
    for _ in 30..120 {
        app.update();
    }
    assert_eq!(fills(&mut app, 100.0), 2);
    assert_eq!(fills(&mut app, 0.0), 3);
}
