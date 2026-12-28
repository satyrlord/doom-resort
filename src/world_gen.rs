//! Stream authored sites and vegetation in bounded downhill slices.
use bevy::prelude::*;
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::bystanders::{Bystander, BystanderKind};
use crate::config::{DESPAWN_BEHIND, MENU_SEED, SPAWN_AHEAD};
use crate::content::{Biome, Kind, MapBook, Site, Zone};
use crate::destructibles::{Arch, Destructible, GondolaCableCar, WorldEntity};
use crate::snowball::Snowball;
use crate::state::AppState;
use crate::terrain::MountainTerrain;

mod catalog;
mod placement;
mod spawn;

use placement::Placer;

/// Scene identities are independent of asset paths and the renderer.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    DaciaCream,
    DaciaBlue,
    DaciaRed,
    LadaNiva,
    TrabantCar,
    IkarusBus,
    TractorPlow,
    KioskMici,
    CabanaLodge,
    HotelPanelak,
    GrandArch,
    #[serde(skip)]
    GondolaTower,
    #[serde(skip)]
    GondolaCabin,
    Gazebo,
    Hottub,
    PalaceFinale,
    Chalet,
    Villa,
    Cottage,
    Garage,
    AppleTree,
    Garden,
    TownHall,
    Outcrop,
    Pine,
    SnowFir,
    IronLamp,
    Shelter,
    SpaHotel,
    SpruceSmall,
    SpruceTall,
    Bench,
    Lamp,
    Skirack,
    Fence,
    #[serde(skip)]
    Ramp,
    Billboard,
    BillboardCongres,
    #[serde(skip)]
    SkierRed,
    #[serde(skip)]
    SkierTeal,
    #[serde(skip)]
    SkierMustard,
    #[serde(skip)]
    TouristPlum,
    #[serde(skip)]
    TouristOlive,
}

#[derive(Component)]
pub enum LampLight {
    Iron,
    Boulevard,
}

#[derive(Component)]
pub struct Cable;

#[derive(Resource)]
pub struct WorldDirector {
    pub next_d: f32,
    pub seg_count: u32,
    rng: StdRng,
}

impl Default for WorldDirector {
    fn default() -> Self {
        Self::new(MENU_SEED)
    }
}

impl WorldDirector {
    pub fn new(seed: u32) -> Self {
        Self {
            next_d: 0.0,
            seg_count: 0,
            rng: StdRng::seed_from_u64(u64::from(seed)),
        }
    }

    fn stream(
        &mut self,
        commands: &mut Commands,
        terrain: &MountainTerrain,
        book: &MapBook,
        player: f32,
    ) {
        let map = terrain.mode;
        let mut placer = Placer {
            commands,
            terrain,
            rng: &mut self.rng,
        };
        while self.next_d < (player + SPAWN_AHEAD).min(map.distance()) {
            let from = self.next_d;
            let index = map.zone_index(from);
            let end = f32::from(map.route().zones[index].1);
            let to = (from + 100.0).min(end);
            placer.populate(&book.zones(map)[index], from, to);
            self.seg_count += 1;
            self.next_d = to;
        }
    }
}

pub fn stream_world_segments(
    mut commands: Commands,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    book: Res<MapBook>,
    mut director: ResMut<WorldDirector>,
    ball: Single<&Snowball>,
    world_q: Query<(Entity, &WorldEntity, &Transform)>,
) {
    if !matches!(*state.get(), AppState::Menu | AppState::Playing) {
        return;
    }
    director.stream(&mut commands, &terrain, &book, ball.d);
    let cutoff = ball.d - DESPAWN_BEHIND;
    for (ent, we, tf) in &world_q {
        // A skier can still be ahead after the player passes the spawn point.
        if we.spawn_d.max(-tf.translation.z) < cutoff {
            commands.entity(ent).despawn_recursive();
        }
    }
}

pub fn clear_world_entities(commands: &mut Commands, world_q: &Query<Entity, With<WorldEntity>>) {
    for ent in world_q {
        commands.entity(ent).despawn_recursive();
    }
}
