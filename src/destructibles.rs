//! Property collisions, rewards and gondola positions.
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use crate::config::RAM_MAX_STAMINA;
use crate::snowball::{ImpactFeedback, RunProgress, Snowball};
use crate::state::{
    AppState, DamageKind, DebrisBurstEvent, GameClock, GroundSlamWaveEvent, ItemCategory,
    RumbleEvent, RunNotice, ScreenShakeEvent, SmashSfxKind, SnowBurstEvent, SoundCue,
    TrophyAttachEvent,
};

#[derive(Component)]
pub struct FlyingRemnant {
    pub vel: Vec3,
    pub ang_vel: Vec3,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Component)]
pub struct Destructible {
    pub name: &'static str,
    pub category: ItemCategory,
    pub lei_value: u64,
    pub score_value: u64,
    pub required_tier: u8,
    pub half_extents: Vec3,
    pub material_sfx: SmashSfxKind,
    pub mass_gain: f32,
    pub is_town_hall: bool,
}

#[derive(Component)]
pub struct Arch;

impl Arch {
    // Map validation keeps every grand_arch upright at the generator's dimensions.
    pub const HALF_EXTENTS: Vec3 = Vec3::new(13.1, 6.35, 1.8);

    fn hits_frame(offset_x: f32, reach: f32, top: f32) -> bool {
        let edge = offset_x.abs() + reach;
        // The beam starts 10 m above the ground. The pylons slope inward.
        let inner_edge = 10.6 - 2.4 * (top / 11.6).clamp(0.0, 1.0);
        top >= 10.0 || edge >= inner_edge.min(9.9)
    }
}

#[cfg(test)]
#[test]
fn arch_has_an_open_center_solid_pylons_and_an_overhead_beam() {
    assert!(!Arch::hits_frame(0.0, 0.85, 2.0));
    for side in [-1.0, 1.0] {
        assert!(!Arch::hits_frame(side * 7.0, 0.85, 2.0));
        assert!(Arch::hits_frame(side * 10.0, 0.85, 2.0));
    }
    assert!(Arch::hits_frame(0.0, 5.0, 11.0));
}

#[derive(Component)]
pub struct WorldEntity {
    pub spawn_d: f32,
}

#[derive(Component)]
pub struct GondolaCableCar {
    pub center_x: f32,
    pub line_d: f32,
    pub u: f32,
    pub vel_u: f32,
    pub base_y: f32,
}

pub fn update_gondolas(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    mut q: Query<(&mut Transform, &mut GondolaCableCar), With<Destructible>>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let dt = clock.delta_secs;
    let t = clock.elapsed_secs;
    for (mut tf, mut car) in &mut q {
        car.u += car.vel_u * dt;
        if car.u > 26.0 {
            car.u = -26.0;
        } else if car.u < -26.0 {
            car.u = 26.0;
        }
        let sway = (t * 1.4 + car.u * 0.1).sin() * 0.04;
        tf.translation = Vec3::new(car.center_x + car.u, car.base_y, -car.line_d);
        tf.rotation = Quat::from_rotation_z(sway);
    }
}

// Keep the scoop, vertical bounds and tier fixed during this frame. The
// downhill reach uses the current radius after earlier impacts.
struct CollisionFrame {
    waves: Vec<GroundSlamWaveEvent>,
    reach: f32,
    tier: u8,
    slam_tier: u8,
    scoop: f32,
    bottom: f32,
    top: f32,
}

impl CollisionFrame {
    fn new(ball: &Snowball, waves: Vec<GroundSlamWaveEvent>) -> Self {
        let wave_reach = waves.iter().map(|w| w.max_radius).fold(0.0, f32::max);
        let scoop = ball.scoop_radius();
        Self {
            waves,
            reach: wave_reach
                .max(scoop + 18.0)
                .max(ball.avalanche().map_or(0.0, |w| w.reach())),
            tier: ball.effective_tier(),
            slam_tier: crate::config::effective_crush_tier(ball.radius, ball.ramming),
            scoop,
            bottom: ball.y - ball.radius,
            top: ball.y + ball.radius,
        }
    }

    fn direct_hit(&self, ball: &Snowball, tf: &Transform, half: Vec3, arch: bool) -> bool {
        let pos = tf.translation;
        if self.bottom >= pos.y + half.y * 2.0 + 0.4 || self.top <= pos.y - 0.5 {
            return false;
        }
        // Project the sideways scoop and downhill reach onto each local box axis.
        let offset = Vec3::new(ball.x - pos.x, 0.0, -ball.d - pos.z);
        let reach = Vec2::new(self.scoop * 0.85, ball.radius * 0.88);
        let overlaps = |axis: Vec3, extent: f32| {
            let axis = tf.rotation * axis;
            offset.dot(axis).abs() < extent + (axis.xz() * reach).length()
        };
        overlaps(Vec3::X, half.x)
            && overlaps(Vec3::Z, half.z)
            && (!arch || Arch::hits_frame(offset.x, reach.x, self.top - pos.y))
    }

    fn in_reach(&self, ball: &Snowball, tf: &Transform, d: &Destructible) -> bool {
        let half = d.half_extents * tf.scale.abs();
        // A rotated corner can be farther downhill than either individual half-extent.
        (tf.translation.z + ball.d).abs() <= half.x + half.z + self.reach
    }

    // Measure to the nearest point of the rotated footprint, so a long bus
    // beside the wave does not break until the snow reaches its side.
    fn avalanche_hit(
        ball: &Snowball,
        tf: &Transform,
        d: &Destructible,
        half: Vec3,
        arch: bool,
    ) -> bool {
        if d.category == ItemCategory::Gondola {
            return false;
        }
        let Some(wave) = ball.avalanche() else {
            return false;
        };
        let offset = ball.pos() - tf.translation;
        let local = tf.rotation.inverse() * Vec3::new(offset.x, 0.0, offset.z);
        let mut gap = (local.xz().abs() - half.xz()).max(Vec2::ZERO);
        if arch {
            gap.x = gap.x.max(9.9 - local.x.abs());
        }
        gap.length_squared() <= wave.reach().powi(2)
    }

    fn slam_hit(&self, pos: Vec3, d: &Destructible, width: f32) -> bool {
        d.category != ItemCategory::Gondola
            && d.required_tier <= self.slam_tier
            && self.waves.iter().any(|w| {
                let distance = Vec2::new(pos.x - w.origin.x, pos.z - w.origin.z);
                distance.length_squared() < (w.max_radius + width).powi(2)
            })
    }

    fn hits(&self, ball: &Snowball, tf: &Transform, d: &Destructible, arch: bool) -> bool {
        let half = d.half_extents * tf.scale.abs();
        let width = half.x.max(half.z);
        Self::avalanche_hit(ball, tf, d, half, arch)
            || self.direct_hit(ball, tf, half, arch)
            || self.slam_hit(tf.translation, d, width)
    }
}

#[cfg(test)]
#[test]
fn growth_during_a_frame_changes_downhill_reach_before_scoop_and_tier() {
    let mut ball = Snowball::default();
    let frame = CollisionFrame::new(&ball, Vec::new());
    let half = Vec3::splat(0.5);
    let ahead = Transform::from_translation(-Vec3::Z * 2.0);
    let beside = Transform::from_translation(Vec3::X * 2.0);
    assert!(!frame.direct_hit(&ball, &ahead, half, false));
    ball.radius = 2.0;
    assert!(frame.direct_hit(&ball, &ahead, half, false));
    assert!(!frame.direct_hit(&ball, &beside, half, false));
    assert_eq!(frame.tier, 1);
    let next = CollisionFrame::new(&ball, Vec::new());
    assert!(next.direct_hit(&ball, &beside, half, false));
    assert_eq!(next.tier, 2);
}

#[derive(SystemParam)]
pub(crate) struct SmashEffects<'w> {
    rng: ResMut<'w, crate::ImpactRng>,
    feedback: ImpactFeedback<'w>,
    debris: EventWriter<'w, DebrisBurstEvent>,
    shake: EventWriter<'w, ScreenShakeEvent>,
    trophy: EventWriter<'w, TrophyAttachEvent>,
}

impl SmashEffects<'_> {
    fn bounce(&mut self, d: &Destructible, ball: &mut Snowball, x: f32) {
        if ball.bounce_cooldown <= 0.0 {
            let away_x = ball.x - x;
            ball.apply_oversize_bounce(away_x);
            self.feedback.sound.send(SoundCue::OversizeBounce);
            self.feedback.rumble.send(RumbleEvent {
                strong: 0.42,
                weak: 0.30,
                duration_secs: 0.18,
            });
            self.shake.send(ScreenShakeEvent { strength: 0.30 });
            self.feedback.notice.send(RunNotice::Bounce {
                name: d.name,
                tier: d.required_tier,
            });
        }
    }

    fn play_sound(&mut self, d: &Destructible, is_big: bool) {
        self.feedback.sound.send(SoundCue::Smash(d.material_sfx));
        if is_big {
            self.feedback.sound.send(SoundCue::Fanfare { grand: false });
        }
    }

    fn burst(
        &mut self,
        d: &Destructible,
        model: Option<&crate::world_gen::Model>,
        ball: &Snowball,
        tf: &Transform,
        is_big: bool,
    ) {
        let pos = tf.translation;
        let half = d.half_extents * tf.scale.abs();
        let burst_count = match d.category {
            ItemCategory::Landmark => 38,
            ItemCategory::Building => 20,
            ItemCategory::Vehicle | ItemCategory::Gondola => 12,
            ItemCategory::Nature => 9,
            ItemCategory::Prop => 6,
        };
        self.debris.send(DebrisBurstEvent {
            model: model.copied(),
            source: *tf,
            burst_height: half.y * 0.85,
            velocity: Vec3::new(ball.vx * 0.45, 5.5, -ball.speed * 0.72),
            count: burst_count,
            kind: d.material_sfx,
            scale: half.x.max(half.z).clamp(0.8, 5.2),
        });
        self.feedback.snow.send(SnowBurstEvent {
            origin: pos + Vec3::new(0.0, half.y * 0.6, 0.0),
            velocity: Vec3::new(ball.vx * 0.3, 4.0, -ball.speed * 0.5),
            count: if is_big { 28 } else { 9 },
            spread: half.x.clamp(2.0, 10.0),
            confetti: d.is_town_hall,
        });
    }

    fn shake_on_impact(&mut self, d: &Destructible, is_big: bool) {
        self.feedback.rumble.send(RumbleEvent {
            strong: if is_big { 0.85 } else { 0.36 },
            weak: if is_big { 0.65 } else { 0.28 },
            duration_secs: if is_big { 0.32 } else { 0.14 },
        });
        self.shake.send(ScreenShakeEvent {
            strength: if d.is_town_hall {
                1.1
            } else if is_big {
                0.55
            } else {
                0.20
            },
        });
    }

    fn reward(&mut self, d: &Destructible, is_big: bool, gained: u64) {
        if matches!(d.category, ItemCategory::Vehicle) && self.rng.gen_bool(0.45) {
            self.trophy.send(TrophyAttachEvent { kind_index: 2 }); // Chrome bumper!
        } else if matches!(d.category, ItemCategory::Building | ItemCategory::Prop)
            && self.rng.gen_bool(0.28)
        {
            self.trophy.send(TrophyAttachEvent { kind_index: 3 }); // Timber plank!
        }

        let kind = if d.is_town_hall {
            DamageKind::TownHall
        } else if d.category == ItemCategory::Landmark {
            DamageKind::Landmark
        } else if is_big {
            DamageKind::Major
        } else {
            DamageKind::Normal
        };
        self.feedback.notice.send(RunNotice::Damage {
            name: d.name,
            lei: d.lei_value,
            points: gained,
            kind,
        });
    }
}

impl Destructible {
    fn crush(&self, ball: &mut Snowball, progress: &mut RunProgress) -> u64 {
        if self.category == ItemCategory::Nature {
            return progress
                .stats
                .record_tree(self.name, self.lei_value, self.score_value);
        }
        ball.collect_snow(self.mass_gain);
        ball.ram_stamina = (ball.ram_stamina + 0.55).min(RAM_MAX_STAMINA);
        let gained = progress
            .stats
            .record_property(self.name, self.lei_value, self.score_value);
        if self.is_town_hall {
            progress.stats.town_hall_crushed = true;
        }
        gained
    }

    fn remove(
        &self,
        commands: &mut Commands,
        ent: Entity,
        pos: Vec3,
        ball: &Snowball,
        rng: &mut impl Rng,
    ) {
        // Flying remnants stay visible but no longer participate in collisions.
        if matches!(
            self.category,
            ItemCategory::Vehicle | ItemCategory::Prop | ItemCategory::Gondola
        ) {
            let side = if pos.x >= ball.x { 1.0 } else { -1.0 };
            commands
                .entity(ent)
                .remove::<Destructible>()
                .insert(FlyingRemnant {
                    vel: Vec3::new(
                        ball.vx * 0.6 + side * rng.gen_range(5.0..12.0),
                        rng.gen_range(6.0..12.0),
                        -ball.speed * rng.gen_range(0.95..1.35),
                    ),
                    ang_vel: Vec3::new(
                        rng.gen_range(-5.5..5.5),
                        rng.gen_range(-6.0..6.0),
                        rng.gen_range(-5.5..5.5),
                    ),
                    life: 0.0,
                    max_life: 2.0,
                });
        } else {
            commands.entity(ent).despawn_recursive();
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct CollisionTargets<'w, 's> {
    objects: Query<'w, 's, (Entity, &'static Transform, &'static Destructible, Has<Arch>)>,
    models: Query<'w, 's, &'static crate::world_gen::Model>,
    nearby: Local<'s, Vec<(crate::Contact, Entity)>>,
}

pub(crate) fn resolve_destructible_collisions(
    mut commands: Commands,
    state: Res<State<AppState>>,
    mut progress: RunProgress,
    mut effects: SmashEffects,
    mut ball_q: Query<&mut Snowball>,
    targets: CollisionTargets,
    mut wave_r: EventReader<GroundSlamWaveEvent>,
) {
    if !matches!(*state.get(), AppState::Playing) {
        return;
    }
    let Ok(mut ball) = ball_q.get_single_mut() else {
        return;
    };
    let frame = CollisionFrame::new(&ball, wave_r.read().cloned().collect());

    let CollisionTargets {
        objects,
        models,
        mut nearby,
    } = targets;
    nearby.clear();
    nearby.extend(objects.iter().filter_map(|(entity, tf, d, _)| {
        let contact = crate::Contact {
            position: tf.translation,
            points: d.score_value,
            lei: d.lei_value,
            name: d.name,
        };
        frame.in_reach(&ball, tf, d).then_some((contact, entity))
    }));
    nearby.sort_unstable_by(|a, b| a.0.compare(&b.0));
    for &(contact, ent) in nearby.iter() {
        let Ok((_, tf, d, arch)) = objects.get(ent) else {
            continue;
        };
        if !frame.hits(&ball, tf, d, arch) {
            continue;
        }
        let pos = contact.position;
        if frame.tier < d.required_tier {
            effects.bounce(d, &mut ball, pos.x);
            continue;
        }

        let gained = d.crush(&mut ball, &mut progress);
        let is_big = matches!(
            d.category,
            ItemCategory::Building | ItemCategory::Landmark | ItemCategory::Gondola
        ) || d.lei_value >= 300_000;
        effects.play_sound(d, is_big);
        let model = models.get(ent).ok();
        effects.burst(d, model, &ball, tf, is_big);
        effects.shake_on_impact(d, is_big);
        if d.category != ItemCategory::Nature {
            effects.reward(d, is_big, gained);
        }
        crate::world_gen::release_tourists(&mut commands, model, tf, d.half_extents);
        d.remove(&mut commands, ent, pos, &ball, &mut effects.rng.0);
    }
}

pub(crate) fn update_remnants(
    mut commands: Commands,
    clock: Res<GameClock>,
    mut remnants: Query<(Entity, &mut Transform, &mut FlyingRemnant)>,
) {
    let dt = clock.delta_secs;
    if dt == 0.0 {
        return;
    }
    for (ent, mut tf, mut rem) in &mut remnants {
        rem.life += dt;
        if rem.life >= rem.max_life {
            commands.entity(ent).despawn_recursive();
            continue;
        }
        rem.vel.y -= 22.0 * dt;
        tf.translation += rem.vel * dt;
        tf.rotate_x(rem.ang_vel.x * dt);
        tf.rotate_y(rem.ang_vel.y * dt);
        tf.rotate_z(rem.ang_vel.z * dt);
        let fade = 1.0 - (rem.life / rem.max_life).powf(2.0);
        let shrink = fade.clamp(0.985, 1.0).powf(dt * 60.0);
        tf.scale = tf.scale.max(Vec3::splat(0.01)) * shrink;
    }
}
