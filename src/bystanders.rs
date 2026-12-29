//! Resort crowds. Only the reaction system starts a tumble and awards points.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use crate::snowball::{ImpactFeedback, RunProgress, Snowball};
use crate::state::{
    AppState, BystanderReactionEvent, DamageKind, GameClock, GroundSlamWaveEvent, RumbleEvent,
    RunNotice, SnowBurstEvent, SoundCue, TrophyAttachEvent,
};
use crate::terrain::MountainTerrain;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuestSize {
    Small,
    Big,
}

impl GuestSize {
    fn label(self, big: &'static str, small: &'static str) -> &'static str {
        match self {
            Self::Big => big,
            Self::Small => small,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BystanderKind {
    Skier(GuestSize),
    Sledder,
    Bobsledder,
    Cop,
    Walker(GuestSize),
    Onlooker(GuestSize),
    IndoorTourist(GuestSize),
}

impl BystanderKind {
    pub fn is_small(self) -> bool {
        use BystanderKind::*;
        use GuestSize::Small;
        matches!(
            self,
            Skier(Small) | Walker(Small) | Onlooker(Small) | IndoorTourist(Small)
        )
    }

    pub fn contact_radius(self) -> f32 {
        if self.is_small() { 0.44 } else { 0.68 }
    }

    fn height(self) -> f32 {
        match self {
            Self::Sledder | Self::Bobsledder => 1.25,
            _ if self.is_small() => 1.32,
            _ => 1.85,
        }
    }

    fn base_points(self) -> u64 {
        match self {
            Self::Skier(_) | Self::Sledder | Self::Bobsledder => 140,
            _ => 180,
        }
    }

    fn point_factor(self) -> u64 {
        if self.is_small() { 2 } else { 1 }
    }

    fn label(self) -> &'static str {
        use BystanderKind::*;
        match self {
            Skier(size) => size.label("Resort Skier", "Small Skier"),
            Sledder => "Sledder",
            Bobsledder => "Bobsledder",
            Cop => "Traffic Cop",
            Walker(size) => size.label("Walker", "Small Walker"),
            Onlooker(size) => size.label("Onlooker", "Small Onlooker"),
            IndoorTourist(size) => size.label("Indoor Tourist", "Small Indoor Tourist"),
        }
    }

    fn pace(self) -> f32 {
        if self.is_small() { 1.6 } else { 1.0 }
    }
}

#[derive(Component)]
pub struct Bystander {
    pub kind: BystanderKind,
    pub ski_school: bool,
    pub(crate) sheltered: bool,
    pub lei_value: u64,
    pub base_x: f32,
    pub d: f32,
    pub phase: f32,
    pub speed_downhill: f32,
    pub weave_amp: f32,
    pub tumbled: bool,
    pub vel: Vec3,
    pub ang_vel: Vec3,
}

pub fn update_bystanders_and_collisions(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    ball: Single<&Snowball>,
    mut bq: Query<(Entity, &mut Transform, &mut Bystander)>,
    mut wave_r: EventReader<GroundSlamWaveEvent>,
    mut reaction_w: EventWriter<BystanderReactionEvent>,
) {
    if *state.get() != AppState::Playing {
        return;
    }
    let dt = clock.delta_secs;
    let t = clock.elapsed_secs;
    let ball = *ball;
    let waves: Vec<_> = wave_r.read().collect();
    let mut hits = Vec::new();

    for (ent, mut tf, mut b) in &mut bq {
        if b.tumbled {
            b.update_tumble(&mut tf, &terrain, dt);
            continue;
        }
        b.move_on_slope(&mut tf, &terrain, ball, t, dt);
        let pos = tf.translation;
        if let Some(is_wave) = b.hit_by(pos, ball, &waves) {
            hits.push((
                crate::Contact {
                    position: pos,
                    points: b.kind.base_points() * b.kind.point_factor(),
                    lei: b.lei_value,
                    name: b.label(),
                },
                BystanderReactionEvent {
                    entity: ent,
                    impact_origin: ball.pos(),
                    impact_velocity: Vec3::new(ball.vx, 0.0, -ball.speed),
                    is_wave,
                },
            ));
        }
    }
    hits.sort_unstable_by(|a, b| a.0.compare(&b.0));
    reaction_w.send_batch(hits.into_iter().map(|(_, hit)| hit));
}

impl Bystander {
    pub fn new(kind: BystanderKind, x: f32, d: f32, phase: f32, lei_value: u64) -> Self {
        use BystanderKind::*;
        // Even a bobsled must be catchable at the minimum braking speed.
        let (speed, weave_amp) = match kind {
            Skier(_) => (3.7 * kind.pace(), 2.8),
            Sledder => (5.0, 1.8),
            Bobsledder => (7.2, 1.0),
            Walker(_) => (0.0, 2.2),
            IndoorTourist(_) => (0.0, 0.9),
            Onlooker(_) | Cop => (0.0, 0.3),
        };
        Self {
            kind,
            ski_school: false,
            sheltered: false,
            lei_value,
            base_x: x,
            d,
            phase,
            speed_downhill: speed * (1.0 + 0.10 * phase.cos()),
            weave_amp,
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
        }
    }

    pub fn label(&self) -> &'static str {
        if self.ski_school {
            "Ski School Pupil"
        } else {
            self.kind.label()
        }
    }

    fn move_on_slope(
        &mut self,
        tf: &mut Transform,
        terrain: &MountainTerrain,
        ball: &Snowball,
        t: f32,
        dt: f32,
    ) {
        if self.speed_downhill > 0.0 {
            self.slide(tf, terrain, ball.d, t, dt);
        } else {
            self.on_foot(tf, terrain, ball, t, dt);
        }
    }

    fn hit_by(
        &mut self,
        pos: Vec3,
        ball: &Snowball,
        waves: &[&GroundSlamWaveEvent],
    ) -> Option<bool> {
        let sheltered = std::mem::take(&mut self.sheltered);
        if self.direct_hit(pos, ball) {
            return Some(ball.avalanche().is_some());
        }
        if sheltered {
            return None;
        }
        let swept = ball.avalanche().is_some_and(|wave| {
            let reach = wave.reach() + self.kind.contact_radius();
            pos.xz().distance_squared(ball.pos().xz()) <= reach * reach
        });
        let slammed = waves
            .iter()
            .any(|w| pos.xz().distance_squared(w.origin.xz()) < w.max_radius * w.max_radius);
        (swept || slammed).then_some(true)
    }

    fn direct_hit(&self, pos: Vec3, ball: &Snowball) -> bool {
        let dx = pos.x - ball.x;
        let dd = self.d - ball.d;
        let hit_r = ball.scoop_radius() + self.kind.contact_radius();
        dx * dx + dd * dd < hit_r * hit_r
            && (pos.y - ball.y).abs() < ball.radius + self.kind.height()
    }

    fn update_tumble(&mut self, tf: &mut Transform, terrain: &MountainTerrain, dt: f32) {
        self.vel.y -= 23.0 * dt;
        tf.translation += self.vel * dt;
        tf.rotate_x(self.ang_vel.x * dt);
        tf.rotate_y(self.ang_vel.y * dt);
        tf.rotate_z(self.ang_vel.z * dt);
        let floor = terrain.height_at(tf.translation.x, -tf.translation.z) + 0.35;
        if tf.translation.y < floor {
            tf.translation.y = floor;
            self.vel.y = self.vel.y.abs() * 0.48;
            self.vel.x *= 0.80;
            self.vel.z *= 0.80;
        }
    }

    fn slide(
        &mut self,
        tf: &mut Transform,
        terrain: &MountainTerrain,
        ball_d: f32,
        t: f32,
        dt: f32,
    ) {
        if self.d - ball_d < 160.0 && self.d > ball_d - 20.0 {
            let next = self.d + self.speed_downhill * dt;
            self.base_x += terrain.center_x(next) - terrain.center_x(self.d);
            self.d = next;
        }
        *tf = self.rider_pose(terrain, t);
    }

    pub(crate) fn rider_pose(&self, terrain: &MountainTerrain, t: f32) -> Transform {
        let phase = t * 1.15 * self.kind.pace() + self.phase;
        let x = self.skirt_ramps(terrain, self.base_x + phase.sin() * self.weave_amp);
        let yaw = phase.cos() * 0.35;
        let (dx, dd) = yaw.sin_cos();
        let drop = terrain.height_at(x - dx, self.d - dd) - terrain.height_at(x + dx, self.d + dd);
        Transform::from_xyz(x, terrain.height_at(x, self.d), -self.d).with_rotation(
            Quat::from_rotation_y(std::f32::consts::PI - yaw)
                * Quat::from_rotation_x(drop.atan2(2.0)),
        )
    }

    fn skirt_ramps(&self, terrain: &MountainTerrain, x: f32) -> f32 {
        for ramp in &terrain.ramps {
            let gap = (ramp.d_start - self.d).max(self.d - ramp.d_start - ramp.length);
            if gap >= 16.0 {
                continue;
            }
            // Choose one side from the rider's lane, independent of the weave.
            let middle = ramp.d_start + ramp.length * 0.5;
            let lane = self.base_x - terrain.center_x(self.d) + terrain.center_x(middle);
            let side = (lane - ramp.x).signum();
            let shift = (ramp.half_w + 1.2 - (x - ramp.x) * side).max(0.0);
            let t = ((16.0 - gap) / 14.0).min(1.0);
            return x + side * shift * t * t * (3.0 - 2.0 * t);
        }
        x
    }

    fn on_foot(
        &mut self,
        tf: &mut Transform,
        terrain: &MountainTerrain,
        ball: &Snowball,
        t: f32,
        dt: f32,
    ) {
        let pace = self.kind.pace();
        let phase = t * pace + self.phase;
        let dx = tf.translation.x - ball.x;
        let startled = (0.0..14.0).contains(&(self.d - ball.d)) && dx.abs() < 12.0;
        if startled {
            self.base_x += dx.signum() * 1.3 * pace * dt;
        }
        let x = self.base_x + phase.sin() * self.weave_amp;
        let bob = (t * pace * 6.5 + self.phase).sin().abs() * if startled { 0.22 } else { 0.06 };
        tf.translation = Vec3::new(x, terrain.height_at(x, self.d) + bob, -self.d);
        if startled {
            let yaw = (ball.x - x).atan2(self.d - ball.d);
            tf.rotation = Quat::from_rotation_y(yaw)
                * Quat::from_rotation_z((t * 18.0 + self.phase).sin() * 0.16);
        } else {
            tf.rotation = self.idle_pose(t, phase);
        }
    }

    fn idle_pose(&self, t: f32, phase: f32) -> Quat {
        match self.kind {
            BystanderKind::Walker(_) => Quat::from_rotation_y(phase.cos().atan2(0.12)),
            BystanderKind::Cop => {
                Quat::from_rotation_y(self.phase.sin() * 0.45)
                    * Quat::from_rotation_z((t * 4.5 + self.phase).sin() * 0.14)
            }
            _ => Quat::from_rotation_y(self.phase.sin() * 0.75),
        }
    }

    fn tumble(&mut self, x: f32, ev: &BystanderReactionEvent, rng: &mut impl Rng) {
        self.tumbled = true;

        let side = if x >= ev.impact_origin.x { 1.0 } else { -1.0 };
        let up_boost = if ev.is_wave {
            13.5
        } else {
            rng.gen_range(8.5..14.0)
        };
        self.vel = Vec3::new(
            ev.impact_velocity.x * 0.65 + side * rng.gen_range(4.5..10.5),
            up_boost,
            ev.impact_velocity.z * rng.gen_range(0.85..1.35),
        );
        self.ang_vel = Vec3::new(
            rng.gen_range(-10.0..10.0),
            rng.gen_range(-9.0..9.0),
            rng.gen_range(-10.0..10.0),
        );
    }
}

#[derive(SystemParam)]
pub(crate) struct BystanderEffects<'w> {
    rng: ResMut<'w, crate::ImpactRng>,
    feedback: ImpactFeedback<'w>,
    trophy: EventWriter<'w, TrophyAttachEvent>,
}

impl BystanderEffects<'_> {
    fn ski_school_hit(&mut self, progress: &mut RunProgress) {
        let session = &mut progress.session;
        session.ski_school_hits += 1;
        if session.ski_school_hits == 7 {
            let bonus = progress.stats.school_bonus();
            self.feedback.notice.send(RunNotice::SchoolBonus(bonus));
            self.feedback.sound.send(SoundCue::Fanfare { grand: false });
        }
    }

    fn bonk(&mut self, b: &Bystander, pos: Vec3, ev: &BystanderReactionEvent, gained: u64) {
        self.feedback.sound.send(SoundCue::BystanderBonk);
        self.feedback.rumble.send(RumbleEvent {
            strong: 0.16,
            weak: 0.24,
            duration_secs: 0.08,
        });
        self.feedback.snow.send(SnowBurstEvent {
            origin: pos + Vec3::Y * 0.9,
            velocity: Vec3::new(ev.impact_velocity.x * 0.4, 3.5, ev.impact_velocity.z * 0.5),
            count: 6,
            spread: 2.2,
            confetti: false,
        });

        if self.rng.gen_bool(0.18) {
            self.trophy.send(TrophyAttachEvent {
                kind_index: u8::from(!matches!(b.kind, BystanderKind::Skier(_))),
            });
        }

        if !b.ski_school || self.rng.gen_bool(0.4) {
            self.feedback.notice.send(RunNotice::Damage {
                name: b.label(),
                lei: b.lei_value,
                points: gained,
                kind: DamageKind::Normal,
            });
        }
    }
}

pub(crate) fn handle_bystander_reactions(
    mut events: EventReader<BystanderReactionEvent>,
    mut bq: Query<(&Transform, &mut Bystander)>,
    mut ball_q: Query<&mut Snowball>,
    mut progress: RunProgress,
    mut effects: BystanderEffects,
) {
    for ev in events.read() {
        let Ok((tf, mut b)) = bq.get_mut(ev.entity) else {
            continue;
        };
        if b.tumbled {
            continue;
        }

        b.tumble(tf.translation.x, ev, &mut effects.rng.0);
        progress.stats.bystanders_tumbled += 1;
        if effects.rng.gen_bool(0.68) {
            progress.stats.hats_knocked_off += 1;
        }
        let gained = progress.stats.record_hit(
            b.label(),
            b.lei_value,
            b.kind.base_points(),
            b.kind.point_factor(),
        );

        if let Ok(mut ball) = ball_q.get_single_mut() {
            ball.collect_snow(0.018);
            ball.ram_stamina = (ball.ram_stamina + 0.14).min(crate::config::RAM_MAX_STAMINA);
        }

        if b.ski_school {
            effects.ski_school_hit(&mut progress);
        }
        effects.bonk(&b, tf.translation, ev, gained);
    }
}

#[cfg(test)]
#[test]
fn riders_clear_the_scenic_jump_and_follow_the_flat_terrace() {
    let terrain = MountainTerrain::new(crate::state::GameMode::Scenic);
    let ramp = terrain.ramps.iter().find(|r| r.d_start == 811.0).unwrap();
    for kind in [
        BystanderKind::Skier(GuestSize::Small),
        BystanderKind::Sledder,
        BystanderKind::Bobsledder,
    ] {
        for offset in [-1.0, 1.0] {
            let guest = Bystander::new(kind, ramp.x + offset, 820.66, 0.0, 100);
            let pose = guest.rider_pose(&terrain, 54.0);
            assert!((pose.translation.x - ramp.x).abs() > ramp.half_w + 1.0);
            assert!(pose.up().dot(Vec3::Y) > 0.99);
        }
    }
}

#[cfg(test)]
#[test]
fn smaller_guests_move_faster_and_can_escape_a_glancing_hit() {
    use BystanderKind::*;
    use GuestSize::*;
    let ball = Snowball::default();
    let terrain = MountainTerrain::default();
    for role in [Skier, Walker, Onlooker, IndoorTourist] {
        let travel = |size| {
            let mut guest = Bystander::new(role(size), 1.0, 8.0, 0.0, 100);
            let mut pose = Transform::from_xyz(1.0, 0.0, -8.0);
            let start = pose.translation.xz();
            guest.move_on_slope(&mut pose, &terrain, &ball, 0.1, 0.1);
            start.distance(pose.translation.xz())
        };
        assert!(travel(Small) > travel(Big));
        let edge = Vec3::new(ball.radius + 0.55, 0.0, 0.0);
        let hits = |size| Bystander::new(role(size), edge.x, 0.0, 0.0, 100).direct_hit(edge, &ball);
        assert!(hits(Big) && !hits(Small));
    }
}

#[cfg(test)]
#[test]
fn cops_wave_their_paddles_and_passed_guests_return_upright() {
    use BystanderKind::*;
    use GuestSize::Big;
    let terrain = MountainTerrain::default();
    let mut ball = Snowball::default();
    let mut cop = Bystander::new(Cop, 5.0, 40.0, 0.4, 100);
    let mut pose = Transform::from_xyz(5.0, 0.0, -40.0);
    cop.move_on_slope(&mut pose, &terrain, &ball, 0.0, 0.05);
    let first = pose.up().x;
    cop.move_on_slope(&mut pose, &terrain, &ball, 0.7, 0.05);
    assert!(first.abs() > 0.01 && (pose.up().x - first).abs() > 0.05);

    for kind in [Onlooker(Big), IndoorTourist(Big)] {
        let mut guest = Bystander::new(kind, 4.0, 8.0, 0.5, 100);
        let mut pose = Transform::from_xyz(4.0, 0.0, -8.0);
        ball.d = 0.0;
        guest.move_on_slope(&mut pose, &terrain, &ball, 0.1, 0.05);
        assert!(pose.up().dot(Vec3::Y) < 0.999);
        ball.d = 10.0;
        guest.move_on_slope(&mut pose, &terrain, &ball, 0.2, 0.05);
        assert!((pose.up().dot(Vec3::Y) - 1.0).abs() < 1e-6);
    }
}
