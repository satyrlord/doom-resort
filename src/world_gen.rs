//! Stream resort segments ahead of the snowball. Both modes use the same zone layouts.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::bystanders::{Bystander, BystanderKind};
use crate::config::{
    DESPAWN_BEHIND, PALACE_DISTANCE, SPAWN_AHEAD, TOUR_DISTANCE, zone_for_distance,
};
use crate::destructibles::{Arch, Destructible, GondolaCableCar, WorldEntity};
use crate::snowball::Snowball;
use crate::state::{AppState, GameMode, GameSession, ItemCategory, SmashSfxKind};
use crate::terrain::{MountainTerrain, TerraceAdded};

mod boulevard;
mod landmarks;
mod piste;
mod spawn;
mod village;

use spawn::{spawn_property, spawn_scenic_edges, spawn_skier, spawn_tourist};

/// Scene identities are independent of asset paths and the renderer.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
    GondolaTower,
    GondolaCabin,
    Gazebo,
    Hottub,
    PalaceFinale,
    SpruceSmall,
    SpruceTall,
    Bench,
    Lamp,
    Skirack,
    Fence,
    Ramp,
    Billboard,
    BillboardCongres,
    SkierRed,
    SkierTeal,
    SkierMustard,
    TouristPlum,
    TouristOlive,
}

#[derive(Component)]
pub enum LampLight {
    Palace,
    Boulevard,
}

#[derive(Resource)]
pub struct WorldDirector {
    pub next_d: f32,
    pub seg_count: u32,
    pub palace_spawned: bool,
    pub rng: StdRng,
}

impl Default for WorldDirector {
    fn default() -> Self {
        Self::new(crate::config::MENU_SEED)
    }
}

impl WorldDirector {
    pub fn new(seed: u32) -> Self {
        Self {
            next_d: 36.0,
            seg_count: 0,
            palace_spawned: false,
            rng: StdRng::seed_from_u64(u64::from(seed)),
        }
    }
}

struct Segment<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    terrain: &'a mut MountainTerrain,
    rng: &'a mut StdRng,
    d0: f32,
}

impl Segment<'_, '_, '_> {
    fn spawn_zone(self, seg: u32) -> f32 {
        match zone_for_distance(self.d0).index {
            1 => self.piste(seg),
            2 => self.village(seg),
            3 => self.boulevard(seg),
            _ => self.parade(seg),
        }
    }

    fn piste(self, seg: u32) -> f32 {
        match seg % 4 {
            1 => self.mici_plaza(),
            2 => self.gondola_line(),
            _ => self.ski_school(),
        }
    }

    fn village(self, seg: u32) -> f32 {
        match seg % 3 {
            0 => self.parking_lot(),
            1 => self.cabana_street(),
            _ => self.thermal_terrace(),
        }
    }

    fn boulevard(self, seg: u32) -> f32 {
        match seg % 3 {
            0 => self.hotel_strip(),
            1 => self.bus_depot(),
            _ => self.slalom_jump(),
        }
    }

    fn spawn_ramp(&mut self, x: f32, start: f32) {
        const LENGTH: f32 = 12.4;
        let y = self.terrain.add_ramp(x, start, LENGTH, 4.2, 3.65);
        let d = start + LENGTH * 0.5;
        self.commands.spawn((
            Model::Ramp,
            Transform::from_xyz(x, y, -d),
            WorldEntity { spawn_d: d },
        ));
    }

    fn spawn_crowd(
        &mut self,
        count: usize,
        half_width: f32,
        downhill: std::ops::Range<f32>,
        label: &'static str,
        lei: u64,
    ) {
        let center = self.terrain.center_x(self.d0);
        for _ in 0..count {
            let x = center + self.rng.gen_range(-half_width..half_width);
            let d = self.d0 + self.rng.gen_range(downhill.clone());
            spawn_tourist(self.commands, self.terrain, (x, d), label, lei, self.rng);
        }
    }
}

#[derive(SystemParam)]
pub struct WorldGeneration<'w> {
    terrain: ResMut<'w, MountainTerrain>,
    terraces: EventWriter<'w, TerraceAdded>,
    director: ResMut<'w, WorldDirector>,
}

impl WorldGeneration<'_> {
    fn spawn_segment(&mut self, commands: &mut Commands, mode: GameMode) {
        let director = &mut *self.director;
        let d0 = director.next_d;
        let seg = director.seg_count;
        director.seg_count += 1;

        let d_mod = d0.rem_euclid(TOUR_DISTANCE);
        let want_palace = match mode {
            GameMode::ResortTour => d0 >= PALACE_DISTANCE - 40.0 && !director.palace_spawned,
            GameMode::EndlessCarnival => {
                (PALACE_DISTANCE - 60.0..=PALACE_DISTANCE + 40.0).contains(&d_mod)
            }
        };
        let first_pad = self.terrain.terraces.len();
        let segment = Segment {
            commands,
            terrain: &mut self.terrain,
            rng: &mut director.rng,
            d0,
        };
        // Leave a short gap after the opening arch and the palace plaza.
        let (len, gap) = if seg == 0 {
            segment.opening();
            (80.0, 5.0)
        } else if want_palace {
            director.palace_spawned = true;
            segment.palace();
            (130.0, 10.0)
        } else {
            (segment.spawn_zone(seg), 0.0)
        };

        for pad in &self.terrain.terraces[first_pad..] {
            self.terraces.send(TerraceAdded(*pad));
        }
        spawn_scenic_edges(commands, &self.terrain, d0, len, &mut director.rng);
        director.next_d += len + gap;
    }
}

pub fn stream_world_segments(
    mut commands: Commands,
    state: Res<State<AppState>>,
    session: Res<GameSession>,
    mut generation: WorldGeneration,
    ball_q: Query<&Snowball>,
    world_q: Query<(Entity, &WorldEntity, &Transform)>,
) {
    if !matches!(
        *state.get(),
        AppState::Menu | AppState::Playing | AppState::FinaleClimax
    ) {
        return;
    }
    let player_d = ball_q.get_single().map(|b| b.d).unwrap_or(0.0);
    while generation.director.next_d < player_d + SPAWN_AHEAD {
        generation.spawn_segment(&mut commands, session.mode);
    }

    let cutoff = player_d - DESPAWN_BEHIND;
    for (ent, we, tf) in &world_q {
        // Skiers move downhill, so a passed spawn point does not mean a passed skier.
        if we.spawn_d.max(-tf.translation.z) < cutoff {
            commands.entity(ent).despawn_recursive();
        }
    }
    generation.terrain.prune_behind(cutoff);
}

pub fn clear_world_entities(commands: &mut Commands, world_q: &Query<Entity, With<WorldEntity>>) {
    for ent in world_q {
        commands.entity(ent).despawn_recursive();
    }
}

#[cfg(test)]
#[test]
fn only_endless_carnival_repeats_the_palace_on_the_second_lap() {
    for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
        let mut app = App::new();
        app.add_event::<TerraceAdded>()
            .init_resource::<MountainTerrain>()
            .init_resource::<WorldDirector>()
            .add_systems(
                Update,
                move |mut commands: Commands, mut generation: WorldGeneration| {
                    while generation.director.next_d < 2.0 * TOUR_DISTANCE {
                        let start = generation.director.next_d;
                        generation.spawn_segment(&mut commands, mode);
                        assert!(generation.director.next_d > start);
                    }
                },
            );
        app.update();

        let world = app.world_mut();
        let mut palaces = world
            .query::<(&WorldEntity, &Destructible)>()
            .iter(world)
            .filter(|(_, property)| property.is_finale_palace)
            .map(|(entity, _)| entity.spawn_d)
            .collect::<Vec<_>>();
        palaces.sort_by(f32::total_cmp);
        match mode {
            GameMode::ResortTour => assert_eq!(palaces, [5245.0]),
            GameMode::EndlessCarnival => assert_eq!(palaces, [5245.0, 10567.0]),
        }
    }
}
