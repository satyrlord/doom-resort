//! Helpers shared by renderer-free simulations and desktop integration tests.
use super::{AppState, Snowball, WorldDirector, WorldEntity};
use bevy::prelude::*;

pub(super) fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

pub(super) fn ball(app: &mut App) -> Mut<'_, Snowball> {
    let world = app.world_mut();
    let entity = world
        .query_filtered::<Entity, With<Snowball>>()
        .single(world);
    world.get_mut::<Snowball>(entity).unwrap()
}

pub(super) fn clear_the_piste(app: &mut App) {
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

pub(crate) fn with_test_dir(test: impl FnOnce(&std::path::Path) + std::panic::UnwindSafe) {
    let dir = std::env::temp_dir().join(format!("doom-resort-test-{}", rand::random::<u64>()));
    std::fs::create_dir(&dir).unwrap();
    let result = std::panic::catch_unwind(|| test(&dir));
    let cleanup = std::fs::remove_dir_all(dir);
    if let Err(cause) = result {
        std::panic::resume_unwind(cause);
    }
    cleanup.unwrap();
}
