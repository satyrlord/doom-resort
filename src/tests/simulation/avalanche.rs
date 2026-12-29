use super::*;
use crate::{
    bystanders::{Bystander, BystanderKind, GuestSize},
    destructibles::Destructible,
};

fn trigger(app: &mut App) {
    app.world_mut()
        .resource_mut::<DriveInput>()
        .avalanche_pressed = true;
    app.update();
    app.world_mut()
        .resource_mut::<DriveInput>()
        .avalanche_pressed = false;
}

#[test]
fn four_seconds_of_play_then_500_metres_of_recovery_and_500_of_recharge() {
    for fps in [20, 30, 60, 120, 144] {
        let mut app = headless_game(GameMode::Direct, f64::from(fps));
        clear_the_piste(&mut app);
        let start = ball(&mut app).radius;
        assert!(ball(&mut app).avalanche_ready());
        trigger(&mut app);
        for _ in 1..fps {
            app.update();
        }
        let player = ball(&mut app);
        assert!((player.radius - start * 0.6).abs() < 1e-6);
        assert_eq!(player.effective_tier(), 5);
        assert!(!player.avalanche_ready());
        assert_eq!(app.world().resource::<GameSession>().last_tier, 1);
        for frame in fps..(4 * fps) {
            assert!(
                ball(&mut app).avalanche().is_some(),
                "{fps} fps, frame {frame}"
            );
            if frame == 2 * fps {
                trigger(&mut app);
            } else {
                app.update();
            }
        }
        let mut player = ball(&mut app);
        assert!((player.radius - start * 0.6).abs() < 1e-6);
        assert!(player.avalanche().is_none());
        assert_eq!(player.effective_tier(), 1);
        let end = player.d;
        player.d = end + 250.0;
        assert!((player.recovery_metres().unwrap() - 250.0).abs() < 0.001);
        trigger(&mut app);
        assert!(ball(&mut app).avalanche().is_none());
        assert!((ball(&mut app).radius / start - 0.8).abs() < 0.001);
        ball(&mut app).d = end + 500.0;
        trigger(&mut app);
        assert_eq!(ball(&mut app).radius, start, "{fps} fps");
        assert!(ball(&mut app).recovery_metres().is_none());
        assert!(!ball(&mut app).avalanche_ready());
        ball(&mut app).d = end + 750.0;
        assert!((ball(&mut app).recharge_metres() - 250.0).abs() < 0.001);
        trigger(&mut app);
        assert!(ball(&mut app).avalanche().is_none());
        assert!(ball(&mut app).radius > start);
        ball(&mut app).d = end + 1000.0;
        assert!(ball(&mut app).avalanche_ready());
        trigger(&mut app);
        assert!(ball(&mut app).avalanche().is_some());
    }
}

#[test]
fn a_wave_steers_into_a_rotated_bus_and_misses_the_parallel_one() {
    let mut app = headless_game(GameMode::Extended, 60.0);
    clear_the_piste(&mut app);
    trigger(&mut app);
    for _ in 1..30 {
        app.update();
    }
    let player = ball(&mut app);
    let center = player.pos();
    let reach = player.avalanche().unwrap().reach();
    let mut place = |x: f32, yaw: f32| {
        let target = Destructible {
            required_tier: 5,
            half_extents: Vec3::new(1.0, 0.8, 5.0),
            ..test_prop("Bus", 100)
        };
        let pose = Transform::from_translation(center + Vec3::X * x - Vec3::Z * 2.0)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::splat(1.5));
        app.world_mut().spawn((target, pose)).id()
    };
    let close = place(reach + 5.5, std::f32::consts::FRAC_PI_2);
    let parallel = place(-reach - 5.5, 0.0);
    app.update();
    assert!(app.world().get::<Destructible>(close).is_none());
    assert!(app.world().get::<Destructible>(parallel).is_some());
    app.world_mut().resource_mut::<DriveInput>().steer = -1.0;
    for _ in 0..38 {
        app.update();
    }
    assert!(ball(&mut app).x < center.x - 4.0);
    assert!(app.world().get::<Destructible>(parallel).is_none());
    let stats = app.world().resource::<RunStats>();
    assert_eq!((stats.combo, stats.score, stats.total_lei), (2, 224, 200));
}

#[test]
fn simultaneous_slam_ram_and_avalanche_pay_once_and_never_grant_permanent_growth() {
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let mut player = ball(&mut app);
    player.radius = 1.6;
    player.grounded = false;
    player.slamming = true;
    player.vy = -34.0;
    let pos = player.pos();
    let building = Destructible {
        required_tier: 5,
        mass_gain: 0.6,
        category: ItemCategory::Building,
        ..test_prop("Hotel", 100)
    };
    app.world_mut()
        .spawn((building, Transform::from_translation(pos)));
    for (x, size) in [(0.0, GuestSize::Big), (5.0, GuestSize::Small)] {
        let guest = Bystander::new(BystanderKind::Onlooker(size), x, -pos.z, 0.0, 125);
        app.world_mut()
            .spawn((guest, Transform::from_translation(pos + Vec3::X * x)));
    }
    app.world_mut().resource_mut::<DriveInput>().ram = 1.0;
    trigger(&mut app);
    assert!(ball(&mut app).just_landed);
    assert_eq!(ball(&mut app).bounce_cooldown, 0.0);
    for _ in 1..240 {
        app.update();
    }
    let stats = app.world().resource::<RunStats>();
    // Property, then big onlooker, then the small onlooker at double the rounded award.
    assert_eq!(stats.score, 108 + 209 + 223 * 2);
    assert_eq!(
        (stats.bystanders_tumbled, stats.combo, stats.total_lei),
        (2, 3, 350)
    );
    assert_eq!(stats.max_diameter_m, 3.2);
    assert!((ball(&mut app).radius - 0.96).abs() < 1e-6);
}

#[test]
fn oversized_targets_still_bounce_the_ball_without_an_avalanche() {
    let mut app = headless_game(GameMode::Scenic, 60.0);
    clear_the_piste(&mut app);
    let mut player = ball(&mut app);
    player.radius = 2.0;
    let pos = player.pos();
    let solid = Destructible {
        required_tier: 5,
        ..test_prop("Landmark", 100)
    };
    let target = app
        .world_mut()
        .spawn((solid, Transform::from_translation(pos)))
        .id();
    app.update();
    let player = ball(&mut app);
    let reduced = player.radius;
    assert!((reduced - 1.88).abs() < 0.001 && player.bounce_cooldown > 0.0);
    assert!(app.world().get::<Destructible>(target).is_some());
    assert_eq!(app.world().resource::<RunStats>().score, 0);
    trigger(&mut app);
    assert!(app.world().get::<Destructible>(target).is_none());
    assert_eq!(ball(&mut app).full_radius(), reduced);
}

#[test]
fn a_paused_wave_can_resume_finish_or_restart_on_every_map() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 30.0);
        clear_the_piste(&mut app);
        let initial = ball(&mut app).radius;
        ball(&mut app).radius = 3.45;
        trigger(&mut app);
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        let frozen = ball(&mut app).avalanche().unwrap();
        for _ in 0..180 {
            app.update();
        }
        assert_eq!(ball(&mut app).avalanche(), Some(frozen));
        transition(&mut app, RunCommand::Resume, AppState::Playing);
        assert!(ball(&mut app).avalanche().unwrap().remaining() < frozen.remaining());
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        transition(&mut app, RunCommand::Finish, AppState::Report);
        assert_eq!(ball(&mut app).radius, 3.45);
        assert!(ball(&mut app).avalanche().is_none());
        transition(&mut app, RunCommand::Restart, AppState::Playing);
        assert_eq!(ball(&mut app).radius, initial);
        assert!(ball(&mut app).avalanche_ready());
        trigger(&mut app);
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        transition(&mut app, RunCommand::Restart, AppState::Playing);
        assert_eq!(ball(&mut app).radius, initial);
        assert!(ball(&mut app).avalanche_ready());
    }
}

#[test]
fn the_wave_can_crush_town_hall_at_tier_one_and_ends_on_the_line() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 30.0);
        let terrain = app.world().resource::<MountainTerrain>();
        let d = mode.distance() - 64.0;
        let x = terrain.center_x(d);
        let y = terrain.height_at(x, d);
        ball(&mut app).stage(mode, x, y, d, 0.95);
        trigger(&mut app);
        for _ in 0..90 {
            if ball(&mut app).d >= mode.distance() {
                break;
            }
            assert!(ball(&mut app).avalanche().is_some());
            app.update();
        }
        assert_eq!(ball(&mut app).radius, 0.95);
        assert!(ball(&mut app).avalanche().is_none());
        app.update();
        assert_eq!(state(&app), AppState::FinaleClimax, "{mode:?}");
        let stats = app.world().resource::<RunStats>();
        assert!(stats.town_hall_crushed && stats.score >= 15_000);
        assert_eq!(stats.itemized["Primăria"].0, 1);
        assert!(stats.max_diameter_m < 2.0);
    }
}

#[test]
fn recovery_preserves_ordinary_bounce_losses_and_cannot_turn_a_bounce_into_growth() {
    for original in [0.95, 1.2, 2.5, 6.2] {
        let mut app = headless_game(GameMode::Scenic, 20.0);
        clear_the_piste(&mut app);
        ball(&mut app).radius = original;
        trigger(&mut app);
        for _ in 1..80 {
            app.update();
        }
        let mut player = ball(&mut app);
        let end = player.d;
        let small = player.radius;
        player.apply_oversize_bounce(1.0);
        let loss = small - player.radius;
        assert!(loss >= 0.0);
        if small > 0.95 {
            assert!((loss - small * 0.06).abs() < 1e-6);
        } else {
            assert_eq!(loss, 0.0);
        }
        player.collect_snow(2.0);
        assert_eq!(player.radius, small - loss);
        transition(&mut app, RunCommand::Pause, AppState::Paused);
        let frozen = ball(&mut app).radius;
        trigger(&mut app);
        assert_eq!(ball(&mut app).radius, frozen);
        transition(&mut app, RunCommand::Resume, AppState::Playing);
        ball(&mut app).d = end + 500.0;
        app.update();
        assert_eq!(ball(&mut app).radius, original - loss);
        assert!(!ball(&mut app).avalanche_ready());
    }
}

#[test]
fn a_slam_outside_the_crest_does_not_inherit_its_tier() {
    use destructibles::Arch;
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let mut player = ball(&mut app);
    player.grounded = false;
    player.slamming = true;
    player.vy = -34.0;
    let pos = player.pos();
    let arch = Destructible {
        required_tier: 4,
        half_extents: Arch::HALF_EXTENTS,
        ..test_prop("Arch", 100)
    };
    let target = app
        .world_mut()
        .spawn((
            arch,
            Arch,
            Transform::from_translation(pos - Vec3::Z * 20.0),
        ))
        .id();
    trigger(&mut app);
    assert!(ball(&mut app).just_landed);
    assert!(app.world().get::<Destructible>(target).is_some());
    assert_eq!(app.world().resource::<RunStats>().score, 0);
    for _ in 0..60 {
        app.update();
    }
    assert!(app.world().get::<Destructible>(target).is_none());
    assert_eq!(app.world().resource::<RunStats>().score, 108);
}

#[test]
fn rapid_presses_cannot_chain_waves_or_skip_recovery_on_direct() {
    let mut app = headless_game(GameMode::Direct, 20.0);
    clear_the_piste(&mut app);
    let mut activations = Vec::new();
    for _ in 0..3200 {
        if state(&app) != AppState::Playing {
            break;
        }
        let active = ball(&mut app).avalanche().is_some();
        let d = ball(&mut app).d;
        trigger(&mut app);
        if !active && ball(&mut app).avalanche().is_some() {
            activations.push(d);
        }
    }
    assert_eq!(activations.len(), 3);
    assert!(
        activations
            .windows(2)
            .all(|pair| pair[1] - pair[0] > 1000.0)
    );
    assert_eq!(state(&app), AppState::Report);
    assert!(ball(&mut app).avalanche().is_none());
    assert!(ball(&mut app).recovery_metres().is_none());
}

#[test]
fn the_recovered_radius_applies_to_contacts_on_the_threshold_frame() {
    let mut app = headless_game(GameMode::Direct, 20.0);
    clear_the_piste(&mut app);
    ball(&mut app).radius = 2.0;
    trigger(&mut app);
    for _ in 1..80 {
        app.update();
    }
    // A 2 m ball recovers tier 2 after 281.25 m. Move one step short of it.
    let mut player = ball(&mut app);
    player.d += 280.0;
    player.speed = 20.0;
    app.update();
    let player = ball(&mut app);
    assert!((1.649..1.65).contains(&player.radius));
    let pose = Transform::from_translation(player.pos() - Vec3::Z);
    let target = app
        .world_mut()
        .spawn((
            pose,
            Destructible {
                required_tier: 2,
                ..test_prop("Dacia", 340)
            },
        ))
        .id();
    app.update();
    let player = ball(&mut app);
    assert_eq!(player.bounce_cooldown, 0.0);
    assert!(player.radius > 1.65);
    assert!(app.world().get::<Destructible>(target).is_none());
}

#[test]
fn ground_waves_and_slams_leave_overhead_gondolas_untouched_until_direct_contact() {
    use destructibles::GondolaCableCar;
    let mut app = headless_game(GameMode::Standard, 60.0);
    let terrain = app.world().resource::<MountainTerrain>();
    let lift_d = 230.0;
    let x = terrain.center_x(lift_d);
    let y = terrain.height_at(x, lift_d);
    ball(&mut app).stage(GameMode::Standard, x, y, lift_d - 4.0, 2.0);
    app.update();
    let cabins = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, (With<GondolaCableCar>, With<Destructible>)>()
            .iter(world)
            .count()
    };
    let before = cabins(&mut app);
    assert_eq!(before, 3);
    // Ground slam under the cable must not crush the hanging cabins overhead.
    let mut player = ball(&mut app);
    player.grounded = false;
    player.slamming = true;
    player.vy = -34.0;
    app.update();
    assert!(ball(&mut app).just_landed);
    assert_eq!(cabins(&mut app), before);
    // Releasing an avalanche on the snow under the lift also leaves cabins intact.
    trigger(&mut app);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(cabins(&mut app), before);
    // Direct airborne contact at cabin height still crushes the gondola.
    let cabin_pos = {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, (With<GondolaCableCar>, With<Destructible>)>()
            .iter(world)
            .next()
            .unwrap()
            .translation
    };
    let mut player = ball(&mut app);
    player.grounded = false;
    player.x = cabin_pos.x;
    player.y = cabin_pos.y;
    player.d = -cabin_pos.z;
    app.update();
    assert_eq!(cabins(&mut app), before - 1);
}

#[test]
fn finishing_a_paused_avalanche_against_a_sloped_bank_seats_the_ball_on_the_snow() {
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let d = 471.0;
    let radius = config::MAX_RADIUS;
    let terrain = app.world().resource::<MountainTerrain>();
    let wall_x = terrain.center_x(d) - (config::PISTE_HALF_WIDTH - radius);
    let ground = terrain.height_at(wall_x, d);
    ball(&mut app).stage(GameMode::Direct, wall_x, ground, d, radius);
    trigger(&mut app);
    for _ in 1..20 {
        app.update();
    }
    // Slide the shrunken ball right up to the wall beside the terrace feather slope.
    let (small, at) = {
        let player = ball(&mut app);
        (player.radius, player.d)
    };
    assert!(small < radius);
    let terrain = app.world().resource::<MountainTerrain>();
    let edge_x = terrain.center_x(at) - (config::PISTE_HALF_WIDTH - small);
    let edge_y = terrain.height_at(edge_x, at);
    let mut player = ball(&mut app);
    player.x = edge_x;
    player.y = edge_y + small * 0.94;
    transition(&mut app, RunCommand::Pause, AppState::Paused);
    transition(&mut app, RunCommand::Finish, AppState::Report);
    let player = ball(&mut app);
    let (x, y, d, r) = (player.x, player.y, player.d, player.radius);
    let terrain = app.world().resource::<MountainTerrain>();
    assert_eq!(r, radius);
    assert!((x - terrain.center_x(d)).abs() + r <= config::PISTE_HALF_WIDTH + 0.0001);
    let expected_y = terrain.ground_with_ramps(x, d).0 + r * 0.94;
    assert!(
        (y - expected_y).abs() < 1e-4,
        "y={y}, expected={expected_y}"
    );
}
