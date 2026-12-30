use super::*;

#[test]
fn loading_prepares_the_wave_without_triggering_an_impact() {
    use bevy::render::view::NoFrustumCulling;
    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let wave = world
        .query_filtered::<&Mesh3d, With<view::avalanche::Crest>>()
        .single(world)
        .id();
    world.trigger(loading::SceneryReady);
    world.flush();
    let samples = world
        .query_filtered::<&Mesh3d, (With<loading::UntilReady>, With<NoFrustumCulling>)>()
        .iter(world)
        .map(|mesh| mesh.id())
        .collect::<Vec<_>>();
    assert!(samples.contains(&wave));
    assert!(samples.contains(&world.resource::<particles::ParticleAssets>().ring_mesh.id()));
    assert!(
        world
            .query::<&DebrisChunk>()
            .iter(world)
            .all(|part| !part.active)
    );
    assert_eq!(world.resource::<RunStats>().score, 0);
}

#[test]
fn snow_surfaces_have_a_tangent_frame_for_every_vertex() {
    use bevy::render::mesh::VertexAttributeValues;
    let mut app = headless_game(GameMode::Direct, 60.0);
    let world = app.world_mut();
    let ball_mesh = world
        .query_filtered::<&Mesh3d, With<Snowball>>()
        .single(world);
    let meshes = world.resource::<Assets<Mesh>>();
    let chunks = &world.resource::<TerrainVisuals>().chunks;
    assert!(!chunks.is_empty());
    let snow = chunks.values().map(|&id| world.get::<Mesh3d>(id).unwrap());
    for handle in snow.chain([ball_mesh]) {
        let mesh = meshes.get(handle.id()).unwrap();
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .unwrap()
            .as_float3()
            .unwrap();
        let Some(VertexAttributeValues::Float32x4(tangents)) =
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
        else {
            panic!("missing snow tangents")
        };
        assert_eq!(tangents.len(), mesh.count_vertices());
        for (&normal, &tangent) in normals.iter().zip(tangents) {
            let tangent = Vec4::from(tangent);
            assert_eq!(tangent.w, -1.0);
            assert!(tangent.truncate().is_normalized());
            assert!(tangent.truncate().dot(Vec3::from(normal)).abs() < 0.0001);
        }
    }
}

#[test]
fn the_ridges_stay_in_place_as_the_horizon_follows_the_camera() {
    use view::terrain::AlpineRing;
    let mut app = headless_game(GameMode::Direct, 60.0);
    let world = app.world_mut();
    let horizon = world
        .query_filtered::<Entity, With<AlpineRing>>()
        .single(world);
    let position = |app: &App, id| app.world().get::<Transform>(id).unwrap().translation;
    let visuals = world.resource::<TerrainVisuals>();
    let chunk = visuals.chunks[&3];
    let ridge = world
        .get::<Children>(chunk)
        .unwrap()
        .iter()
        .copied()
        .find(|&id| {
            world
                .get::<MeshMaterial3d<StandardMaterial>>(id)
                .is_some_and(|m| m.0 == visuals.limestone)
        })
        .unwrap();
    let before = position(&app, horizon);
    let rock = position(&app, chunk) + position(&app, ridge);
    let mesh = app.world().get::<Mesh3d>(ridge).unwrap().id();
    ball(&mut app).d = 65.0;
    app.world_mut().resource_mut::<CameraRig>().initialized = false;
    app.update();
    assert!(before.z - position(&app, horizon).z > 60.0);
    assert_eq!(rock, position(&app, chunk) + position(&app, ridge));
    assert_eq!(mesh, app.world().get::<Mesh3d>(ridge).unwrap().id());
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    assert!(app.world().get_entity(ridge).is_err());
}

#[test]
fn returning_to_menu_restores_opening_chunks_and_resets_the_director() {
    let mut app = headless_game(GameMode::Extended, 60.0);
    let initial_segments = app.world().resource::<WorldDirector>().seg_count;
    ball(&mut app).d = 3000.0;
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert!(app.world().resource::<WorldDirector>().seg_count > initial_segments);
    let old = app.world_mut().spawn(WorldEntity { spawn_d: 3000.0 }).id();
    app.update();
    assert!(
        !app.world()
            .resource::<TerrainVisuals>()
            .chunks
            .contains_key(&1)
    );
    app.world_mut().send_event(RunCommand::MainMenu);
    app.update();
    app.update();
    assert!(app.world().get_entity(old).is_err());
    assert_eq!(ball(&mut app).d, 0.0);
    assert_eq!(
        app.world().resource::<WorldDirector>().seg_count,
        initial_segments
    );
    assert!(
        app.world()
            .resource::<TerrainVisuals>()
            .chunks
            .contains_key(&1)
    );
}

#[test]
fn restarting_from_pause_moves_camera_with_the_opening_chunks() {
    let mut app = headless_game(GameMode::Extended, 60.0);
    ball(&mut app).d = 3000.0;
    app.world_mut().resource_mut::<CameraRig>().initialized = false;
    app.update();
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(state(&app), AppState::Paused);
    let world = app.world_mut();
    let far_z = world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .translation
        .z;
    assert!(far_z < -2000.0);

    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    let world = app.world_mut();
    let restart_z = world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .translation
        .z;
    assert!(restart_z > 0.0, "camera stayed at z={restart_z}");
}

#[test]
fn all_spawned_ui_text_fits_the_embedded_fonts() {
    let mut app = headless_game(GameMode::Extended, 60.0);
    // Stream the entire tour first so every zone's property and guest labels are checked.
    while app.world().resource::<WorldDirector>().next_d < GameMode::Extended.distance() {
        let next = app.world().resource::<WorldDirector>().next_d;
        ball(&mut app).d = next;
        app.update();
    }
    {
        let world = app.world_mut();
        for prop in world.query::<&destructibles::Destructible>().iter(world) {
            assert!(
                prop.name.chars().all(ui::type_face::has_glyph),
                "Missing glyph in property name: {:?}",
                prop.name
            );
        }
        for guest in world.query::<&bystanders::Bystander>().iter(world) {
            assert!(
                guest.label().chars().all(ui::type_face::has_glyph),
                "Missing glyph in guest label: {:?}",
                guest.label()
            );
        }
    }
    assert!(
        display::game_window(&default())
            .title
            .chars()
            .all(ui::type_face::has_glyph)
    );
    for zone in GameMode::ALL.into_iter().flat_map(|m| {
        app.world()
            .resource::<doom_resort::content::MapBook>()
            .zones(m)
    }) {
        assert!(zone.name.chars().all(ui::type_face::has_glyph));
    }
    for tier in config::CRUSH_TIERS {
        assert!(tier.label.chars().all(ui::type_face::has_glyph));
    }

    clear_the_piste(&mut app);
    {
        let mut stats = app.world_mut().resource_mut::<RunStats>();
        stats.itemized.clear();
        stats.total_lei = 0;
        stats.score = 0;
        stats.record_property("Dacia 1310", 75_000, 340);
        stats.record_property("Lada Niva 4×4", 120_000, 340);
        stats.max_diameter_m = 8.4;
        stats.distance_m = GameMode::Extended.distance();
    }
    ball(&mut app).d = GameMode::Extended.distance();
    for notice in [
        RunNotice::SchoolBonus(250_000),
        RunNotice::Damage {
            name: "Primăria",
            lei: 25_000_000,
            points: 12_000,
            kind: DamageKind::TownHall,
        },
    ] {
        app.world_mut().send_event(notice);
    }
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Report);

    let world = app.world_mut();
    let mut texts = world.query::<&Text>();
    // Include the populated high scores and the itemized report in the glyph check.
    for expected in [
        "Damage (lei)",
        "1 × Dacia 1310",
        "1 × Lada Niva 4×4",
        "195,000 LEI",
    ] {
        assert!(
            texts.iter(world).any(|text| text.0 == expected),
            "Missing {expected}"
        );
    }
    for text in texts.iter(world) {
        assert!(
            text.0.chars().all(ui::type_face::has_glyph),
            "Missing glyph in UI text: {:?}",
            text.0
        );
    }
}

#[test]
fn returning_to_menu_clears_run_effects_and_hides_trophies() {
    let mut app = headless_game(GameMode::Extended, 60.0);
    app.world_mut()
        .send_event(TrophyAttachEvent { kind_index: 1 });
    app.update();
    let visible_trophies = |world: &mut World| {
        world
            .query_filtered::<&Visibility, With<TrophySlot>>()
            .iter(world)
            .filter(|&&v| v == Visibility::Visible)
            .count()
    };
    assert_eq!(visible_trophies(app.world_mut()), 1);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(state(&app), AppState::Paused);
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

    app.world_mut().send_event(RunCommand::MainMenu);
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::Menu);
    assert!(app.world().get_entity(ring).is_err());
    assert_eq!(visible_trophies(app.world_mut()), 0);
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
fn ambient_snow_is_2d_and_only_debris_casts_shadows() {
    use bevy::pbr::NotShadowCaster;
    use particles::AmbientFlake;

    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let mut flake_query = world.query_filtered::<(Has<Node>, Has<Mesh3d>), With<AmbientFlake>>();
    assert!(flake_query.iter(world).next().is_some());
    assert!(flake_query.iter(world).all(|(flat, mesh)| flat && !mesh));
    let mut particles = world.query_filtered::<Has<NotShadowCaster>, With<Particle>>();
    assert_eq!(
        particles.iter(world).filter(|excluded| *excluded).count(),
        config::MAX_PARTICLES
    );
    let mut debris = world.query_filtered::<Has<NotShadowCaster>, With<DebrisChunk>>();
    assert_eq!(
        debris.iter(world).filter(|excluded| !*excluded).count(),
        config::MAX_DEBRIS
    );
}

#[test]
fn ambient_snow_drifts_behind_the_hud_and_freezes_with_the_run() {
    use particles::AmbientFlake;
    let mut app = headless_game(GameMode::Extended, 60.0);
    let world = app.world_mut();
    let (id, parent) = world
        .query_filtered::<(Entity, &Parent), With<AmbientFlake>>()
        .iter(world)
        .next()
        .unwrap();
    let parent = parent.get();
    assert!(world.get::<GlobalZIndex>(parent).unwrap().0 < 5);
    let position = |app: &App| {
        let node = app.world().get::<Node>(id).unwrap();
        (node.left, node.top)
    };
    let initial = position(&app);
    app.update();
    assert_ne!(initial, position(&app));
    tap(&mut app, KeyCode::Escape);
    app.update();
    let paused = position(&app);
    for _ in 0..15 {
        app.update();
    }
    assert_eq!(position(&app), paused);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_ne!(position(&app), paused);
}

#[test]
fn reflections_use_the_current_horizon_and_reuse_both_maps_after_a_switch() {
    use view::terrain::AlpineRing;
    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .single(world);
    let ring = world
        .query_filtered::<Entity, With<AlpineRing>>()
        .single(world);
    let mut maps = Vec::new();
    for mode in GameMode::ALL {
        if mode != GameMode::Direct {
            tap(&mut app, KeyCode::ArrowRight);
        }
        assert_eq!(app.world().resource::<GameSession>().mode, mode);
        let world = app.world_mut();
        let surface = world.get::<MeshMaterial3d<StandardMaterial>>(ring).unwrap();
        let source = world
            .resource::<Assets<StandardMaterial>>()
            .get(surface.id())
            .unwrap()
            .base_color_texture
            .as_ref()
            .unwrap()
            .id();
        // The simulation fixture has no PNG loader.
        world
            .resource_mut::<Assets<Image>>()
            .insert(source, Image::default());
        app.update();
        let light = app.world().get::<EnvironmentMapLight>(camera).unwrap();
        assert_eq!(
            light.rotation,
            app.world().get::<Transform>(ring).unwrap().rotation
        );
        assert!(light.intensity > 0.0);
        maps.push(light.specular_map.id());
    }
    assert_ne!(maps[0], maps[1]);
    assert_eq!(maps[1], maps[2]);
    assert_eq!(maps[0], maps[3]);
    app.world_mut()
        .resource_mut::<display::VideoSettings>()
        .reflections = false;
    app.update();
    assert!(app.world().get::<EnvironmentMapLight>(camera).is_none());
    app.world_mut()
        .resource_mut::<display::VideoSettings>()
        .reflections = true;
    app.update();
    assert_eq!(
        app.world()
            .get::<EnvironmentMapLight>(camera)
            .unwrap()
            .specular_map
            .id(),
        maps[3]
    );
}

#[test]
fn occlusion_uses_the_active_3d_depth_buffer_and_keeps_msaa() {
    let mut app = headless_menu(60.0);
    for enabled in [true, false, true] {
        app.world_mut()
            .resource_mut::<display::VideoSettings>()
            .ambient_occlusion = enabled;
        app.update();
        let world = app.world_mut();
        let (camera, samples) = world.query::<(&Camera3d, &Msaa)>().single(world);
        let usage = wgpu::TextureUsages::from_bits_retain(camera.depth_texture_usages.0);
        assert!(usage.contains(wgpu::TextureUsages::RENDER_ATTACHMENT));
        assert_eq!(
            usage.contains(wgpu::TextureUsages::TEXTURE_BINDING),
            enabled
        );
        assert_eq!(*samples, Msaa::Sample4);
    }
}

#[test]
fn streetlamps_cast_light_at_night_until_they_are_knocked_down() {
    use doom_resort::{terrain::MountainTerrain, world_gen::LampLight};

    let mut app = headless_game(GameMode::Extended, 60.0);
    let terrain = app.world().resource::<MountainTerrain>();
    let x = terrain.center_x(7868.0);
    let ground = terrain.height_at(x, 7868.0);
    ball(&mut app).stage(GameMode::Extended, x, ground, 7868.0, 4.0);
    app.update();
    let world = app.world_mut();
    let (parent, children) = world
        .query_filtered::<(Entity, &Children), With<LampLight>>()
        .iter(world)
        .find(|(e, _)| world.get::<Transform>(*e).unwrap().translation.z < -7900.0)
        .unwrap();
    let bulb = *children
        .iter()
        .find(|e| world.get::<PointLight>(**e).is_some())
        .unwrap();
    let shaft = *children
        .iter()
        .find(|e| world.get::<Mesh3d>(**e).is_some())
        .unwrap();
    let visible = |app: &App, e| app.world().get::<Visibility>(e) == Some(&Visibility::Inherited);
    assert!(visible(&app, bulb) && visible(&app, shaft));
    app.world_mut()
        .resource_mut::<display::VideoSettings>()
        .light_shafts = false;
    app.update();
    assert!(visible(&app, bulb) && !visible(&app, shaft));
    app.world_mut()
        .resource_mut::<display::VideoSettings>()
        .light_shafts = true;
    app.world_mut()
        .entity_mut(parent)
        .remove::<destructibles::Destructible>();
    app.update();
    assert!(!visible(&app, bulb) && !visible(&app, shaft));
    app.world_mut().send_event(RunCommand::Pause);
    app.update();
    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    assert!(app.world().get_entity(shaft).is_err());
}

#[test]
fn default_camera_uses_hdr_bloom_and_three_shadow_cascades() {
    use bevy::core_pipeline::bloom::Bloom;
    use bevy::pbr::CascadeShadowConfig;
    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let (camera, bloom) = world
        .query_filtered::<(&Camera, Has<Bloom>), With<Camera3d>>()
        .single(world);
    assert!(camera.hdr && bloom);
    assert_eq!(
        world
            .query::<&CascadeShadowConfig>()
            .single(world)
            .bounds
            .len(),
        3
    );
}

#[test]
fn spruces_share_two_meshes_per_size_and_keep_the_same_collision_targets() {
    use bevy::render::view::visibility::VisibilityRange;
    use doom_resort::world_gen::Model;
    use std::collections::HashSet;
    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let mut trees = world.query::<(&Model, &Children, &destructibles::Destructible)>();
    let mut ids = HashSet::new();
    for (model, children, property) in trees.iter(world) {
        let (size, transition) = match model {
            Model::SpruceTall => ("tall", 161.0..184.0),
            Model::SpruceSmall => ("small", 77.0..88.0),
            _ => continue,
        };
        assert_eq!(property.category, ItemCategory::Nature);
        assert_eq!(children.len(), 2);
        let near = world.get::<VisibilityRange>(children[0]).unwrap();
        let far = world.get::<VisibilityRange>(children[1]).unwrap();
        assert_eq!(near.end_margin, transition);
        assert_eq!(far.start_margin, near.end_margin);
        assert_eq!(far.end_margin, 270.0..335.0);
        assert!(!near.use_aabb && !far.use_aabb);
        for (i, &child) in children.iter().enumerate() {
            let mesh = world.get::<Mesh3d>(child).unwrap();
            ids.insert(mesh.id());
            let suffix = ["", "_far"][i];
            let path = mesh.0.path().unwrap();
            assert_eq!(
                path.path(),
                std::path::Path::new(&format!("models/spruce_{size}{suffix}.glb"))
            );
            assert_eq!(path.label(), Some("Mesh0/Primitive0"));
        }
    }
    assert_eq!(ids.len(), 4);
}

#[test]
fn spray_lingers_after_takeoff_then_resumes_on_landing_and_freezes_in_pause() {
    use bevy::pbr::NotShadowCaster;
    use view::powder::Puff;
    let mut app = headless_game(GameMode::Extended, 60.0);
    clear_the_piste(&mut app);
    let visible = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<(&Transform, &Visibility), (
                With<Puff>,
                With<Mesh3d>,
                With<NotShadowCaster>,
                Without<Node>,
            )>()
            .iter(world)
            .filter(|(_, visibility)| **visibility != Visibility::Hidden)
            .map(|(pose, _)| *pose)
            .collect::<Vec<_>>()
    };
    for _ in 0..30 {
        app.update();
    }
    let fan = visible(&mut app);
    assert!(!fan.is_empty());
    let center = ball(&mut app).pos();
    for side in [-1.0, 1.0] {
        assert!(
            fan.iter()
                .any(|pose| (pose.translation.x - center.x) * side > 0.6)
        );
    }
    tap(&mut app, KeyCode::Space);
    assert!(!ball(&mut app).grounded);
    assert!(!visible(&mut app).is_empty());
    for _ in 0..30 {
        app.update();
    }
    assert!(visible(&mut app).is_empty());
    for _ in 0..180 {
        app.update();
        if ball(&mut app).grounded {
            break;
        }
    }
    app.update();
    assert!(!visible(&mut app).is_empty());
    tap(&mut app, KeyCode::Escape);
    app.update();
    let paused = visible(&mut app);
    for scale in [display::RenderScale::Half, display::RenderScale::Full] {
        app.world_mut()
            .resource_mut::<display::VideoSettings>()
            .scale = scale;
        app.update();
        assert_eq!(visible(&mut app), paused);
    }
    app.world_mut().send_event(RunCommand::MainMenu);
    app.update();
    app.update();
    assert!(visible(&mut app).is_empty());
}

#[test]
fn braking_into_a_hard_turn_keeps_the_whole_ball_in_a_four_by_three_view() {
    for (mode, turn) in [
        (GameMode::Standard, KeyCode::KeyD),
        (GameMode::Scenic, KeyCode::KeyA),
    ] {
        let mut app = headless_game(mode, 60.0);
        clear_the_piste(&mut app);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyS);
        keys.press(turn);
        for _ in 0..180 {
            app.update();
            let world = app.world_mut();
            let camera = *world
                .query_filtered::<&Transform, With<Camera3d>>()
                .single(world);
            let ball = world.query::<&Snowball>().single(world);
            let local = camera.rotation.inverse() * (ball.pos() - camera.translation);
            let half_angle = ((view::camera::CHASE_FOV * 0.5).tan() * 4.0 / 3.0).atan();
            let clearance = -local.z * half_angle.sin() - local.x.abs() * half_angle.cos();
            assert!(clearance > ball.radius, "{mode:?} at {} m", ball.d);
        }
    }
}

#[test]
fn the_chase_camera_clears_the_opening_beam_on_all_maps() {
    for map in GameMode::ALL {
        let mut app = headless_game(map, 60.0);
        let world = app.world_mut();
        let arch = world
            .query_filtered::<Entity, With<destructibles::Arch>>()
            .single(world);
        assert_ne!(world.get::<Visibility>(arch), Some(&Visibility::Hidden));
        for _ in 0..330 {
            app.update();
            let world = app.world();
            let eye = world.resource::<CameraRig>().pos;
            if (-eye.z - 46.0).abs() < 1.8 {
                assert_eq!(
                    world.get::<Visibility>(arch),
                    Some(&Visibility::Hidden),
                    "{map:?}"
                );
            }
        }
    }
}

#[test]
fn sightline_cutaway_restores_orbit_scenery_and_shockwave_remnants() {
    let mut app = headless_game(GameMode::Direct, 60.0);
    clear_the_piste(&mut app);
    let d = GameMode::Direct.distance() - 2.0;
    let (x, y) = {
        let terrain = app
            .world()
            .resource::<doom_resort::terrain::MountainTerrain>();
        let x = terrain.center_x(d);
        (x, terrain.height_at(x, d))
    };
    ball(&mut app).stage(GameMode::Direct, x, y, d, 5.4);
    app.world_mut().resource_mut::<CameraRig>().initialized = false;
    app.update();

    let spawn_blocking = |app: &mut App, behind_m: f32, category: ItemCategory| {
        let pos = ball(app).pos() + Vec3::new(0.0, 0.0, behind_m);
        app.world_mut()
            .spawn((
                Transform::from_translation(pos),
                Visibility::Inherited,
                WorldEntity { spawn_d: -pos.z },
                destructibles::Destructible {
                    name: "Blocker",
                    category,
                    lei_value: 50_000,
                    score_value: 150,
                    required_tier: 1,
                    half_extents: Vec3::new(3.0, 11.0, 2.0),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.02,
                    is_town_hall: false,
                },
            ))
            .id()
    };
    let lamp = spawn_blocking(&mut app, 10.0, ItemCategory::Prop);
    let house = spawn_blocking(&mut app, 22.0, ItemCategory::Building);
    ball(&mut app).speed = 0.0;
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(lamp),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().get::<Visibility>(house),
        Some(&Visibility::Hidden)
    );

    let origin = ball(&mut app).pos();
    app.world_mut().send_event(GroundSlamWaveEvent {
        origin,
        max_radius: 14.0,
    });
    app.update();
    assert!(
        app.world()
            .get::<destructibles::FlyingRemnant>(lamp)
            .is_some()
    );
    assert_eq!(
        app.world().get::<Visibility>(lamp),
        Some(&Visibility::Inherited)
    );

    app.world_mut().resource_mut::<RunStats>().town_hall_crushed = true;
    ball(&mut app).d = GameMode::Direct.distance();
    app.update();
    app.update();
    assert_eq!(state(&app), AppState::FinaleClimax);
    for _ in 0..180 {
        app.update();
        let eye_z = app.world().resource::<CameraRig>().pos.z - ball(&mut app).pos().z;
        if (2.0..18.0).contains(&eye_z) {
            assert_eq!(
                app.world().get::<Visibility>(house),
                Some(&Visibility::Inherited),
                "house stayed hidden during sideways orbit (eye_z={eye_z})"
            );
            return;
        }
    }
    panic!("orbit never entered the sideways sightline window");
}

#[test]
fn bouncing_off_a_tall_conifer_hides_its_overhanging_branches_immediately() {
    use doom_resort::world_gen::Model;
    for yaw in [0.0_f32, std::f32::consts::FRAC_PI_4] {
        let mut app = headless_game(GameMode::Direct, 60.0);
        clear_the_piste(&mut app);
        let d = 120.0;
        let (x, y, tree_x, tree_y) = {
            let terrain = app
                .world()
                .resource::<doom_resort::terrain::MountainTerrain>();
            let x = terrain.center_x(d);
            let tree_x = terrain.center_x(d + 8.0);
            (
                x,
                terrain.height_at(x, d),
                tree_x,
                terrain.height_at(tree_x, d + 8.0),
            )
        };
        ball(&mut app).stage(GameMode::Direct, x, y, d, 2.0);
        app.world_mut().resource_mut::<CameraRig>().initialized = false;
        let spruce = app
            .world_mut()
            .spawn((
                Model::SpruceTall,
                Transform::from_xyz(tree_x, tree_y - 0.27, -(d + 8.0))
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(1.5)),
                Visibility::Inherited,
                WorldEntity { spawn_d: d + 8.0 },
                destructibles::Destructible {
                    name: "Crapathian Spruce",
                    category: ItemCategory::Nature,
                    lei_value: 20_000,
                    score_value: 150,
                    required_tier: 3,
                    half_extents: Vec3::new(1.4, 5.2, 1.4),
                    material_sfx: SmashSfxKind::Tree,
                    mass_gain: 0.06,
                    is_town_hall: false,
                },
            ))
            .id();

        let mut bounced = false;
        for _ in 0..90 {
            app.update();
            if ball(&mut app).bounce_cooldown > 0.0 {
                assert_eq!(
                    app.world().get::<Visibility>(spruce),
                    Some(&Visibility::Hidden),
                    "conifer stayed visible on bounce impact (yaw={yaw})"
                );
                bounced = true;
                break;
            }
        }
        assert!(bounced, "expected an oversize bounce off the spruce");
    }
}

#[test]
fn menu_sweep_keeps_terrain_chunks_past_the_panorama_radius() {
    let mut app = headless_menu(60.0);
    // Advance menu_time to peak forward sweep (sin(0.14 * t) == 1 at t ≈ 11.22 s).
    app.world_mut().resource_mut::<CameraRig>().menu_time = std::f32::consts::FRAC_PI_2 / 0.14;
    app.update();
    let world = app.world_mut();
    let cam_d = -world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .translation
        .z;
    assert!(cam_d > 80.0, "expected peak forward sweep, got {cam_d}");
    let max_idx = *world
        .resource::<TerrainVisuals>()
        .chunks
        .keys()
        .max()
        .unwrap();
    let farthest_d = (max_idx + 1) as f32 * config::CHUNK_LENGTH;
    assert!(
        farthest_d > cam_d + 580.0,
        "chunk edge at {farthest_d} m stopped inside panorama at {} m",
        cam_d + 580.0
    );
}

#[test]
fn the_avalanche_mesh_stays_on_the_slope_and_disappears_on_restart() {
    use view::avalanche::Crest;
    let mut app = headless_game(GameMode::Scenic, 60.0);
    clear_the_piste(&mut app);
    let id = {
        let world = app.world_mut();
        world.query_filtered::<Entity, With<Crest>>().single(world)
    };
    let visible = |app: &App| *app.world().get::<Visibility>(id).unwrap() != Visibility::Hidden;
    assert!(!visible(&app));
    tap(&mut app, KeyCode::KeyE);
    tap(&mut app, KeyCode::Space);
    for _ in 0..28 {
        app.update();
    }
    assert!(visible(&app));
    let player = ball(&mut app);
    assert!(!player.grounded);
    let reach = player.avalanche().unwrap().reach();
    let pos = player.pos();
    let world = app.world();
    let crest = world.get::<Transform>(id).unwrap().translation;
    assert_eq!(crest.xz(), pos.xz());
    assert!(crest.y < pos.y - 2.0);
    let handle = world.get::<Mesh3d>(id).unwrap().id();
    let mesh = |app: &App| {
        let mesh = app.world().resource::<Assets<Mesh>>().get(handle).unwrap();
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .to_vec()
    };
    let shape = mesh(&app);
    let extent = shape
        .iter()
        .map(|p| Vec3::from_array(*p).xz().length())
        .fold(0.0, f32::max);
    assert!((reach..reach * 1.07).contains(&extent));
    tap(&mut app, KeyCode::Escape);
    app.update();
    let fov = |world: &mut World| {
        let Projection::Perspective(lens) = world
            .query_filtered::<&Projection, With<Camera3d>>()
            .single(world)
        else {
            panic!("Perspective camera")
        };
        lens.fov
    };
    assert!(fov(app.world_mut()) > view::camera::CHASE_FOV);
    let frozen = mesh(&app);
    assert_ne!(shape, frozen);
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(mesh(&app), frozen);
    assert!(visible(&app));
    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    assert!(!visible(&app));
    assert_eq!(fov(app.world_mut()), view::camera::CHASE_FOV);
    app.update();
    assert!(ball(&mut app).avalanche_ready());
    assert!(!visible(&app));
}

#[test]
fn the_crest_rolls_up_each_bank_and_stays_clear_of_the_scenery() {
    use doom_resort::terrain::MountainTerrain;
    use view::avalanche::Crest;
    for side in [-1.0, 1.0] {
        let mut app = headless_game(GameMode::Extended, 60.0);
        clear_the_piste(&mut app);
        let terrain = app.world().resource::<MountainTerrain>();
        let d = 230.0;
        let x = terrain.center_x(d) + side * (config::PISTE_HALF_WIDTH - config::MAX_RADIUS);
        let y = terrain.height_at(x, d);
        ball(&mut app).stage(GameMode::Extended, x, y, d, config::MAX_RADIUS);
        tap(&mut app, KeyCode::KeyE);
        for _ in 0..30 {
            app.update();
        }
        let world = app.world_mut();
        let (pose, handle) = world
            .query_filtered::<(&Transform, &Mesh3d), With<Crest>>()
            .single(world);
        let terrain = world.resource::<MountainTerrain>();
        let mesh = world.resource::<Assets<Mesh>>().get(handle.id()).unwrap();
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let mut reached_bank = false;
        for &vertex in vertices {
            let p = pose.transform_point(vertex.into());
            let across = p.x - terrain.center_x(-p.z);
            assert!(across.abs() <= config::PISTE_HALF_WIDTH + 2.0);
            reached_bank |= side * across > config::PISTE_HALF_WIDTH;
        }
        assert!(reached_bank);
    }
}

#[test]
fn centru_de_agrement_gets_a_rooftop_sign_panel_and_lettering() {
    use doom_resort::hosts::HostSign;
    use doom_resort::world_gen::Model;

    let mut app = headless_game(GameMode::Scenic, 60.0);
    ball(&mut app).d = 3400.0;
    app.update();
    app.update();
    let world = app.world_mut();
    let (spa, sign, prop) = world
        .query::<(Entity, &Model, &HostSign, &destructibles::Destructible)>()
        .iter(world)
        .find_map(|(entity, model, sign, prop)| {
            (*model == Model::SpaHotel).then_some((entity, *sign, prop.name))
        })
        .expect("Scenic boulevard must include Centru de Agrement Cristal with a sign");
    assert_eq!(prop, "Centru de Agrement Cristal");
    assert_eq!(sign.name, "Centru de Agrement\nCristal");
    assert_eq!(sign.stars, 0);
    let anchor = world
        .get::<Children>(spa)
        .unwrap()
        .iter()
        .copied()
        .find(|&child| {
            world
                .get::<Name>(child)
                .is_some_and(|name| name.as_str() == "Sign")
        })
        .expect("SpaHotel must spawn a rooftop Sign anchor");
    assert_eq!(
        world.get::<Visibility>(anchor),
        Some(&Visibility::Inherited)
    );
    let parts = world.get::<Children>(anchor).unwrap();
    assert_eq!(parts.len(), 2);
    assert!(world.get::<SceneRoot>(parts[0]).is_some());
    assert!(world.get::<Mesh3d>(parts[1]).is_some());
}

#[test]
fn civic_halls_reveal_their_own_furniture_and_clear_it_on_restart() {
    use doom_resort::world_gen::Model;
    for (model, d, part, value) in [
        (Model::PalaceFinale, 6280.0, "CongressSeat.001", 25_000_000),
        (Model::TownHall, 7952.0, "WaitingBench.001", 30_000_000),
    ] {
        check_hall(model, d, part, value);
    }
}

fn check_hall(model: doom_resort::world_gen::Model, d: f32, part: &str, value: u64) {
    use bevy::render::view::visibility::VisibilityRange;
    use bevy::scene::{SceneInstanceReady, SceneSpawner};
    use doom_resort::{terrain::MountainTerrain, world_gen::Model};
    let mut app = headless_game(GameMode::Extended, 60.0);
    let stage = |app: &mut App, gap: f32, lane: f32| {
        let terrain = app.world().resource::<MountainTerrain>();
        let x = terrain.center_x(d - gap) + lane;
        let y = terrain.height_at(x, d - gap);
        ball(app).stage(GameMode::Extended, x, y, d - gap, 5.6);
        app.update();
    };
    stage(&mut app, 98.0, 0.0);
    let world = app.world_mut();
    let (id, _, &hall, property) = world
        .query::<(Entity, &Model, &Transform, &destructibles::Destructible)>()
        .iter(world)
        .find(|(_, m, _, _)| **m == model)
        .unwrap();
    let name = property.name;
    assert_eq!(property.required_tier, 5);
    // Supply the same flat nodes as the packaged scenes without a GPU.
    let local = Transform::from_xyz(4.38, 2.05, 3.34);
    let seat = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
    let mut node = |name, pose, mesh| {
        let child = world.spawn((Name::new(name), pose)).set_parent(id).id();
        world
            .spawn((Mesh3d(mesh), bevy::render::primitives::Aabb::default()))
            .set_parent(child)
            .id()
    };
    let chair = node(part.to_owned(), local, seat.clone());
    let shell = node("Facade".to_owned(), Transform::IDENTITY, Handle::default());
    let room = node(
        "Interior".to_owned(),
        Transform::IDENTITY,
        Handle::default(),
    );
    let back = node(
        "Structure".to_owned(),
        Transform::IDENTITY,
        Handle::default(),
    );
    let instance_id = SceneSpawner::default().spawn(Handle::<Scene>::default());
    world.trigger_targets(SceneInstanceReady { instance_id }, id);
    world.flush();
    let visible = |app: &App, part, distance| {
        app.world()
            .get::<VisibilityRange>(part)
            .unwrap()
            .is_visible_at_all(distance)
    };
    let powered = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<(&Parent, &PointLight)>()
            .iter(world)
            .any(|(parent, light)| parent.get() == id && light.intensity > 0.0)
    };
    let notices = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<ui::popups::PopupContainer>>()
            .single(world)
            .position_type
    };
    assert!(visible(&app, shell, 120.0));
    assert!(!visible(&app, room, 200.0) && !visible(&app, chair, 200.0));
    assert!(app.world().get::<VisibilityRange>(back).is_none());
    stage(&mut app, 44.0, 32.0);
    assert!(visible(&app, shell, 72.0));
    assert!(!powered(&mut app));
    assert_eq!(notices(&mut app), PositionType::Relative);
    stage(&mut app, 32.0, 0.0);
    assert!(!visible(&app, shell, 72.0));
    assert!(visible(&app, room, 72.0) && visible(&app, chair, 72.0));
    assert!(powered(&mut app));
    assert_eq!(notices(&mut app), PositionType::Absolute);
    assert!(app.world().resource::<CameraRig>().overlook > 0.95);
    stage(&mut app, 10.0, 0.0);
    assert_eq!(notices(&mut app), PositionType::Relative);
    let world = app.world_mut();
    assert!(world.get_entity(id).is_err());
    let (piece, _, _, pose) = world
        .query::<(Entity, &DebrisChunk, &Mesh3d, &Transform)>()
        .iter(world)
        .find(|(_, c, mesh, _)| c.active && mesh.0 == seat)
        .unwrap();
    assert!(
        pose.translation
            .distance(hall.transform_point(local.translation))
            < 0.55
    );
    assert_eq!(world.resource::<RunStats>().itemized[name], (1, value));
    tap(&mut app, KeyCode::Escape);
    app.update();
    let frozen = *app.world().get::<Transform>(piece).unwrap();
    app.update();
    assert_eq!(*app.world().get::<Transform>(piece).unwrap(), frozen);
    app.world_mut().send_event(RunCommand::Restart);
    app.update();
    let world = app.world_mut();
    assert!(!world.get::<DebrisChunk>(piece).unwrap().active);
    assert_eq!(world.get::<Visibility>(piece), Some(&Visibility::Hidden));
    assert_eq!(world.resource::<CameraRig>().overlook, 0.0);
}

#[test]
fn street_camera_stays_up_through_the_stop_and_returns_to_the_chase_view() {
    use doom_resort::terrain::MountainTerrain;
    let mut app = headless_game(GameMode::Extended, 30.0);
    let terrain = app.world().resource::<MountainTerrain>();
    let x = terrain.center_x(3390.0) - 9.0;
    let y = terrain.height_at(x, 3390.0);
    ball(&mut app).stage(GameMode::Extended, x, y, 3390.0, 4.1);
    app.world_mut().resource_mut::<CameraRig>().initialized = false;
    let mut through_stop = 0;
    for _ in 0..340 {
        app.update();
        let d = ball(&mut app).d;
        let lift = app.world().resource::<CameraRig>().overlook;
        if (3450.0..3494.0).contains(&d) {
            assert!(lift > 0.7, "lost the view at {d} m");
            through_stop += 1;
        } else if d > 3540.0 {
            assert_eq!(lift, 0.0, "followed a flying remnant at {d} m");
        }
    }
    assert!(through_stop > 60);
    assert!(ball(&mut app).d > 3540.0);
}

#[test]
fn cabanas_keep_their_roofs_and_the_regular_chase_camera_on_all_maps() {
    use doom_resort::{
        content::{Kind, MapBook},
        terrain::MountainTerrain,
        world_gen::Model,
    };
    let book = MapBook::default();
    for mode in GameMode::ALL {
        let site = book
            .zones(mode)
            .iter()
            .flat_map(|z| &z.sites)
            .find(|s| s.kind == Kind::Object(Model::CabanaLodge))
            .unwrap();
        let mut app = headless_game(mode, 60.0);
        let start = f32::from(site.at) - 30.0;
        let terrain = app.world().resource::<MountainTerrain>();
        let x = terrain.center_x(start) + f32::from(site.x);
        let y = terrain.height_at(x, start);
        ball(&mut app).stage(mode, x, y, start, 3.1);
        app.update();
        app.update();
        let world = app.world_mut();
        let (_, visible, property) = world
            .query::<(&Model, &Visibility, &destructibles::Destructible)>()
            .iter(world)
            .find(|(model, _, _)| **model == Model::CabanaLodge)
            .unwrap();
        assert_eq!(*visible, Visibility::Inherited);
        assert_eq!(property.required_tier, 3);
        assert_eq!(world.resource::<CameraRig>().overlook, 0.0, "{mode:?}");
    }
}

#[test]
fn a_small_ball_stays_in_view_when_a_building_survives_the_hit() {
    use doom_resort::{terrain::MountainTerrain, world_gen::Model};
    for (mode, model, d, lane) in [
        (GameMode::Scenic, Model::CabanaLodge, 1570.0, 16.0),
        (GameMode::Extended, Model::PalaceFinale, 6280.0, 0.0),
        (GameMode::Direct, Model::TownHall, 2452.0, 0.0),
    ] {
        let mut app = headless_game(mode, 60.0);
        let terrain = app.world().resource::<MountainTerrain>();
        let x = terrain.center_x(d) + lane;
        let y = terrain.height_at(x, d - 1.0);
        ball(&mut app).stage(mode, x, y, d - 1.0, 1.4);
        app.update();
        app.update();
        assert!(ball(&mut app).bounce_cooldown > 0.0);
        let world = app.world_mut();
        let (_, visible, property) = world
            .query::<(&Model, &Visibility, &destructibles::Destructible)>()
            .iter(world)
            .find(|(kind, _, _)| **kind == model)
            .unwrap();
        assert_eq!(*visible, Visibility::Hidden, "{model:?}");
        assert!(
            !world
                .resource::<RunStats>()
                .itemized
                .contains_key(property.name)
        );
    }
}
