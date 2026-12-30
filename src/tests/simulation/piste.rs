use super::*;
use destructibles::Destructible;
use world_gen::Model;

#[test]
fn each_route_has_a_level_cabana_with_a_clear_dining_room() {
    use crate::content::{Kind, MapBook};
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let lodge = app
            .world()
            .resource::<MapBook>()
            .zones(mode)
            .iter()
            .flat_map(|z| &z.sites)
            .find(|s| s.kind == Kind::Object(Model::CabanaLodge))
            .unwrap()
            .clone();
        let at = f32::from(lodge.at);
        for seed in [31, 1984, 1985, 1986, 1987, 1988, 1989] {
            app.insert_resource(RunSeed(Some(seed)));
            transition(&mut app, RunCommand::Pause, AppState::Paused);
            transition(&mut app, RunCommand::Restart, AppState::Playing);
            ball(&mut app).d = at - 90.0;
            app.update();
            let world = app.world_mut();
            let mut props = world.query::<(&Model, &Transform, &Destructible)>();
            let (_, tf, cabin) = props
                .iter(world)
                .find(|(model, tf, _)| **model == Model::CabanaLodge && -tf.translation.z == at)
                .unwrap();
            assert_eq!(cabin.required_tier, 3);
            let terrain = world.resource::<MountainTerrain>();
            for x in [-5.2, 5.2] {
                for z in [-4.5, 4.5] {
                    let p = tf.transform_point(Vec3::new(x, 0.0, z));
                    assert!((terrain.height_at(p.x, -p.z) - p.y).abs() < 0.01);
                }
            }
            let local = tf.compute_affine().inverse();
            for (model, pose, _) in props.iter(world) {
                if let Some((r, _)) = model.canopy() {
                    let p = local.transform_point3(pose.translation);
                    let radius = r * pose.scale.x;
                    assert!(
                        p.x.abs() > 5.2 + radius || p.z.abs() > 4.5 + radius,
                        "{mode:?} seed {seed}: {model:?} inside lodge at {p:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_whole_ball_stays_inside_both_walls_and_can_steer_away_immediately() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 30.0);
        clear_the_piste(&mut app);
        for side in [-1.0, 1.0] {
            for radius in [config::START_RADIUS, config::MAX_RADIUS] {
                let terrain = app.world().resource::<MountainTerrain>();
                let d = 230.0;
                let x = terrain.center_x(d) + side * (config::PISTE_HALF_WIDTH - radius);
                let y = terrain.height_at(x, d);
                ball(&mut app).stage(mode, x, y, d, radius);
                for frame in 0..180 {
                    *app.world_mut().resource_mut::<DriveInput>() = DriveInput {
                        steer: side,
                        brake: 1.0,
                        scoop_held: true,
                        hop_pressed: frame == 3 || frame == 12,
                        avalanche_pressed: frame == 36,
                        ..default()
                    };
                    app.update();
                    let player = ball(&mut app);
                    let (x, d, r) = (player.x, player.d, player.radius);
                    assert_eq!(player.bounce_cooldown, 0.0);
                    assert!(player.speed >= config::BRAKE_MIN_SPEED);
                    let center = app.world().resource::<MountainTerrain>().center_x(d);
                    assert!(
                        (x - center).abs() + r <= config::PISTE_HALF_WIDTH + 0.0001,
                        "{mode:?} at {d}"
                    );
                }
                let start = ball(&mut app).d;
                app.world_mut().resource_mut::<DriveInput>().steer = -side;
                app.update();
                let player = ball(&mut app);
                assert!(player.vx * side < 0.0 && player.d > start);
                assert!(player.recovery_metres().is_some());
            }
        }
    }
}

#[test]
fn every_streamed_tree_with_a_collision_shape_is_on_the_piste() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut found = false;
        for d in (0..mode.distance() as u32).step_by(125) {
            ball(&mut app).d = d as f32;
            app.update();
            let world = app.world_mut();
            let mut props = world.query::<(&Transform, &Destructible)>();
            let terrain = world.resource::<MountainTerrain>();
            for (tf, prop) in props.iter(world) {
                if prop.category != ItemCategory::Nature {
                    continue;
                }
                let pos = tf.translation;
                assert!(
                    (pos.x - terrain.center_x(-pos.z)).abs() <= config::PISTE_HALF_WIDTH + 0.0001
                );
                assert_eq!(prop.score_value, 10);
                assert_eq!(prop.mass_gain, 0.0);
                assert!(prop.lei_value < 16_000);
                found = true;
            }
        }
        assert!(found, "No playable trees on {mode:?}");
    }
}

fn tree_contact(crush: bool, wave: bool) -> (u64, u64, u32, f32, f32, f32) {
    let mut app = headless_game(GameMode::Extended, 30.0);
    let world = app.world_mut();
    let (id, model) = world
        .query::<(Entity, &Model, &Destructible)>()
        .iter(world)
        .find_map(|(id, model, prop)| {
            (prop.category == ItemCategory::Nature).then_some((id, *model))
        })
        .unwrap();
    let tree = world.entity_mut(id).take::<Destructible>().unwrap();
    clear_the_piste(&mut app);
    let mut player = ball(&mut app);
    player.radius = 3.2;
    player.ram_stamina = 0.5;
    let pos = player.pos();
    if crush {
        app.world_mut()
            .spawn((model, tree, Transform::from_translation(pos)));
    }
    let mut stats = app.world_mut().resource_mut::<RunStats>();
    for _ in 0..25 {
        stats.record_property("Fence", 18_000, 95);
    }
    stats.combo_timer = 0.2;
    app.world_mut()
        .resource_mut::<DriveInput>()
        .avalanche_pressed = wave;
    app.update();
    let stats = app.world().resource::<RunStats>();
    let (score, damage, combo, left) =
        (stats.score, stats.total_lei, stats.combo, stats.combo_timer);
    let player = ball(&mut app);
    (
        score,
        damage,
        combo,
        left,
        player.radius,
        player.ram_stamina,
    )
}

#[test]
fn trees_pay_once_without_refreshing_the_combo_or_refilling_ram() {
    for wave in [false, true] {
        let (points, lei, combo, left, radius, ram) = tree_contact(false, wave);
        let (score, damage, hits, time, size, stamina) = tree_contact(true, wave);
        assert_eq!(score - points, 10);
        assert!(matches!(damage - lei, 2000 | 4000));
        assert_eq!((hits, time, size, stamina), (combo, left, radius, ram));
    }
}

#[test]
fn both_posts_of_each_billboard_reach_the_snow() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut signs = std::collections::HashSet::new();
        for d in (0..mode.distance() as u32).step_by(175) {
            ball(&mut app).d = d as f32;
            app.update();
            let world = app.world_mut();
            let mut query = world.query_filtered::<(&Model, &Transform), With<Destructible>>();
            let terrain = world.resource::<MountainTerrain>();
            for (&model, pose) in query.iter(world) {
                if !model.is_billboard() || !signs.insert(model) {
                    continue;
                }
                for x in [-2.64, -2.36, 2.36, 2.64] {
                    for z in [-0.14, 0.14] {
                        let foot = pose.transform_point(Vec3::new(x, 0.0, z));
                        let depth = terrain.height_at(foot.x, -foot.z) - foot.y;
                        assert!((0.0..1.55).contains(&depth), "{mode:?} {model:?}: {depth}");
                    }
                }
            }
        }
        assert!(!signs.is_empty());
    }
}

#[test]
fn the_approach_to_each_sign_is_clear_of_firs_and_spruces() {
    // Seed 31 put a spruce through the Extended welcome board. Seed 1984
    // exposed a fixed fir hiding Standard's first sign on the approach.
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        for seed in [31, 1984] {
            app.insert_resource(RunSeed(Some(seed)));
            transition(&mut app, RunCommand::Pause, AppState::Paused);
            transition(&mut app, RunCommand::Restart, AppState::Playing);
            for d in (0..mode.distance() as u32).step_by(175) {
                ball(&mut app).d = d as f32;
                app.update();
                check_sign_clearance(app.world_mut(), mode, seed);
            }
        }
    }
}

fn check_sign_clearance(world: &mut World, mode: GameMode, seed: u32) {
    let mut models = world.query::<(&Model, &Transform)>();
    let mut signs = world.query_filtered::<(&Model, &Transform), With<Destructible>>();
    for (_, sign) in signs.iter(world).filter(|(m, _)| m.is_billboard()) {
        let local = sign.compute_affine().inverse();
        for (model, pose) in models.iter(world) {
            let Some((width, _)) = model.canopy() else {
                continue;
            };
            let r = width * pose.scale.x;
            let p = local.transform_point3(pose.translation);
            assert!(
                p.x.abs() >= 3.5 + r || !(-r - 0.5..=22.0 + r).contains(&p.z),
                "{mode:?} seed {seed}: {model:?} blocks sign at {p:?}"
            );
        }
    }
}

#[test]
fn random_verge_trees_stay_clear_of_ramps_across_seeds() {
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        for seed in 1..=24 {
            app.insert_resource(RunSeed(Some(seed)));
            transition(&mut app, RunCommand::Pause, AppState::Paused);
            transition(&mut app, RunCommand::Restart, AppState::Playing);
            for d in (0..mode.distance() as u32).step_by(200) {
                ball(&mut app).d = d as f32;
                app.update();
                let world = app.world_mut();
                let ramps = world.resource::<MountainTerrain>().ramps.clone();
                for (tf, prop) in world.query::<(&Transform, &Destructible)>().iter(world) {
                    if prop.category != ItemCategory::Nature {
                        continue;
                    }
                    let half = prop.half_extents * tf.scale.abs();
                    let rx = (tf.rotation * Vec3::X * half.x).x.abs()
                        + (tf.rotation * Vec3::Z * half.z).x.abs();
                    let rz = (tf.rotation * Vec3::X * half.x).z.abs()
                        + (tf.rotation * Vec3::Z * half.z).z.abs();
                    let at = -tf.translation.z;
                    for r in &ramps {
                        let overlaps_d =
                            at + rz > r.d_start - 3.5 && at - rz < r.d_start + r.length + 3.5;
                        let overlaps_x = (tf.translation.x - r.x).abs() < r.half_w + rx;
                        assert!(
                            !(overlaps_d && overlaps_x),
                            "{mode:?} seed {seed}: {} overlaps ramp at {}",
                            prop.name,
                            r.d_start
                        );
                    }
                }
            }
        }
    }
}
