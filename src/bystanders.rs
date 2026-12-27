//! Whimsical 1980s skiers & tourists with beat-bobbing, panic waving, and
//! clean `BystanderReactionEvent` abstraction (currently 100% zero-gore cartoon tumbling!).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use crate::audio::foley::SfxKind;
use crate::input::RumbleEvent;
use crate::snowball::{ImpactFeedback, RunProgress, Snowball};
use crate::state::{
    AppState, BystanderReactionEvent, DestructionPopupEvent, GroundSlamWaveEvent, SnowBurstEvent,
    TrophyAttachEvent, fmt_lei,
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
    pub y_offset: f32,
    pub phase: f32,
    pub speed_downhill: f32,
    pub weave_amp: f32,
    pub tumbled: bool,
    pub vel: Vec3,
    pub ang_vel: Vec3,
    pub tumble_age: f32,
}

pub fn update_bystanders_and_collisions(
    time: Res<Time>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut ball_q: Query<&mut Snowball>,
    mut bq: Query<(Entity, &mut Transform, &mut Bystander)>,
    mut wave_r: EventReader<GroundSlamWaveEvent>,
    mut reaction_w: EventWriter<BystanderReactionEvent>,
) {
    if !matches!(*state.get(), AppState::Playing | AppState::FinaleClimax) {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let Ok(ball) = ball_q.get_single_mut() else {
        return;
    };
    let waves: Vec<GroundSlamWaveEvent> = wave_r.read().cloned().collect();
    let bx = ball.x;
    let bd = ball.d;
    let scoop_r = ball.scoop_radius();

    for (ent, mut tf, mut b) in &mut bq {
        if b.tumbled {
            b.tumble_age += dt;
            b.vel.y -= 23.0 * dt;
            tf.translation += b.vel * dt;
            tf.rotate_x(b.ang_vel.x * dt);
            tf.rotate_y(b.ang_vel.y * dt);
            tf.rotate_z(b.ang_vel.z * dt);
            let gy = terrain.height_at(tf.translation.x, -tf.translation.z);
            if tf.translation.y < gy + 0.35 {
                tf.translation.y = gy + 0.35;
                b.vel.y = b.vel.y.abs() * 0.48;
                b.vel.x *= 0.80;
                b.vel.z *= 0.80;
            }
            continue;
        }

        // Upright behavior: gentle skiing weave or festive Balkan beat bobbing!
        if matches!(b.kind, BystanderKind::Skier | BystanderKind::SkiSchool) {
            if b.d - bd < 160.0 && b.d > bd - 20.0 {
                b.d += b.speed_downhill * dt;
            }
            let x = b.base_x + (t * 1.15 + b.phase).sin() * b.weave_amp;
            let y = terrain.height_at(x, b.d) + b.y_offset;
            tf.translation = Vec3::new(x, y, -b.d);
            let dx_dir = (t * 1.15 + b.phase).cos() * 0.35;
            tf.rotation = Quat::from_rotation_y(std::f32::consts::PI - dx_dir);
        } else {
            let x = tf.translation.x;
            let y = terrain.height_at(x, b.d) + b.y_offset;
            let near_panic = (b.d - bd).abs() < 20.0 && (x - bx).abs() < 12.0;
            let freq = if near_panic { 12.5 } else { 4.2 };
            let bob = (t * freq + b.phase).sin().abs() * if near_panic { 0.35 } else { 0.14 };
            tf.translation.y = y + bob;
            if near_panic {
                // Playful startled turn toward the snowball + wiggle!
                let yaw = (bx - x).atan2(b.d - bd);
                tf.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_z((t * 18.0 + b.phase).sin() * 0.16);
            }
        }

        // Collision check against snowball or seismic ground-slam shockwave.
        let pos = tf.translation;
        let dx = pos.x - bx;
        let dd = b.d - bd;
        let hit_r = scoop_r + 0.68;
        let direct =
            dx * dx + dd * dd < hit_r * hit_r && (pos.y - ball.y).abs() < ball.radius + 1.85;
        let slam = !direct
            && waves.iter().any(|w| {
                let d2 = Vec2::new(pos.x - w.origin.x, pos.z - w.origin.z).length_squared();
                d2 < w.max_radius * w.max_radius
            });

        if direct || slam {
            reaction_w.send(BystanderReactionEvent {
                entity: ent,
                impact_origin: ball.pos(),
                impact_velocity: Vec3::new(ball.vx, 0.0, -ball.speed),
                is_slam: slam,
            });
        }
    }
}

impl Bystander {
    fn tumble(&mut self, x: f32, ev: &BystanderReactionEvent, rng: &mut impl Rng) {
        self.tumbled = true;
        self.tumble_age = 0.0;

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
pub struct BystanderEffects<'w> {
    feedback: ImpactFeedback<'w>,
    trophy: EventWriter<'w, TrophyAttachEvent>,
}

impl BystanderEffects<'_> {
    fn ski_school_hit(&mut self, progress: &mut RunProgress) {
        let session = &mut progress.session;
        session.ski_school_hits += 1;
        if session.ski_school_hits >= 7 && !session.ski_school_awarded {
            session.ski_school_awarded = true;
            progress.stats.total_lei += 250_000;
            progress.stats.score += 1500;
            self.feedback.popup.send(DestructionPopupEvent {
                label: "SCOALA DE SCHI ANULATA!".to_string(),
                detail: format!("+{}", fmt_lei(250_000)),
                big: true,
                gold: true,
            });
            self.feedback.audio.play_fanfare(false);
        }
    }

    fn bonk(
        &mut self,
        b: &Bystander,
        pos: Vec3,
        ev: &BystanderReactionEvent,
        gained: u64,
        rng: &mut impl Rng,
    ) {
        self.feedback.audio.play_sfx(SfxKind::BystanderBonk);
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

        if rng.gen_bool(0.18) {
            self.trophy.send(TrophyAttachEvent {
                kind_index: if b.kind == BystanderKind::Tourist {
                    1
                } else {
                    0
                },
            });
        }

        if b.kind != BystanderKind::SkiSchool || rng.gen_bool(0.4) {
            self.feedback.popup.send(DestructionPopupEvent {
                label: b.label.to_string(),
                detail: format!("+{} (+{} pts)", fmt_lei(b.lei_value), gained),
                big: false,
                gold: false,
            });
        }
    }
}

/// Processes `BystanderReactionEvent` using strictly zero-gore whimsical cartoon physics.
pub fn handle_bystander_reactions(
    mut events: EventReader<BystanderReactionEvent>,
    mut bq: Query<(&Transform, &mut Bystander)>,
    mut ball_q: Query<&mut Snowball>,
    mut progress: RunProgress,
    mut effects: BystanderEffects,
) {
    let mut rng = rand::thread_rng();
    let max_r = progress.max_radius();
    for ev in events.read() {
        let Ok((tf, mut b)) = bq.get_mut(ev.entity) else {
            continue;
        };
        if b.tumbled {
            continue;
        }

        b.tumble(tf.translation.x, ev, &mut rng);
        progress.stats.bystanders_tumbled += 1;
        if rng.gen_bool(0.68) {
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
        effects.bonk(&b, tf.translation, ev, gained, &mut rng);
    }
}
