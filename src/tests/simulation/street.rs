use super::*;
use bystanders::{Bystander, BystanderKind, GuestSize};
use content::{Kind, MapBook};
use destructibles::Destructible;
use world_gen::Model;

#[test]
fn the_passengers_wait_beside_a_shelter_and_a_bus_on_every_route() {
    let maps = MapBook::default();
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut stops = 0;
        for zone in maps.zones(mode) {
            for queue in zone.sites.iter().filter(|s| s.kind == Kind::BusQueue) {
                let at = f32::from(queue.at);
                ball(&mut app).d = at - 70.0;
                app.update();
                let world = app.world_mut();
                let mut people = world.query::<&Bystander>();
                let mut props = world.query::<(&Model, &Transform, &Destructible)>();
                let terrain = world.resource::<MountainTerrain>();
                for target in [Model::IkarusBus, Model::Shelter] {
                    assert!(
                        props.iter(world).any(|(model, tf, _)| {
                            let d = -tf.translation.z;
                            let lane = tf.translation.x - terrain.center_x(d);
                            *model == target
                                && (d - at).abs() <= 15.0
                                && (lane - f32::from(queue.x)).abs() < 5.0
                        }),
                        "{mode:?} at {at} lacks {target:?}"
                    );
                }
                let mut small = 0;
                let mut total = 0;
                for person in people.iter(world) {
                    let lane = person.base_x - terrain.center_x(person.d);
                    if (person.d - at).abs() > 5.6 || (lane - f32::from(queue.x)).abs() > 1.0 {
                        continue;
                    }
                    assert!(matches!(person.kind, BystanderKind::Onlooker(_)));
                    assert!((0.0..std::f32::consts::TAU).contains(&person.phase));
                    assert!(person.phase.sin() * lane < 0.0);
                    total += 1;
                    small += u8::from(person.kind == BystanderKind::Onlooker(GuestSize::Small));
                    let center = Vec3::new(person.base_x, 0.0, -person.d);
                    for (model, tf, prop) in props.iter(world) {
                        let local = tf.compute_affine().inverse().transform_point3(center);
                        let gap = (local.xz().abs() - prop.half_extents.xz()).max(Vec2::ZERO);
                        assert!(
                            gap.length() > person.kind.contact_radius() + person.weave_amp,
                            "{mode:?} at {at} inside {model:?}"
                        );
                    }
                }
                assert_eq!(total, queue.count, "{mode:?} at {at}");
                assert!(small > 0 && small < total);
                stops += 1;
            }
        }
        assert!(stops > 0);
    }
}

#[test]
fn the_boulevard_run_scores_each_stop_fixture_once_with_or_without_a_wave() {
    for wave in [false, true] {
        let mut app = headless_game(GameMode::Extended, 60.0);
        let terrain = app.world().resource::<MountainTerrain>();
        let x = terrain.center_x(3440.0) - 9.0;
        let y = terrain.height_at(x, 3440.0);
        ball(&mut app).stage(GameMode::Extended, x, y, 3440.0, 4.1);
        for f in 0..340 {
            app.world_mut()
                .resource_mut::<DriveInput>()
                .avalanche_pressed = wave && f == 65;
            app.update();
        }
        let stats = app.world().resource::<RunStats>();
        for name in [
            "Newsstand",
            "Public Telephone",
            "Bus Shelter",
            "Ikarus-260 Ski Bus",
        ] {
            assert_eq!(
                stats.itemized.get(name).map(|p| p.0),
                Some(1),
                "{name} wave={wave}"
            );
        }
        assert!(stats.bystanders_tumbled >= 8);
        assert_eq!(
            stats.total_lei,
            stats.itemized.values().map(|(_, lei)| lei).sum::<u64>()
        );
    }
}

#[test]
fn every_phone_booth_seats_all_four_corners_in_the_snow() {
    let maps = MapBook::default();
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut booths = 0;
        for site in maps
            .zones(mode)
            .iter()
            .flat_map(|z| &z.sites)
            .filter(|s| s.kind == Kind::Object(Model::PhoneBooth))
        {
            let at = f32::from(site.at);
            ball(&mut app).d = at - 70.0;
            app.update();
            let world = app.world_mut();
            let tf = *world
                .query::<(&Model, &Transform)>()
                .iter(world)
                .find(|(m, tf)| **m == Model::PhoneBooth && (-tf.translation.z - at).abs() < 0.1)
                .unwrap()
                .1;
            let terrain = world.resource::<MountainTerrain>();
            for lx in [-0.82, 0.82] {
                for lz in [-0.78, 0.78] {
                    let corner = tf.transform_point(Vec3::new(lx, 0.0, lz));
                    assert!(
                        corner.y <= terrain.height_at(corner.x, -corner.z),
                        "{mode:?} booth at {at} m floats at {corner:?}"
                    );
                }
            }
            booths += 1;
        }
        assert!(booths > 0);
    }
}

#[test]
fn every_ski_bus_opens_its_doors_to_the_kerb_and_street_fixtures_face_the_road() {
    let maps = MapBook::default();
    for mode in GameMode::ALL {
        let mut app = headless_game(mode, 60.0);
        let mut buses = 0;
        let mut fixtures = 0;
        for site in maps.zones(mode).iter().flat_map(|z| &z.sites) {
            let Kind::Object(target) = site.kind else {
                continue;
            };
            if !matches!(
                target,
                Model::IkarusBus | Model::Newsstand | Model::PhoneBooth | Model::Shelter
            ) {
                continue;
            }
            let at = f32::from(site.at);
            ball(&mut app).d = at - 70.0;
            app.update();
            let world = app.world_mut();
            let tf = *world
                .query::<(&Model, &Transform)>()
                .iter(world)
                .find(|(m, tf)| **m == target && (-tf.translation.z - at).abs() < 0.1)
                .unwrap()
                .1;
            let lane = f32::from(site.x);
            if target == Model::IkarusBus {
                let doors = tf.rotation * -Vec3::X;
                assert!(
                    doors.x * lane > 0.0,
                    "{mode:?} bus at {at} m opens doors into traffic ({doors:?}, x={lane})"
                );
                buses += 1;
            } else {
                let front = tf.rotation * Vec3::Z;
                assert!(
                    front.z > 0.0 && front.x * lane < 0.0,
                    "{mode:?} {target:?} at {at} m faces away from road ({front:?}, x={lane})"
                );
                fixtures += 1;
            }
        }
        assert!(buses > 0 && fixtures > 0);
    }
}
