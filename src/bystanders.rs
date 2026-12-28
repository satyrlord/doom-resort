//! Skier and tourist movement. Only the reaction system starts a tumble and awards points.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use crate::snowball::{ImpactFeedback, RunProgress, Snowball};
use crate::state::{
    AppState, BystanderReactionEvent, DamageKind, GameClock, GroundSlamWaveEvent, RumbleEvent,
    RunNotice, SnowBurstEvent, SoundCue, TrophyAttachEvent,
};
use crate::terrain::MountainTerrain;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BystanderKind {
    Skier,
    SkiSchool,
    Tourist,
}

#[derive(Component)]
pub struct Bystander {
    pub kind: BystanderKind,
    pub label: &'static str,
    pub lei_value: u64,
    pub score_value: u64,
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
        let direct = b.direct_hit(pos, ball);
        if direct
            || waves.iter().any(|w| {
                let d2 = Vec2::new(pos.x - w.origin.x, pos.z - w.origin.z).length_squared();
                d2 < w.max_radius * w.max_radius
            })
        {
            hits.push((
                crate::Contact {
                    position: pos,
                    points: b.score_value,
                    lei: b.lei_value,
                    name: b.label,
                },
                BystanderReactionEvent {
                    entity: ent,
                    impact_origin: ball.pos(),
                    impact_velocity: Vec3::new(ball.vx, 0.0, -ball.speed),
                    is_slam: !direct,
                },
            ));
        }
    }
    hits.sort_unstable_by(|a, b| a.0.compare(&b.0));
    reaction_w.send_batch(hits.into_iter().map(|(_, hit)| hit));
}

impl Bystander {
    pub const CONTACT_RADIUS: f32 = 0.68;

    fn move_on_slope(
        &mut self,
        tf: &mut Transform,
        terrain: &MountainTerrain,
        ball: &Snowball,
        t: f32,
        dt: f32,
    ) {
        match self.kind {
            BystanderKind::Skier | BystanderKind::SkiSchool => self.ski(tf, terrain, ball.d, t, dt),
            BystanderKind::Tourist => self.animate_tourist(tf, terrain, ball, t),
        }
    }

    fn direct_hit(&self, pos: Vec3, ball: &Snowball) -> bool {
        let dx = pos.x - ball.x;
        let dd = self.d - ball.d;
        let hit_r = ball.scoop_radius() + Self::CONTACT_RADIUS;
        dx * dx + dd * dd < hit_r * hit_r && (pos.y - ball.y).abs() < ball.radius + 1.85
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

    fn ski(&mut self, tf: &mut Transform, terrain: &MountainTerrain, ball_d: f32, t: f32, dt: f32) {
        if self.d - ball_d < 160.0 && self.d > ball_d - 20.0 {
            let next = self.d + self.speed_downhill * dt;
            self.base_x += terrain.center_x(next) - terrain.center_x(self.d);
            self.d = next;
        }
        let phase = t * 1.15 + self.phase;
        let x = self.base_x + phase.sin() * self.weave_amp;
        tf.translation = Vec3::new(x, terrain.height_at(x, self.d), -self.d);
        tf.rotation = Quat::from_rotation_y(std::f32::consts::PI - phase.cos() * 0.35);
    }

    fn animate_tourist(
        &self,
        tf: &mut Transform,
        terrain: &MountainTerrain,
        ball: &Snowball,
        t: f32,
    ) {
        let x = tf.translation.x;
        let startled = (self.d - ball.d).abs() < 20.0 && (x - ball.x).abs() < 12.0;
        let (freq, amplitude) = if startled { (12.5, 0.35) } else { (4.2, 0.14) };
        let bob = (t * freq + self.phase).sin().abs() * amplitude;
        tf.translation.y = terrain.height_at(x, self.d) + bob;
        if startled {
            let yaw = (ball.x - x).atan2(self.d - ball.d);
            tf.rotation = Quat::from_rotation_y(yaw)
                * Quat::from_rotation_z((t * 18.0 + self.phase).sin() * 0.16);
        }
    }

    fn tumble(&mut self, x: f32, ev: &BystanderReactionEvent, rng: &mut impl Rng) {
        self.tumbled = true;

        let side = if x >= ev.impact_origin.x { 1.0 } else { -1.0 };
        let up_boost = if ev.is_slam {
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
                kind_index: if b.kind == BystanderKind::Tourist {
                    1
                } else {
                    0
                },
            });
        }

        if b.kind != BystanderKind::SkiSchool || self.rng.gen_bool(0.4) {
            self.feedback.notice.send(RunNotice::Damage {
                name: b.label,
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
    let max_r = crate::config::MAX_RADIUS;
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
        let gained = progress
            .stats
            .record_property(b.label, b.lei_value, b.score_value);

        if let Ok(mut ball) = ball_q.get_single_mut() {
            ball.radius = (ball.radius + 0.018).min(max_r);
            ball.ram_stamina = (ball.ram_stamina + 0.14).min(crate::config::RAM_MAX_STAMINA);
        }

        if b.kind == BystanderKind::SkiSchool {
            effects.ski_school_hit(&mut progress);
        }
        effects.bonk(&b, tf.translation, ev, gained);
    }
}
