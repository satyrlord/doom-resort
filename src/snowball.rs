//! Roll, steer, jump, slam, and process tier changes.
mod avalanche;
pub use avalanche::Avalanche;
use avalanche::Cycle;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::config::{
    BRAKE_MIN_SPEED, MAX_RADIUS, PISTE_HALF_WIDTH, RAM_BONUS_SPEED, RAM_DRAIN_RATE,
    RAM_MAX_STAMINA, RAM_RECHARGE_RATE, START_RADIUS, base_crush_tier, effective_crush_tier,
    oversize_bounce_radius,
};
use crate::state::{
    AppState, DriveInput, GameClock, GameMode, GameSession, GroundSlamWaveEvent, RumbleEvent,
    RunNotice, RunStats, ScreenShakeEvent, SnowBurstEvent, SoundCue, TierUpEvent,
};
use crate::terrain::MountainTerrain;

#[derive(Component)]
pub struct Snowball {
    pub x: f32,
    pub y: f32,
    pub d: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,
    pub radius: f32,
    pub grounded: bool,
    pub just_landed: bool,
    pub airborne_time: f32,
    pub slamming: bool,
    pub ramming: bool,
    pub ram_stamina: f32,
    pub scooping: bool,
    pub braking: bool,
    pub bounce_cooldown: f32,
    ram_needs_release: bool,
    cycle: Cycle,
}

impl Default for Snowball {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: START_RADIUS,
            d: 0.0,
            vx: 0.0,
            vy: 0.0,
            speed: GameMode::default().cruise(0.0),
            radius: START_RADIUS,
            grounded: true,
            just_landed: false,
            airborne_time: 0.0,
            slamming: false,
            ramming: false,
            ram_stamina: RAM_MAX_STAMINA,
            scooping: false,
            braking: false,
            bounce_cooldown: 0.0,
            ram_needs_release: false,
            cycle: Cycle::Charging { ready_at: 0.0 },
        }
    }
}

impl Snowball {
    /// Return true only on the first frame of a new burst.
    fn update_ram(&mut self, pressure: f32, dt: f32) -> bool {
        let held = pressure > 0.25;
        if !held {
            self.ram_needs_release = false;
        }
        let was_ramming = self.ramming;
        self.ramming = held && !self.ram_needs_release && self.ram_stamina > 0.0;
        if self.ramming {
            self.ram_stamina = (self.ram_stamina - RAM_DRAIN_RATE * pressure * dt).max(0.0);
            self.ram_needs_release = self.ram_stamina == 0.0;
        } else {
            self.ram_stamina = (self.ram_stamina + RAM_RECHARGE_RATE * dt).min(RAM_MAX_STAMINA);
        }
        self.ramming && !was_ramming
    }

    pub fn effective_tier(&self) -> u8 {
        if self.avalanche().is_some() {
            5
        } else {
            effective_crush_tier(self.radius, self.ramming)
        }
    }

    pub(crate) fn collect_snow(&mut self, amount: f32) {
        if matches!(self.cycle, Cycle::Charging { .. }) {
            self.radius = (self.radius + amount).min(MAX_RADIUS);
        }
    }

    pub fn scoop_radius(&self) -> f32 {
        if self.scooping {
            self.radius * 1.65
        } else {
            self.radius
        }
    }

    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.x, self.y, -self.d)
    }

    pub fn apply_oversize_bounce(&mut self, away_x: f32) {
        let reduced = oversize_bounce_radius(self.radius);
        if let Cycle::Recovering { ref mut target, .. } = self.cycle {
            // Recover only the snow lent to the wave. Keep the impact loss.
            *target -= self.radius - reduced;
        }
        self.radius = reduced;
        self.speed = (self.speed * 0.72).max(BRAKE_MIN_SPEED);
        let dir = if away_x.abs() < 0.05 {
            1.0
        } else {
            away_x.signum()
        };
        self.vx = dir * 10.5;
        self.bounce_cooldown = 0.55;
    }

    pub fn reset(&mut self, start_x: f32, start_y: f32) {
        *self = Self {
            x: start_x,
            y: start_y + START_RADIUS,
            ..default()
        };
    }

    pub fn stage(&mut self, mode: GameMode, x: f32, ground_y: f32, distance: f32, radius: f32) {
        *self = Self {
            x,
            y: ground_y + radius * 0.94,
            d: distance,
            speed: mode.cruise(distance),
            radius,
            ..default()
        };
    }
}

#[derive(SystemParam)]
pub struct RunProgress<'w> {
    pub session: ResMut<'w, GameSession>,
    pub stats: ResMut<'w, RunStats>,
}

impl RunProgress<'_> {
    fn update(&mut self, ball: &Snowball, dt: f32) {
        let stats = &mut self.stats;
        stats.distance_m = ball.d;
        stats.max_diameter_m = stats.max_diameter_m.max(ball.full_radius() * 2.0);
        stats.elapsed_secs += dt;
        if stats.combo_timer > 0.0 {
            stats.combo_timer = (stats.combo_timer - dt).max(0.0);
            if stats.combo_timer <= 0.0 {
                stats.combo = 0;
            }
        }
    }
}

pub fn update_ball_growth(
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut ball: Single<&mut Snowball>,
    mut progress: RunProgress,
    mut feedback: ImpactFeedback,
    mut tier_w: EventWriter<TierUpEvent>,
) {
    if !state.get().in_run() {
        return;
    }
    if ball.d >= progress.session.mode.distance() {
        ball.finish_avalanche(&terrain);
    } else {
        ball.advance_cycle();
        // Growth and the return of borrowed snow can widen a ball at the boundary.
        ball.seat_inside_piste(&terrain);
    }
    progress.stats.max_diameter_m = progress.stats.max_diameter_m.max(ball.full_radius() * 2.0);

    // A single frame can cross several tier thresholds.
    let new_tier = base_crush_tier(ball.full_radius());
    if new_tier <= progress.session.last_tier {
        return;
    }
    for tier in (progress.session.last_tier + 1)..=new_tier {
        tier_w.send(TierUpEvent { new_tier: tier });
    }
    progress.session.last_tier = new_tier;
    feedback.sound.send(SoundCue::Fanfare { grand: false });
    feedback.snow.send(SnowBurstEvent {
        origin: ball.pos(),
        velocity: Vec3::new(0.0, 6.0, -ball.speed * 0.5),
        count: 26,
        spread: 8.5,
        confetti: true,
    });
}

/// Shared channels for snowball actions, bystander reactions and property impacts.
#[derive(SystemParam)]
pub struct ImpactFeedback<'w> {
    pub sound: EventWriter<'w, SoundCue>,
    pub rumble: EventWriter<'w, RumbleEvent>,
    pub snow: EventWriter<'w, SnowBurstEvent>,
    pub notice: EventWriter<'w, RunNotice>,
}

#[derive(SystemParam)]
pub struct BallEffects<'w> {
    feedback: ImpactFeedback<'w>,
    shake: EventWriter<'w, ScreenShakeEvent>,
    wave: EventWriter<'w, GroundSlamWaveEvent>,
}

impl Snowball {
    fn settle(&mut self, terrain: &MountainTerrain, dt: f32) {
        self.speed = 0.0;
        self.vx = 0.0;
        self.ramming = false;
        self.braking = false;
        self.scooping = false;
        self.slamming = false;
        let ground = terrain.height_at(self.x, self.d) + self.radius * 0.94;
        self.vy -= 22.0 * dt;
        self.y = (self.y + self.vy * dt).max(ground);
        if self.y <= ground {
            self.grounded = true;
            self.vy = 0.0;
            self.airborne_time = 0.0;
        }
    }

    fn apply_controls(&mut self, input: &DriveInput, dt: f32, effects: &mut BallEffects) {
        self.bounce_cooldown = (self.bounce_cooldown - dt).max(0.0);
        self.braking = input.brake > 0.15;
        self.scooping = input.scoop_held;
        self.step_avalanche(input.avalanche_pressed, dt, effects);

        if self.update_ram(input.ram, dt) {
            effects.feedback.sound.send(SoundCue::RamBurst);
            effects.feedback.rumble.send(RumbleEvent {
                strong: 0.22,
                weak: 0.45,
                duration_secs: 0.18,
            });
        }
    }

    fn update_speed(&mut self, input: &DriveInput, dt: f32, mode: GameMode) {
        let base_cruise = mode.cruise(self.d);
        let target_speed = if self.ramming {
            base_cruise + RAM_BONUS_SPEED * input.ram
        } else if self.braking {
            base_cruise + (BRAKE_MIN_SPEED - base_cruise) * input.brake
        } else {
            base_cruise
        };
        let speed_resp = if self.ramming { 4.2 } else { 2.4 };
        self.speed += (target_speed - self.speed) * (1.0 - (-speed_resp * dt).exp());
    }

    fn steer(&mut self, input: &DriveInput, dt: f32, terrain: &MountainTerrain) {
        let size_drag = 1.0 + (self.radius - START_RADIUS) * 0.11;
        let brake_agility = if self.braking { 1.45 } else { 1.0 };
        let air_ctrl = if self.grounded { 1.0 } else { 0.58 };
        let steer_accel = (44.0 * brake_agility * air_ctrl) / size_drag;
        let max_vx = (19.0 * brake_agility) / (1.0 + (self.radius - START_RADIUS) * 0.06);

        self.vx += input.steer * steer_accel * dt;
        if input.steer.abs() < 0.08 && self.grounded {
            self.vx *= (-4.5 * dt).exp();
        }
        // The last four metres of the piste gently push the ball inwards.
        let cx = terrain.center_x(self.d);
        let u = self.x - cx;
        let excess = u.abs() + self.radius - (PISTE_HALF_WIDTH - 4.0);
        if excess > 0.0 {
            self.vx -= u.signum() * (14.0 + excess * 4.5) * dt;
        }
        self.vx = self.vx.clamp(-max_vx, max_vx);
        self.d = (self.d + self.speed * dt).min(terrain.mode.distance());
        let next_center = terrain.center_x(self.d);
        // Follow the line of the piste. Steering and bounce change the lateral offset.
        self.x += self.vx * dt + (next_center - cx) * 0.92;
    }

    /// Slide along the boundary without losing downhill speed, snow or steering away from it.
    pub(crate) fn stay_on_piste(&mut self, center: f32) -> bool {
        let offset = self.x - center;
        let limit = PISTE_HALF_WIDTH - self.radius;
        if offset.abs() < limit {
            return false;
        }
        self.x = center + offset.signum() * limit;
        if self.vx * offset > 0.0 {
            self.vx = 0.0;
        }
        true
    }

    pub(crate) fn seat_inside_piste(&mut self, terrain: &MountainTerrain) {
        if self.stay_on_piste(terrain.center_x(self.d)) {
            let floor = terrain.ground_with_ramps(self.x, self.d).0 + self.radius * 0.94;
            self.y = if self.grounded {
                floor
            } else {
                self.y.max(floor)
            };
        }
    }

    pub(crate) fn finish_avalanche(&mut self, terrain: &MountainTerrain) {
        self.end_avalanche();
        let shifted = self.stay_on_piste(terrain.center_x(self.d));
        let floor = terrain.ground_with_ramps(self.x, self.d).0 + self.radius * 0.94;
        if self.grounded {
            self.y = floor;
        } else if shifted {
            self.y = self.y.max(floor);
        }
    }

    fn hop_or_slam(&mut self, grade: f32, effects: &mut BallEffects) {
        if self.grounded {
            self.grounded = false;
            self.airborne_time = 0.0;
            self.slamming = false;
            self.vy = (-self.speed * grade) + 12.6;
            effects.feedback.sound.send(SoundCue::Hop);
            effects.feedback.rumble.send(RumbleEvent {
                strong: 0.20,
                weak: 0.35,
                duration_secs: 0.12,
            });
            effects.feedback.snow.send(SnowBurstEvent {
                origin: Vec3::new(self.x, self.y - self.radius * 0.7, -self.d),
                velocity: Vec3::new(self.vx * 0.4, 3.0, -self.speed * 0.3),
                count: 14,
                spread: 3.5,
                confetti: false,
            });
        } else if !self.slamming && self.airborne_time > 0.12 {
            self.slamming = true;
            self.vy = -34.0;
        }
    }

    fn follow_ground(&mut self, target_y: f32, ramp_grade: Option<f32>, dt: f32, mode: GameMode) {
        let slope_vy = (target_y - self.y) / dt.max(0.001);
        let launch_check = self.y + self.vy * dt - 10.0 * dt * dt;
        if let Some(grade) = ramp_grade {
            // Use the grade. A side entry steps up onto the deck within one frame.
            self.y = target_y;
            self.vy = self.speed * grade + if self.speed > 10.0 { 2.2 } else { 0.0 };
        } else if launch_check > target_y + 0.65 && self.vy > 1.0 {
            self.grounded = false;
            self.airborne_time = 0.0;
            self.y = launch_check;
        } else {
            self.y = target_y;
            self.vy = slope_vy.clamp(-30.0, 26.0);
        }
        // Gradual natural snow pickup while rolling
        let growth = 10.08 * self.speed / mode.distance() / self.radius.powf(0.45);
        self.collect_snow(growth * dt);
    }

    fn fall(
        &mut self,
        grade: f32,
        ground_y: f32,
        target_y: f32,
        dt: f32,
        effects: &mut BallEffects,
    ) {
        self.airborne_time += dt;
        let grav = if self.slamming { 48.0 } else { 22.0 };
        self.vy -= grav * dt;
        self.y += self.vy * dt;
        if self.y <= target_y {
            let impact_v = (self.vy + self.speed * grade).abs();
            self.just_landed = true;
            self.y = target_y;
            self.grounded = true;
            self.vy = -self.speed * grade;
            if self.slamming || (self.airborne_time > 0.72 && impact_v > 10.0) {
                self.emit_shockwave(ground_y, effects);
            }
            self.slamming = false;
            self.airborne_time = 0.0;
        }
    }

    fn emit_shockwave(&self, ground_y: f32, effects: &mut BallEffects) {
        let wave_r = self.radius * 3.0 + 4.8;
        effects.wave.send(GroundSlamWaveEvent {
            origin: Vec3::new(self.x, ground_y + 0.15, -self.d),
            max_radius: wave_r,
        });
        effects.feedback.sound.send(SoundCue::GroundSlam);
        effects.feedback.rumble.send(RumbleEvent {
            strong: 0.78,
            weak: 0.55,
            duration_secs: 0.30,
        });
        effects.shake.send(ScreenShakeEvent { strength: 0.68 });
        effects.feedback.snow.send(SnowBurstEvent {
            origin: Vec3::new(self.x, ground_y + 0.4, -self.d),
            velocity: Vec3::new(0.0, 5.5, -self.speed * 0.25),
            count: 34,
            spread: 11.5,
            confetti: false,
        });
        if self.slamming {
            effects.feedback.notice.send(RunNotice::Slam);
        }
    }
}

pub fn step_snowball_physics(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    input: Res<DriveInput>,
    terrain: Res<MountainTerrain>,
    mut progress: RunProgress,
    mut effects: BallEffects,
    mut ball: Single<&mut Snowball>,
) {
    if !state.get().in_run() {
        return;
    }
    ball.just_landed = false;
    if *state.get() == AppState::FinaleClimax {
        ball.settle(&terrain, clock.delta_secs);
        return;
    }
    let dt = clock.delta_secs;
    ball.apply_controls(&input, dt, &mut effects);
    ball.update_speed(&input, dt, terrain.mode);
    ball.steer(&input, dt, &terrain);
    ball.recover_snow();
    let center = terrain.center_x(ball.d);
    ball.stay_on_piste(center);
    let grade = terrain.grade(ball.d);
    if input.hop_pressed {
        ball.hop_or_slam(grade, &mut effects);
    }

    let (ground_y, ramp_grade) = terrain.ground_with_ramps(ball.x, ball.d);
    let target_y = ground_y + ball.radius * 0.94;
    if ball.grounded {
        ball.follow_ground(target_y, ramp_grade, dt, terrain.mode);
    } else {
        ball.fall(grade, ground_y, target_y, dt, &mut effects);
    }

    progress.update(&ball, dt);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depleted_ram_requires_release_even_after_recharge() {
        for fps in [30, 60, 120] {
            for pressure in [1.0, 0.5] {
                let mut ball = Snowball::default();
                let dt = 1.0 / fps as f32;
                let bursts = (0..12 * fps)
                    .filter(|_| ball.update_ram(pressure, dt))
                    .count();
                assert_eq!(bursts, 1);
                assert!(!ball.ramming);
                assert_eq!(ball.ram_stamina, RAM_MAX_STAMINA);
                assert!(!ball.update_ram(0.0, dt));
                assert!(ball.update_ram(pressure, dt));
                assert_eq!(ball.effective_tier(), 2);
            }
        }
    }
}
