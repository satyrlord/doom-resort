pub use crate::routes::GameMode;
use bevy::prelude::*;
use std::collections::BTreeMap;

use crate::config::COMBO_TIMEOUT;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
    Paused,
    FinaleClimax,
    Report,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemCategory {
    Vehicle,
    Building,
    Landmark,
    Nature,
    Prop,
    Gondola,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmashSfxKind {
    Wood,
    Glass,
    Concrete,
    Car,
    Tree,
}

#[derive(Resource, Clone, Debug)]
pub struct GameSession {
    pub mode: GameMode,
    pub finale_timer: f32,
    pub ski_school_hits: u32,
    pub last_tier: u8,
}

impl AppState {
    pub fn in_run(self) -> bool {
        matches!(self, Self::Playing | Self::FinaleClimax)
    }
}

impl Default for GameSession {
    fn default() -> Self {
        Self {
            mode: GameMode::default(),
            finale_timer: 0.0,
            ski_school_hits: 0,
            last_tier: 1,
        }
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub struct RunStats {
    pub score: u64,
    pub total_lei: u64,
    pub bystanders_tumbled: u32,
    pub hats_knocked_off: u32,
    pub max_diameter_m: f32,
    pub combo: u32,
    pub combo_timer: f32,
    pub max_combo: u32,
    pub distance_m: f32,
    pub elapsed_secs: f32,
    pub town_hall_crushed: bool,
    pub itemized: BTreeMap<&'static str, (u32, u64)>,
}

impl RunStats {
    pub fn multiplier(&self) -> f32 {
        1.0 + (self.combo.min(80) as f32) * 0.08
    }

    pub fn record_property(&mut self, name: &'static str, lei: u64, base_score: u64) -> u64 {
        self.record_hit(name, lei, base_score, 1)
    }

    /// Trees appear in the report but never start, refresh or multiply a combo.
    pub(crate) fn record_tree(&mut self, name: &'static str, lei: u64, points: u64) -> u64 {
        self.add_damage(name, lei);
        self.score += points;
        points
    }

    pub(crate) fn record_hit(
        &mut self,
        name: &'static str,
        lei: u64,
        base_score: u64,
        factor: u64,
    ) -> u64 {
        self.combo += 1;
        self.combo_timer = COMBO_TIMEOUT;
        self.max_combo = self.max_combo.max(self.combo);
        self.add_damage(name, lei);
        // Apply the size bonus after rounding so the same combo pays exactly twice as much.
        let gained = ((base_score as f32) * self.multiplier()).round() as u64 * factor;
        self.score += gained;
        gained
    }

    fn add_damage(&mut self, name: &'static str, lei: u64) {
        self.total_lei += lei;
        let (count, damage) = self.itemized.entry(name).or_default();
        *count += 1;
        *damage += lei;
    }

    /// The school bonus is one line of damage, not an extra hit or combo step.
    pub(crate) fn school_bonus(&mut self) -> u64 {
        const LEI: u64 = 250_000;
        self.add_damage("Ski School Cancellation", LEI);
        self.score += 1500;
        LEI
    }

    pub fn intensity(&self) -> f32 {
        let combo_part = (self.combo as f32 / 30.0).clamp(0.0, 1.0);
        let active_part = (self.combo_timer / COMBO_TIMEOUT).clamp(0.0, 1.0);
        (combo_part * 0.72 + active_part * 0.28).clamp(0.0, 1.0)
    }
}

/// Movement controls for one frame. Hop and Avalanche fire once per press.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct DriveInput {
    pub steer: f32,
    pub brake: f32,
    pub ram: f32,
    pub hop_pressed: bool,
    pub avalanche_pressed: bool,
    pub scoop_held: bool,
}

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunCommand {
    PreviewMap(GameMode),
    Start(GameMode),
    Restart,
    NextMap,
    Pause,
    Resume,
    Finish,
    MainMenu,
}

/// Sent once after the simulation has replaced a run or restored the menu.
#[derive(Event, Clone, Copy, Debug)]
pub struct WorldReset;

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCue {
    Smash(SmashSfxKind),
    BystanderBonk,
    Hop,
    GroundSlam,
    RamBurst,
    OversizeBounce,
    Fanfare { grand: bool },
}

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunNotice {
    Damage {
        name: &'static str,
        lei: u64,
        points: u64,
        kind: DamageKind,
    },
    Bounce {
        name: &'static str,
        tier: u8,
    },
    SchoolBonus(u64),
    Slam,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    Normal,
    Major,
    Landmark,
    TownHall,
}

#[derive(Event, Clone, Debug)]
pub struct TierUpEvent {
    pub new_tier: u8,
}

/// Handle scoring and the cartoon tumble together, once per bystander.
#[derive(Event, Clone, Debug)]
pub struct BystanderReactionEvent {
    pub entity: Entity,
    pub impact_origin: Vec3,
    pub impact_velocity: Vec3,
    pub is_wave: bool,
}

#[derive(Event, Clone, Debug)]
pub struct DebrisBurstEvent {
    pub model: Option<crate::world_gen::Model>,
    /// Loose fittings use the original pose, including the building's yaw.
    pub source: Transform,
    pub burst_height: f32,
    pub velocity: Vec3,
    pub count: u32,
    pub kind: SmashSfxKind,
    pub scale: f32,
}

#[derive(Event, Clone, Debug)]
pub struct ScreenShakeEvent {
    pub strength: f32,
}

#[derive(Event, Clone, Debug)]
pub struct GroundSlamWaveEvent {
    pub origin: Vec3,
    pub max_radius: f32,
}

#[derive(Event, Clone, Debug)]
pub struct SnowBurstEvent {
    pub origin: Vec3,
    pub velocity: Vec3,
    pub count: u32,
    pub spread: f32,
    pub confetti: bool,
}

#[derive(Event, Clone, Debug)]
pub struct TrophyAttachEvent {
    pub kind_index: u8,
}

#[derive(Event, Clone, Copy, Debug)]
pub struct RumbleEvent {
    pub strong: f32,
    pub weak: f32,
    pub duration_secs: f32,
}

/// Animation phases and movement share a clock that stops in Pause.
#[derive(Resource, Default)]
pub struct GameClock {
    pub delta_secs: f32,
    pub elapsed_secs: f32,
}

impl GameClock {
    pub fn ball_delta(&self, state: AppState) -> f32 {
        if state == AppState::FinaleClimax {
            self.delta_secs * 0.42
        } else {
            self.delta_secs
        }
    }
}
