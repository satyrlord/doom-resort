//! Renderer-independent Doom Resort simulation.
//!
//! Add `SimulationPlugin` after Bevy's time and state plugins. Supply one
//! `DriveInput` per frame and send `RunCommand` events from the controls.
//! Consumers can read state and events in `GameSet::Present`.

pub mod bystanders;
pub mod config;
pub mod content;
pub mod destructibles;
pub mod hosts;
pub mod routes;
pub mod scores;
pub mod snowball;
pub mod state;
pub mod terrain;
pub mod world_gen;

use bevy::{ecs::system::SystemParam, prelude::*};
use bystanders::{handle_bystander_reactions, update_bystanders_and_collisions};
use destructibles::{
    WorldEntity, resolve_destructible_collisions, update_gondolas, update_remnants,
};
use snowball::{Snowball, step_snowball_physics, update_ball_growth};
use state::*;
use terrain::MountainTerrain;
use world_gen::{WorldDirector, clear_world_entities, stream_world_segments};

/// Resolve contacts downhill, then left to right. Adding a visual component can
/// reorder a Bevy query, but must never reassign combo points or random draws.
fn impact_order(a: Vec3, b: Vec3) -> std::cmp::Ordering {
    b.z.total_cmp(&a.z)
        .then_with(|| a.x.total_cmp(&b.x))
        .then_with(|| a.y.total_cmp(&b.y))
}

#[derive(Clone, Copy)]
struct Contact {
    position: Vec3,
    points: u64,
    lei: u64,
    name: &'static str,
}

impl Contact {
    fn compare(&self, other: &Self) -> std::cmp::Ordering {
        impact_order(self.position, other.position)
            .then_with(|| self.points.cmp(&other.points))
            .then_with(|| self.lei.cmp(&other.lei))
            .then_with(|| self.name.cmp(other.name))
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    Input,
    Controls,
    Reset,
    Simulate,
    Present,
}

/// Supply a seed for repeatable test runs. Normal play selects a new seed on every start.
#[derive(Default)]
pub struct SimulationPlugin {
    pub seed: Option<u32>,
}

#[derive(Resource)]
struct RunSeed(Option<u32>);

/// Impacts must not advance the generator that lays out the course.
#[derive(Resource, Deref, DerefMut)]
struct ImpactRng(rand::rngs::StdRng);

impl ImpactRng {
    fn new(seed: u32) -> Self {
        use rand::SeedableRng;
        Self(rand::rngs::StdRng::seed_from_u64(
            u64::from(seed) + (1 << 32),
        ))
    }
}

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        use GameSet::*;
        app.init_state::<AppState>()
            .init_resource::<GameSession>()
            .init_resource::<RunStats>()
            .init_resource::<content::MapBook>()
            .init_resource::<MountainTerrain>()
            .init_resource::<WorldDirector>()
            .init_resource::<DriveInput>()
            .init_resource::<GameClock>()
            .insert_resource(RunSeed(self.seed))
            .insert_resource(ImpactRng::new(config::MENU_SEED))
            .add_event::<RunCommand>()
            .add_event::<WorldReset>()
            .add_event::<RunNotice>()
            .add_event::<SoundCue>()
            .add_event::<RumbleEvent>()
            .add_event::<TierUpEvent>()
            .add_event::<BystanderReactionEvent>()
            .add_event::<DebrisBurstEvent>()
            .add_event::<ScreenShakeEvent>()
            .add_event::<GroundSlamWaveEvent>()
            .add_event::<SnowBurstEvent>()
            .add_event::<TrophyAttachEvent>()
            .configure_sets(Update, (Input, Controls, Reset, Simulate, Present).chain())
            .add_systems(Startup, |mut commands: Commands| {
                commands.spawn(Snowball::default());
            })
            .add_systems(
                Update,
                (advance_clock, apply_commands).chain().in_set(Reset),
            )
            .add_systems(
                Update,
                (
                    step_snowball_physics,
                    stream_world_segments,
                    update_gondolas,
                    resolve_destructible_collisions,
                    update_bystanders_and_collisions,
                    handle_bystander_reactions,
                    update_ball_growth,
                    update_remnants,
                )
                    .chain()
                    .in_set(Simulate),
            )
            .add_systems(PostUpdate, finish_run)
            .add_systems(OnEnter(AppState::FinaleClimax), celebrate)
            .add_systems(
                OnEnter(AppState::Report),
                |mut ball: Single<&mut Snowball>, terrain: Res<MountainTerrain>| {
                    // Finish Run can cut a paused wave short.
                    ball.finish_avalanche(&terrain);
                },
            )
            .add_systems(
                Update,
                celebration_bursts
                    .in_set(GameSet::Simulate)
                    .after(step_snowball_physics)
                    .run_if(in_state(AppState::FinaleClimax)),
            );
    }
}

#[derive(SystemParam)]
struct RunWorld<'w, 's> {
    commands: Commands<'w, 's>,
    seed: Res<'w, RunSeed>,
    impacts: ResMut<'w, ImpactRng>,
    terrain: ResMut<'w, MountainTerrain>,
    director: ResMut<'w, WorldDirector>,
    clock: ResMut<'w, GameClock>,
    ball: Single<'w, &'static mut Snowball>,
    entities: Query<'w, 's, Entity, With<WorldEntity>>,
    resets: EventWriter<'w, WorldReset>,
}

impl RunWorld<'_, '_> {
    fn reset(&mut self, mode: GameMode, seed: u32) {
        clear_world_entities(&mut self.commands, &self.entities);
        *self.terrain = MountainTerrain::new(mode);
        *self.director = WorldDirector::new(seed);
        *self.impacts = ImpactRng::new(seed);
        *self.clock = GameClock::default();
        let x = self.terrain.center_x(0.0);
        self.ball.reset(x, self.terrain.height_at(x, 0.0));
        self.ball.speed = mode.cruise(0.0);
        self.resets.send(WorldReset);
    }
}

fn apply_commands(
    mut world: RunWorld,
    mut commands: EventReader<RunCommand>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut session: ResMut<GameSession>,
    mut stats: ResMut<RunStats>,
) {
    let current = *state.get();
    let command = commands.read().last().copied();
    if let Some(mode) = command.and_then(|cmd| start_mode(cmd, current, session.mode)) {
        *session = GameSession { mode, ..default() };
        *stats = RunStats::default();
        let seed = world.seed.0.unwrap_or_else(rand::random);
        world.reset(mode, seed);
        next.set(AppState::Playing);
    } else if let Some(mode) = preview_mode(current, state.is_changed(), command, session.mode) {
        *session = GameSession { mode, ..default() };
        *stats = RunStats::default();
        world.reset(session.mode, config::MENU_SEED);
    } else if let Some(command) = command {
        navigate(current, command, &mut next);
    }
}

fn preview_mode(
    state: AppState,
    entered: bool,
    command: Option<RunCommand>,
    current: GameMode,
) -> Option<GameMode> {
    match (state, command) {
        (AppState::Menu, Some(RunCommand::PreviewMap(mode))) if mode != current => Some(mode),
        (AppState::Menu, _) if entered => Some(current),
        _ => None,
    }
}

fn start_mode(command: RunCommand, state: AppState, mode: GameMode) -> Option<GameMode> {
    match (command, state) {
        (RunCommand::Start(selected), AppState::Menu) => Some(selected),
        (RunCommand::Restart, AppState::Paused | AppState::Report) => Some(mode),
        (RunCommand::NextMap, AppState::Report) => {
            Some(GameMode::ALL[(mode as usize + 1) % GameMode::ALL.len()])
        }
        _ => None,
    }
}

fn navigate(state: AppState, command: RunCommand, next: &mut NextState<AppState>) {
    match (state, command) {
        (AppState::Playing, RunCommand::Pause) => next.set(AppState::Paused),
        (AppState::Paused, RunCommand::Resume) => next.set(AppState::Playing),
        (AppState::Paused, RunCommand::Finish) => next.set(AppState::Report),
        (AppState::Report | AppState::Paused, RunCommand::MainMenu) => next.set(AppState::Menu),
        _ => {}
    }
}

fn advance_clock(time: Res<Time>, state: Res<State<AppState>>, mut clock: ResMut<GameClock>) {
    clock.delta_secs = if *state.get() == AppState::Paused {
        0.0
    } else {
        time.delta_secs().min(0.05)
    };
    clock.elapsed_secs += clock.delta_secs;
}

/// Crossing the line takes priority over a pause on the same frame.
fn finish_run(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    mut session: ResMut<GameSession>,
    stats: Res<RunStats>,
    mut next: ResMut<NextState<AppState>>,
) {
    match state.get() {
        AppState::Playing if stats.distance_m >= session.mode.distance() => {
            if stats.town_hall_crushed {
                session.finale_timer = config::CELEBRATION_SECS;
                next.set(AppState::FinaleClimax);
            } else {
                next.set(AppState::Report);
            }
        }
        AppState::FinaleClimax => {
            session.finale_timer -= clock.delta_secs;
            if session.finale_timer <= 0.0 {
                next.set(AppState::Report);
            }
        }
        _ => {}
    }
}

fn celebrate(mut sound: EventWriter<SoundCue>) {
    sound.send(SoundCue::Fanfare { grand: true });
}

fn celebration_bursts(
    state: Res<State<AppState>>,
    ball: Single<&Snowball>,
    session: Res<GameSession>,
    mut previous: Local<Option<u32>>,
    mut bursts: EventWriter<SnowBurstEvent>,
) {
    if state.is_changed() {
        *previous = None;
    }
    // Alternate fountains across the square. Keep the last flight visible up to Report.
    let elapsed = config::CELEBRATION_SECS - session.finale_timer;
    let beat = (elapsed / 0.53).floor() as u32;
    if previous.replace(beat) == Some(beat) {
        return;
    }
    for side in [-1.0, 1.0] {
        let row = if beat.is_multiple_of(2) { -5.0 } else { 6.0 };
        bursts.send(SnowBurstEvent {
            origin: ball.pos() + Vec3::new(side * 13.0, -ball.radius * 0.65, row),
            velocity: Vec3::new(-side * 4.0, 9.0, -row * 0.6),
            count: 48,
            spread: 7.0,
            confetti: true,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{AppState, Snowball, WorldDirector, WorldEntity};
    mod common;
    mod scores;
    mod simulation;
}
