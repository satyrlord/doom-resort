use super::common::*;
use crate::*;
use bevy::{state::app::StatesPlugin, time::TimeUpdateStrategy};
use std::time::Duration;

fn headless_game(mode: GameMode, fps: f64) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        SimulationPlugin { seed: Some(1984) },
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / fps,
    )));
    app.update();
    app.world_mut().send_event(RunCommand::Start(mode));
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    app
}

#[test]
fn ski_school_bonus_applies_only_to_the_seventh_pupil_in_a_run() {
    use bystanders::{Bystander, BystanderKind};

    let mut app = headless_game(GameMode::ResortTour, 60.0);
    let world = app.world_mut();
    let pupils: Vec<_> = world
        .query::<(Entity, &Bystander)>()
        .iter(world)
        .filter(|(_, b)| b.kind == BystanderKind::SkiSchool)
        .take(8)
        .map(|(entity, b)| (entity, b.lei_value))
        .collect();
    assert_eq!(pupils.len(), 8);
    let mut total = 0;
    for (index, (entity, lei)) in pupils.into_iter().enumerate() {
        app.world_mut().send_event(BystanderReactionEvent {
            entity,
            impact_origin: Vec3::ZERO,
            impact_velocity: Vec3::ZERO,
            is_slam: false,
        });
        app.update();
        total += lei;
        if index == 6 {
            total += 250_000;
        }
        let stats = app.world().resource::<RunStats>();
        assert_eq!(stats.total_lei, total);
        assert_eq!(
            stats.itemized.values().map(|(_, lei)| lei).sum::<u64>(),
            total
        );
        assert_eq!(stats.combo, (index + 1) as u32);
    }
    app.world_mut().send_event(RunCommand::Pause);
    app.update();
    app.update();
    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    assert_eq!(app.world().resource::<GameSession>().ski_school_hits, 0);
    assert_eq!(app.world().resource::<RunStats>().total_lei, 0);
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
        },
    ));
    // Overlapping waves and a later wave must all count the building only once.
    for count in [2, 1] {
        for _ in 0..count {
            app.world_mut()
                .send_event(GroundSlamWaveEvent { origin, max_radius });
        }
        app.update();
        assert_eq!(app.world().resource::<RunStats>().total_lei, 500);
    }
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
fn multi_tier_growth_emits_all_crossed_tiers() {
    let mut app = headless_game(GameMode::EndlessCarnival, 60.0);
    clear_the_piste(&mut app);
    ball(&mut app).radius = 4.1;
    app.update();
    let events = app.world().resource::<Events<TierUpEvent>>();
    let mut reader = events.get_cursor();
    let unlocked: Vec<u8> = reader.read(events).map(|e| e.new_tier).collect();
    assert_eq!(unlocked, [2, 3, 4]);
}

#[test]
fn the_same_seed_repeats_a_tumble_even_after_a_long_pause() {
    fn first_tumble(paused: bool) -> (Vec3, Vec3, u32) {
        use bystanders::Bystander;
        let mut app = headless_game(GameMode::ResortTour, 60.0);
        if paused {
            app.world_mut().send_event(RunCommand::Pause);
            app.update();
            app.update();
            let elapsed = app.world().resource::<GameClock>().elapsed_secs;
            let position = ball(&mut app).pos();
            for _ in 0..180 {
                app.update();
            }
            assert_eq!(app.world().resource::<GameClock>().elapsed_secs, elapsed);
            assert_eq!(ball(&mut app).pos(), position);
            app.world_mut().send_event(RunCommand::Resume);
            app.update();
        } else {
            app.update();
        }
        let world = app.world_mut();
        let entity = world
            .query_filtered::<Entity, With<Bystander>>()
            .iter(world)
            .next()
            .unwrap();
        let hit = BystanderReactionEvent {
            entity,
            impact_origin: Vec3::ZERO,
            impact_velocity: -Vec3::Z,
            is_slam: false,
        };
        world.send_event(hit.clone());
        world.send_event(hit);
        app.update();
        let world = app.world();
        let stats = world.resource::<RunStats>();
        assert_eq!(stats.bystanders_tumbled, 1);
        let cues = world.resource::<Events<SoundCue>>();
        assert_eq!(
            cues.get_cursor()
                .read(cues)
                .filter(|&&c| c == SoundCue::BystanderBonk)
                .count(),
            1
        );
        (
            world.get::<Transform>(entity).unwrap().translation,
            world.get::<Bystander>(entity).unwrap().vel,
            stats.hats_knocked_off,
        )
    }
    assert_eq!(first_tumble(true), first_tumble(false));
}

#[test]
fn the_tour_finishes_in_zone_four_and_endless_starts_another_lap() {
    let finish = config::TOUR_DISTANCE;
    for distance in [finish, finish + 0.5] {
        assert_eq!(GameMode::ResortTour.zone(distance).index, 4);
        assert_eq!(GameMode::ResortTour.lap_progress(distance), 1.0);
        assert_eq!(GameMode::EndlessCarnival.zone(distance).index, 1);
        assert!(GameMode::EndlessCarnival.lap_progress(distance) < 0.001);
    }
}

#[test]
fn seeded_runs_have_the_same_first_frame_from_menu_pause_and_report() {
    fn snapshot(app: &mut App) -> (f32, Vec3, Vec3, Vec3) {
        use bystanders::Bystander;
        use destructibles::GondolaCableCar;
        let world = app.world_mut();
        let skier = world
            .query_filtered::<&Transform, With<Bystander>>()
            .iter(world)
            .min_by(|a, b| crate::impact_order(a.translation, b.translation))
            .unwrap()
            .translation;
        let car = world
            .query_filtered::<&Transform, With<GondolaCableCar>>()
            .iter(world)
            .min_by(|a, b| crate::impact_order(a.translation, b.translation))
            .unwrap()
            .translation;
        (
            world.resource::<GameClock>().elapsed_secs,
            skier,
            car,
            ball(app).pos(),
        )
    }
    let mut app = headless_game(GameMode::ResortTour, 20.0);
    let initial = snapshot(&mut app);
    assert_eq!(initial.0, 0.05);
    for report in [false, true] {
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        if report {
            transition(&mut app, RunCommand::Finish, AppState::Report);
        }
        transition(&mut app, RunCommand::Restart, AppState::Playing);
        assert_eq!(snapshot(&mut app), initial);
    }
}

fn transition(app: &mut App, command: RunCommand, expected: AppState) {
    app.world_mut().send_event(command);
    app.update();
    app.update();
    assert_eq!(state(app), expected);
}

#[test]
fn moving_remnants_freeze_and_expire_with_no_renderer() {
    use destructibles::{Destructible, FlyingRemnant};
    let mut app = headless_game(GameMode::ResortTour, 20.0);
    clear_the_piste(&mut app);
    let start = ball(&mut app).pos();
    let entity = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            WorldEntity { spawn_d: 0.0 },
            test_prop("Fence", 5),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Destructible>(entity).is_none());
    transition(&mut app, RunCommand::Pause, AppState::Paused);
    let previous = app.world().get::<Transform>(entity).unwrap().translation;
    assert_ne!(previous, start);
    for _ in 0..50 {
        app.update();
    }
    assert_eq!(
        app.world().get::<Transform>(entity).unwrap().translation,
        previous
    );
    assert!(app.world().get::<FlyingRemnant>(entity).is_some());
    transition(&mut app, RunCommand::Resume, AppState::Playing);
    for _ in 0..40 {
        app.update();
    }
    assert!(app.world().get_entity(entity).is_err());
    assert_eq!(app.world().resource::<RunStats>().total_lei, 100);
}

fn test_prop(name: &'static str, points: u64) -> destructibles::Destructible {
    destructibles::Destructible {
        name,
        category: ItemCategory::Prop,
        lei_value: 100,
        score_value: points,
        required_tier: 1,
        half_extents: Vec3::ONE,
        material_sfx: SmashSfxKind::Wood,
        mass_gain: 0.01,
        is_finale_palace: false,
    }
}

#[test]
fn simultaneous_hits_ignore_cosmetic_components_and_spawn_order() {
    #[derive(Component)]
    struct Decoration;
    for reversed in [false, true] {
        let mut app = headless_game(GameMode::ResortTour, 60.0);
        clear_the_piste(&mut app);
        let pos = ball(&mut app).pos();
        let mut props = [test_prop("Bench", 100), test_prop("Kiosk", 1000)];
        if reversed {
            props.reverse();
        }
        let mut decorated = None;
        for prop in props {
            let entity = app
                .world_mut()
                .spawn((prop, Transform::from_translation(pos)))
                .id();
            if decorated.is_none() {
                decorated = Some(entity);
            }
        }
        app.world_mut()
            .entity_mut(decorated.unwrap())
            .insert(Decoration);
        app.update();
        assert_eq!(app.world().resource::<RunStats>().score, 1268);
    }
}

#[test]
fn direct_collisions_follow_the_rotation_and_scale_of_the_property() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
    clear_the_piste(&mut app);
    let pos = ball(&mut app).pos();
    let mut long = test_prop("Bus", 100);
    long.half_extents = Vec3::new(0.5, 1.0, 5.0);
    app.world_mut().spawn((
        long,
        Transform::from_translation(pos + Vec3::X * 4.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
    ));
    app.world_mut().spawn((
        test_prop("Spruce", 25),
        Transform::from_translation(pos - Vec3::X * 2.15).with_scale(Vec3::splat(1.5)),
    ));
    app.update();
    let stats = app.world().resource::<RunStats>();
    assert_eq!(stats.total_lei, 200);
    assert_eq!(stats.combo, 2);
}
