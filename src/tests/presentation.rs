use super::*;

fn trench_app() -> (App, Entity) {
    use bevy::render::{primitives::Aabb, view::visibility::calculate_bounds};
    let mut app = state_app(AppState::Playing);
    let trench = app
        .world_mut()
        .spawn((Aabb::default(), Mesh3d::default()))
        .id();
    app.world_mut().spawn(Snowball::default());
    app.init_resource::<MountainTerrain>()
        .init_resource::<Assets<Mesh>>()
        .insert_resource(TerrainVisuals {
            trench_entity: Some(trench),
            ..default()
        })
        .add_systems(Update, (update_trench_ribbon, calculate_bounds).chain());
    (app, trench)
}

#[test]
fn trench_bounds_follow_new_rows_and_discard_teleports() {
    use bevy::render::primitives::Aabb;
    let (mut app, trench) = trench_app();
    for start in [18.0, 3000.0, 1520.0] {
        for d in [start, start + 2.0] {
            ball(&mut app).d = d;
            app.update();
        }
        let bounds = app.world().get::<Aabb>(trench).unwrap();
        assert_eq!(bounds.center.z, -start - 1.0);
        assert_eq!(bounds.half_extents.z, 1.0);
    }
}

#[test]
fn rolling_trench_reuses_storage_and_keeps_only_the_latest_140_rows() {
    use bevy::render::mesh::VertexAttributeValues;
    let (mut app, trench) = trench_app();
    let mut pointers = None;
    for row in 0..165 {
        let d = 3000.0 + 2.0 * row as f32;
        {
            let mut player = ball(&mut app);
            player.d = d;
            player.x = row as f32 * 0.1;
            player.grounded = row % 4 != 0;
        }
        app.update();
        if row < 139 {
            continue;
        }
        let world = app.world();
        let meshes = world.resource::<Assets<Mesh>>();
        let mesh = meshes.get(&world.get::<Mesh3d>(trench).unwrap().0).unwrap();
        let VertexAttributeValues::Float32x3(vertices) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
        else {
            panic!("Missing positions")
        };
        assert_eq!(vertices.len(), 140 * 7);
        assert_eq!(vertices[0][2], -(d - 278.0));
        assert_eq!(vertices[979][2], -d);
        let x = row as f32 * 0.1;
        let y = world.resource::<MountainTerrain>().height_at(x, d);
        let center = vertices[976];
        let expected = if row % 4 == 0 {
            y - 1.5
        } else {
            y + 0.03 * (0.98 * 0.92 * 0.45) + 0.04
        };
        assert!((center[1] - expected).abs() < 0.001);
        let indices = mesh.indices().unwrap();
        assert_eq!(indices.len(), 139 * 6 * 6);
        assert_eq!(indices.iter().max(), Some(979));
        let VertexAttributeValues::Float32x2(uvs) = mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap()
        else {
            panic!("Missing texture coordinates")
        };
        assert_eq!(uvs[0], [0.0, 0.0]);
        assert_eq!(uvs[979], [1.0, 139.0 * 0.25]);
        let current = (
            uvs.as_ptr(),
            vertices.as_ptr(),
            mesh.get_index_buffer_bytes().unwrap().as_ptr(),
        );
        assert_eq!(*pointers.get_or_insert(current), current);
        assert_eq!(meshes.len(), 1);
    }
}

#[test]
fn returning_to_menu_restores_opening_chunks_and_resets_the_director() {
    let mut app = headless_game(GameMode::EndlessCarnival, 60.0);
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
    let mut app = headless_game(GameMode::ResortTour, 60.0);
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
fn all_spawned_ui_text_fits_the_embedded_ascii_font() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
    clear_the_piste(&mut app);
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
    // Include the populated high scores and the itemized report in the glyph check.
    for expected in ["DAMAGE (LEI)", "1x  Dacia 1310", "GRAND TOTAL: 75,000 LEI"] {
        assert!(
            texts.iter(world).any(|text| text.0 == expected),
            "Missing {expected}"
        );
    }
    for text in texts.iter(world) {
        assert!(
            text.0.chars().all(|c| c.is_ascii_graphic() || c == ' '),
            "Non-ASCII or control glyph in UI text: {:?}",
            text.0
        );
    }
}

#[test]
fn returning_to_menu_clears_run_effects_and_hides_trophies() {
    let mut app = headless_game(GameMode::ResortTour, 60.0);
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
fn snow_and_confetti_skip_the_shadow_pass_but_debris_still_casts() {
    use bevy::pbr::NotShadowCaster;
    use particles::AmbientFlake;

    let mut app = headless_menu(60.0);
    let world = app.world_mut();
    let mut flake_query = world.query_filtered::<Has<NotShadowCaster>, With<AmbientFlake>>();
    assert!(flake_query.iter(world).next().is_some());
    assert!(flake_query.iter(world).all(|excluded| excluded));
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
