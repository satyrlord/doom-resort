mod avalanche;
mod piste;
mod street;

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
fn every_route_has_all_the_outdoor_guests_and_occupied_lodging() {
    use crate::bystanders::{BystanderKind::*, GuestSize::*};
    use crate::world_gen::Model;
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut people = std::collections::HashSet::new();
        let mut lodging = false;
        for d in (0..mode.distance() as u32).step_by(200) {
            ball(&mut app).d = d as f32;
            app.update();
            let world = app.world_mut();
            for model in world.query::<&Model>().iter(world) {
                match *model {
                    Model::Person(kind) => {
                        people.insert(kind);
                    }
                    Model::Host(..) => lodging = true,
                    _ => {}
                }
            }
            if people.len() >= 9 && lodging {
                break;
            }
        }
        for kind in [
            Skier(Big),
            Skier(Small),
            Sledder,
            Bobsledder,
            Cop,
            Walker(Big),
            Walker(Small),
            Onlooker(Big),
            Onlooker(Small),
        ] {
            assert!(people.contains(&kind), "{mode:?} lacks {kind:?}");
        }
        assert!(lodging);
    }
}

#[test]
fn indoor_guests_appear_once_when_their_lodging_is_crushed() {
    use crate::bystanders::{Bystander, BystanderKind::IndoorTourist, GuestSize::*};
    use crate::world_gen::Model;
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let pos = Vec3::new(0.0, 0.0, -5.0);
    let building = app
        .world_mut()
        .spawn((
            Model::CabanaLodge,
            Transform::from_translation(pos),
            WorldEntity { spawn_d: 5.0 },
            destructibles::Destructible {
                name: "Cabana",
                category: ItemCategory::Building,
                lei_value: 10,
                score_value: 10,
                required_tier: 3,
                half_extents: Vec3::new(5.2, 4.2, 4.8),
                material_sfx: SmashSfxKind::Wood,
                mass_gain: 0.2,
                is_town_hall: false,
            },
        ))
        .id();
    app.update();
    assert!(app.world().get_entity(building).is_ok());
    let world = app.world_mut();
    assert_eq!(world.query::<&Bystander>().iter(world).count(), 0);
    ball(&mut app).radius = 3.0;
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.get_entity(building).is_err());
    let kinds = world
        .query::<&Bystander>()
        .iter(world)
        .map(|guest| guest.kind)
        .collect::<Vec<_>>();
    assert_eq!(kinds.len(), 2);
    assert!(kinds.contains(&IndoorTourist(Small)) && kinds.contains(&IndoorTourist(Big)));
    assert_eq!(world.resource::<RunStats>().bystanders_tumbled, 0);
}

#[test]
fn rotated_and_slammed_lodgings_reveal_indoor_guests_downhill_before_tumbling_them() {
    use crate::bystanders::{Bystander, BystanderKind::IndoorTourist};
    use crate::world_gen::Model;
    for yaw_deg in [-80.0_f32, 80.0, 180.0] {
        let mut app = headless_game(GameMode::Direct, 60.0);
        clear_the_piste(&mut app);
        ball(&mut app).speed = 0.0;
        let origin = ball(&mut app).pos();
        let half = Vec3::new(8.8, 8.2, 5.8);
        let pose = Transform::from_xyz(origin.x, origin.y, -11.0)
            .with_rotation(Quat::from_rotation_y(yaw_deg.to_radians()));
        let inverse = pose.compute_affine().inverse();
        let hotel = app
            .world_mut()
            .spawn((
                Model::HotelPanelak,
                pose,
                WorldEntity { spawn_d: 11.0 },
                destructibles::Destructible {
                    name: "Hotel",
                    category: ItemCategory::Building,
                    lei_value: 100,
                    score_value: 100,
                    required_tier: 1,
                    half_extents: half,
                    material_sfx: SmashSfxKind::Concrete,
                    mass_gain: 0.1,
                    is_town_hall: false,
                },
            ))
            .id();
        app.world_mut().send_event(GroundSlamWaveEvent {
            origin,
            max_radius: 18.0,
        });
        app.update();
        assert!(app.world().get_entity(hotel).is_err());
        let world = app.world_mut();
        let guests: Vec<_> = world
            .query::<&Bystander>()
            .iter(world)
            .map(|g| (g.kind, g.base_x, g.d, g.tumbled))
            .collect();
        assert_eq!(guests.len(), 2, "yaw {yaw_deg}");
        for &(kind, base_x, d, tumbled) in &guests {
            assert!(matches!(kind, IndoorTourist(_)));
            assert!(
                !tumbled,
                "slammed lodging tumbled occupant on spawn at yaw {yaw_deg}"
            );
            assert!(
                d > 11.0,
                "occupant spawned uphill at d={d} for yaw {yaw_deg}"
            );
            let local = inverse.transform_point3(Vec3::new(base_x, pose.translation.y, -d));
            assert!(
                local.x.abs() < half.x && local.z.abs() < half.z,
                "{local:?}"
            );
        }
        assert_eq!(world.resource::<RunStats>().bystanders_tumbled, 0);

        // Once exposed, a second shockwave tumbles both revealed indoor tourists.
        app.world_mut().send_event(GroundSlamWaveEvent {
            origin,
            max_radius: 18.0,
        });
        app.update();
        assert_eq!(app.world().resource::<RunStats>().bystanders_tumbled, 2);
    }
}

#[test]
fn ski_school_bonus_applies_only_to_the_seventh_pupil_in_a_run() {
    use bystanders::Bystander;

    let mut app = headless_game(GameMode::Standard, 60.0);
    let world = app.world_mut();
    let pupils: Vec<_> = world
        .query::<(Entity, &Bystander)>()
        .iter(world)
        .filter(|(_, b)| b.ski_school)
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
            is_wave: false,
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

    let mut app = headless_game(GameMode::Extended, 20.0);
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
            let mut app = headless_game(GameMode::Standard, fps);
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

    let mut app = headless_game(GameMode::Extended, 60.0);
    clear_the_piste(&mut app);
    let mut snowball = ball(&mut app);
    snowball.radius = config::MAX_RADIUS;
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
            is_town_hall: false,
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
fn all_maps_run_at_their_target_pace_and_finish_in_town() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 20.0);
        let mut zones = Vec::new();
        let mut celebrated = false;
        for _ in 0..20 * 540 {
            app.update();
            let snowball = ball(&mut app);
            assert!(snowball.pos().is_finite() && snowball.vy.abs() < 60.0);
            let district = mode.district(snowball.d);
            if zones.last() != Some(&district) {
                zones.push(district);
            }
            if state(&app) == AppState::FinaleClimax {
                assert_eq!(ball(&mut app).d, mode.distance());
                celebrated = true;
            }
            if state(&app) == AppState::Report {
                break;
            }
        }
        let stats = app.world().resource::<RunStats>();
        println!(
            "{mode:?}: {:.2} s, {:.1} m diameter, {} pts, town hall {}",
            stats.elapsed_secs, stats.max_diameter_m, stats.score, stats.town_hall_crushed
        );
        assert_eq!(state(&app), AppState::Report);
        assert_eq!(
            zones,
            mode.route().zones.iter().map(|z| z.0).collect::<Vec<_>>()
        );
        assert_eq!(celebrated, stats.town_hall_crushed);
        assert!(stats.score > 0);
        assert_eq!(stats.distance_m, mode.distance());
        assert!((stats.elapsed_secs - f32::from(mode.route().seconds)).abs() < 3.0);
    }
}

#[test]
fn multi_tier_growth_emits_all_crossed_tiers() {
    let mut app = headless_game(GameMode::Extended, 60.0);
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
        let mut app = headless_game(GameMode::Standard, 60.0);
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
            is_wave: false,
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
fn maps_have_fixed_distances_steeper_pacing_and_no_wrap() {
    use routes::District::*;
    for (mode, distance, seconds, districts) in [
        (GameMode::Direct, 2500.0, 120, vec![Summit, Town]),
        (GameMode::Standard, 4000.0, 210, vec![Summit, Village, Town]),
        (
            GameMode::Scenic,
            6000.0,
            330,
            vec![Summit, Village, Boulevard, Town],
        ),
        (
            GameMode::Extended,
            8000.0,
            480,
            vec![Summit, Village, Boulevard, Congress, Town],
        ),
    ] {
        assert_eq!(mode.distance(), distance);
        assert_eq!(mode.route().seconds, seconds);
        assert_eq!(mode.route().zones.len(), districts.len());
        let mut start = 0.0;
        for (i, district) in districts.iter().enumerate() {
            let end = f32::from(mode.route().zones[i].1);
            assert!(end > start);
            assert_eq!(mode.district(start), *district);
            assert_eq!(mode.district(end - 0.1), *district);
            assert!(mode.cruise(end - 0.1) > mode.cruise(start));
            if end < distance {
                assert!(mode.cruise(end) > mode.cruise(end - 0.1));
            }
            start = end;
        }
        let route = mode.route();
        assert_eq!(route.position(0.0), (0.0, 0.0));
        assert_eq!(route.position(distance).1, -749.0);
        let mut time = 0.0;
        for m in 0..distance as usize {
            let d = m as f32;
            assert!(route.position(d + 1.0).1 <= route.position(d).1);
            time += 1.0 / f64::from(mode.cruise(d + 0.5));
        }
        assert!((time - f64::from(seconds)).abs() < 0.01);
        assert_eq!(mode.district(distance + 0.1), Town);
        assert_eq!(mode.progress(distance + 0.1), 1.0);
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
    let mut app = headless_game(GameMode::Standard, 20.0);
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
    let mut app = headless_game(GameMode::Standard, 20.0);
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
        is_town_hall: false,
    }
}

#[test]
fn simultaneous_hits_ignore_cosmetic_components_and_spawn_order() {
    #[derive(Component)]
    struct Decoration;
    for reversed in [false, true] {
        let mut app = headless_game(GameMode::Standard, 60.0);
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
    let mut app = headless_game(GameMode::Standard, 60.0);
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

#[test]
fn editable_content_changes_the_live_population_but_not_the_piste() {
    use crate::{
        bystanders::Bystander,
        content::{MapBook, Season},
        world_gen::Model,
    };
    with_test_dir(|dir| {
        let map = GameMode::Direct;
        let mut data: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/maps/direct.json")).unwrap();
        data[0]["season"] = serde_json::json!("autumn");
        data[0]["hour"] = serde_json::json!(22.0);
        data[0]["trees_per_100m"] = serde_json::json!(0);
        data[0]["sites"] = serde_json::json!([
            {"at": 110, "x":12, "kind":"garage"},
            {"at": 51, "x":-6, "kind":"guests", "count":3}
        ]);
        std::fs::write(dir.join("direct.json"), data.to_string()).unwrap();
        std::fs::write(dir.join("extended.json"), "{broken").unwrap();
        let book = MapBook::load(dir).unwrap();
        assert_eq!(book.zone(map, 0.0).hour, 22.0);
        assert_eq!(book.zone(map, 0.0).season, Season::Autumn);
        assert_eq!(book.zones(GameMode::Extended).len(), 5);
        let mut app = headless_game(map, 30.0);
        let before = app.world().resource::<MountainTerrain>().clone();
        app.insert_resource(book);
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        transition(&mut app, RunCommand::Restart, AppState::Playing);
        let world = app.world_mut();
        let terrain = world.resource::<MountainTerrain>();
        assert_eq!(before.ramps.len(), terrain.ramps.len());
        for d in (0..2500).step_by(5) {
            let d = d as f32;
            assert_eq!(before.center_x(d), terrain.center_x(d));
            assert_eq!(
                before.ground_with_ramps(7.0, d),
                terrain.ground_with_ramps(7.0, d)
            );
        }
        assert_eq!(world.query::<&Bystander>().iter(world).count(), 3);
        let models = world
            .query::<&Model>()
            .iter(world)
            .copied()
            .collect::<Vec<_>>();
        assert!(models.contains(&Model::Garage));
        assert!(!models.contains(&Model::GrandArch));
        assert!(!models.contains(&Model::SpruceSmall));
    });
}

#[test]
fn fixed_ramps_are_supported_and_clear_on_every_map() {
    for map in GameMode::ALL {
        let mut app = headless_game(map, 60.0);
        while app.world().resource::<WorldDirector>().next_d < map.distance() {
            let next = app.world().resource::<WorldDirector>().next_d;
            ball(&mut app).d = next;
            app.update();
        }
        let world = app.world_mut();
        let ramps = world.resource::<MountainTerrain>().ramps.clone();
        let terrain = world.resource::<MountainTerrain>().clone();
        for r in &ramps {
            for x in [r.x - r.half_w, r.x, r.x + r.half_w] {
                for d in [r.d_start, r.d_start + r.length * 0.5, r.d_start + r.length] {
                    assert!(
                        (terrain.height_at(x, d) - r.base_y).abs() < 0.01,
                        "{map:?} at {d}"
                    );
                }
            }
        }
        for (tf, prop) in world
            .query::<(&Transform, &destructibles::Destructible)>()
            .iter(world)
        {
            if prop.category == ItemCategory::Gondola {
                continue;
            }
            let half = prop.half_extents * tf.scale.abs();
            let reach_x =
                (tf.rotation * Vec3::X * half.x).x.abs() + (tf.rotation * Vec3::Z * half.z).x.abs();
            let reach_z =
                (tf.rotation * Vec3::X * half.x).z.abs() + (tf.rotation * Vec3::Z * half.z).z.abs();
            let d = -tf.translation.z;
            for r in &ramps {
                let overlaps_d =
                    d + reach_z > r.d_start - 3.5 && d - reach_z < r.d_start + r.length + 3.5;
                let overlaps_x = (tf.translation.x - r.x).abs() < r.half_w + reach_x;
                assert!(
                    !(overlaps_d && overlaps_x),
                    "{map:?}: {} at ({:.1}, {:.1}) blocks ramp at ({:.1}, {:.1})",
                    prop.name,
                    tf.translation.x,
                    d,
                    r.x,
                    r.d_start
                );
            }
        }
    }
}

#[test]
fn each_map_has_distinct_scenery_and_a_crushable_town() {
    use crate::{routes::District, world_gen::Model::*};
    let mut collections = Vec::new();
    for map in GameMode::ALL {
        let mut app = headless_game(map, 60.0);
        let mut models = std::collections::HashSet::new();
        let mut town = std::collections::HashSet::new();
        let mut halls = std::collections::HashSet::new();
        let mut entered = false;
        for distance in (0..map.distance() as usize).step_by(150) {
            ball(&mut app).d = distance as f32;
            app.update();
            let world = app.world_mut();
            for (id, m, entity, prop) in world
                .query::<(
                    Entity,
                    &world_gen::Model,
                    &WorldEntity,
                    &destructibles::Destructible,
                )>()
                .iter(world)
            {
                models.insert(*m);
                assert!(entity.spawn_d < map.distance());
                if map.district(entity.spawn_d) == District::Town {
                    town.insert(*m);
                    assert!(prop.required_tier <= 5);
                    if prop.is_town_hall {
                        halls.insert(id);
                    }
                }
            }
            if map.district(distance as f32) == District::Town {
                entered = true;
            }
        }
        assert!(entered);
        assert_eq!(halls.len(), 1);
        for m in [
            Garden, AppleTree, Garage, Cottage, Villa, DaciaRed, TownHall,
        ] {
            assert!(town.contains(&m), "{map:?} lacks {m:?}");
        }
        collections.push(models);
    }
    for (i, set) in collections.iter().enumerate() {
        assert!(
            set.iter().any(|m| collections
                .iter()
                .enumerate()
                .all(|(j, other)| i == j || !other.contains(m))),
            "no signature asset on map {i}"
        );
    }
}

#[test]
fn host_names_depend_on_the_run_seed_and_crushing_hosts_reveals_indoor_guests() {
    use crate::bystanders::{Bystander, BystanderKind::IndoorTourist};
    use crate::hosts::{HostKind, HostSign};
    use crate::world_gen::Model;

    let collect_hotels = |seed: u32| {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            SimulationPlugin { seed: Some(seed) },
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )));
        app.update();
        app.world_mut()
            .send_event(RunCommand::Start(GameMode::Standard));
        app.update();
        app.update();
        let mut seen = Vec::new();
        for d in (0..GameMode::Standard.distance() as u32).step_by(200) {
            ball(&mut app).d = d as f32;
            app.update();
            let world = app.world_mut();
            let mut entries: Vec<_> = world
                .query::<(&HostSign, &destructibles::Destructible, &Transform)>()
                .iter(world)
                .filter(|(sign, _, _)| sign.kind == HostKind::Hotel)
                .map(|(sign, prop, tf)| {
                    assert_eq!(sign.name, prop.name);
                    (-tf.translation.z, sign.name)
                })
                .collect();
            entries.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, name) in entries {
                if !seen.contains(&name) {
                    seen.push(name);
                }
            }
        }
        seen
    };
    let first = collect_hotels(1984);
    let second = collect_hotels(1985);
    assert!(first.len() >= 4);
    assert_ne!(first, second);

    for (kind, expected_lei) in [(HostKind::Hotel, 75_000), (HostKind::Motel, 55_000)] {
        let mut app = headless_game(GameMode::Direct, 60.0);
        clear_the_piste(&mut app);
        ball(&mut app).radius = 5.0;
        let pos = ball(&mut app).pos() - Vec3::Z * 4.0;
        app.world_mut().spawn((
            Model::Host(kind, 2),
            Transform::from_translation(pos),
            WorldEntity { spawn_d: -pos.z },
            kind.property(2, "Test Host"),
        ));
        app.update();
        let world = app.world_mut();
        let guests: Vec<_> = world
            .query::<&Bystander>()
            .iter(world)
            .map(|guest| (guest.kind, guest.lei_value))
            .collect();
        assert_eq!(guests.len(), 2);
        assert!(
            guests
                .iter()
                .all(|(g, lei)| matches!(g, IndoorTourist(_)) && *lei == expected_lei)
        );
    }
}
