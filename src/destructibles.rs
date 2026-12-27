//! Destructible property entities, physical debris chunk pool (MAX_DEBRIS = 220),
//! collision resolution against the rolling snowball, stuck trophies, and ground-slam shockwaves.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use crate::audio::foley::SfxKind;
use crate::config::{MAX_DEBRIS, RAM_MAX_STAMINA};
use crate::input::RumbleEvent;
use crate::snowball::{ImpactFeedback, RunProgress, Snowball};
use crate::state::{
    AppState, DebrisBurstEvent, DestructionPopupEvent, GameMode, GroundSlamWaveEvent, ItemCategory,
    ScreenShakeEvent, SmashSfxKind, SnowBurstEvent, TrophyAttachEvent, fmt_lei,
};
use crate::terrain::MountainTerrain;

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
    pub is_finale_palace: bool,
    pub debris_color: Color,
    pub crushed: bool,
}

#[derive(Component)]
pub struct Arch;

impl Arch {
    // Both grand_arch instances are upright and use the generator's dimensions.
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

#[derive(Component)]
pub struct DebrisChunk {
    pub vel: Vec3,
    pub ang_vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub active: bool,
}

#[derive(Component)]
pub struct FlyingRemnant {
    pub vel: Vec3,
    pub ang_vel: Vec3,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Resource)]
pub struct DebrisAssets {
    pub chunk_mesh: Handle<Mesh>,
    pub plank_mesh: Handle<Mesh>,
    pub glass_mat: Handle<StandardMaterial>,
    pub concrete_mat: Handle<StandardMaterial>,
    pub wood_mat: Handle<StandardMaterial>,
    pub metal_red_mat: Handle<StandardMaterial>,
    pub metal_ochre_mat: Handle<StandardMaterial>,
    pub rubber_mat: Handle<StandardMaterial>,
    pub pool: Vec<Entity>,
    pub next_slot: usize,
}

pub fn setup_debris_pool(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let chunk_mesh = meshes.add(Cuboid::new(0.75, 0.55, 0.65));
    let plank_mesh = meshes.add(Cuboid::new(1.5, 0.14, 0.34));
    let glass_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.78, 0.92, 1.0, 0.58),
        emissive: LinearRgba::rgb(0.22, 0.36, 0.48),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        metallic: 0.25,
        ..default()
    });
    let concrete_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.56, 0.53),
        perceptual_roughness: 0.90,
        ..default()
    });
    let wood_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.26, 0.14),
        perceptual_roughness: 0.82,
        ..default()
    });
    let metal_red_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.14, 0.14),
        metallic: 0.55,
        perceptual_roughness: 0.35,
        ..default()
    });
    let metal_ochre_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.58, 0.14),
        metallic: 0.50,
        perceptual_roughness: 0.36,
        ..default()
    });
    let rubber_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.09),
        perceptual_roughness: 0.92,
        ..default()
    });

    let mut pool = Vec::with_capacity(MAX_DEBRIS);
    for _ in 0..MAX_DEBRIS {
        let e = commands
            .spawn((
                Mesh3d(chunk_mesh.clone()),
                MeshMaterial3d(concrete_mat.clone()),
                Transform::from_xyz(0.0, -500.0, 0.0),
                Visibility::Hidden,
                DebrisChunk {
                    vel: Vec3::ZERO,
                    ang_vel: Vec3::ZERO,
                    life: 0.0,
                    max_life: 2.0,
                    active: false,
                },
            ))
            .id();
        pool.push(e);
    }

    commands.insert_resource(DebrisAssets {
        chunk_mesh,
        plank_mesh,
        glass_mat,
        concrete_mat,
        wood_mat,
        metal_red_mat,
        metal_ochre_mat,
        rubber_mat,
        pool,
        next_slot: 0,
    });
}

impl DebrisAssets {
    fn material(&self, kind: SmashSfxKind, i: u32) -> Handle<StandardMaterial> {
        match kind {
            SmashSfxKind::Glass => self.glass_mat.clone(),
            SmashSfxKind::Concrete => self.concrete_mat.clone(),
            SmashSfxKind::Wood | SmashSfxKind::Tree => self.wood_mat.clone(),
            SmashSfxKind::Car if i.is_multiple_of(4) => self.rubber_mat.clone(),
            SmashSfxKind::Car if i.is_multiple_of(2) => self.metal_red_mat.clone(),
            SmashSfxKind::Car => self.metal_ochre_mat.clone(),
        }
    }
}

type DebrisSlot = (
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut DebrisChunk,
    &'static mut Mesh3d,
    &'static mut MeshMaterial3d<StandardMaterial>,
);

pub fn spawn_debris_bursts(
    mut events: EventReader<DebrisBurstEvent>,
    mut assets: ResMut<DebrisAssets>,
    mut q: Query<DebrisSlot>,
) {
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        for i in 0..ev.count {
            let slot = assets.next_slot % assets.pool.len();
            assets.next_slot = (assets.next_slot + 1) % assets.pool.len();
            let ent = assets.pool[slot];
            if let Ok((mut tf, mut vis, mut chunk, mut mesh, mut mat)) = q.get_mut(ent) {
                let is_plank = matches!(ev.kind, SmashSfxKind::Wood | SmashSfxKind::Tree)
                    && i.is_multiple_of(2);
                mesh.0 = if is_plank {
                    assets.plank_mesh.clone()
                } else {
                    assets.chunk_mesh.clone()
                };
                mat.0 = assets.material(ev.kind, i);
                let _ = ev.color;
                tf.translation = ev.origin
                    + Vec3::new(
                        rng.gen_range(-ev.scale..ev.scale),
                        rng.gen_range(0.2..ev.scale * 1.4 + 0.8),
                        rng.gen_range(-ev.scale..ev.scale),
                    );
                let s = rng.gen_range(0.5..1.25) * (ev.scale * 0.42).clamp(0.45, 2.2);
                tf.scale = Vec3::splat(s);
                *vis = Visibility::Visible;
                chunk.vel = ev.velocity
                    + Vec3::new(
                        rng.gen_range(-11.0..11.0),
                        rng.gen_range(5.0..14.0),
                        rng.gen_range(-12.0..2.0),
                    );
                chunk.ang_vel = Vec3::new(
                    rng.gen_range(-9.0..9.0),
                    rng.gen_range(-9.0..9.0),
                    rng.gen_range(-9.0..9.0),
                );
                chunk.life = 0.0;
                chunk.max_life = rng.gen_range(1.6..3.2);
                chunk.active = true;
            }
        }
    }
}

pub fn update_debris_and_remnants(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut cq: Query<(&mut Transform, &mut Visibility, &mut DebrisChunk)>,
    mut rq: Query<(Entity, &mut Transform, &mut FlyingRemnant), Without<DebrisChunk>>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let dt = time.delta_secs().min(0.05);

    for (mut tf, mut vis, mut c) in &mut cq {
        if !c.active {
            continue;
        }
        c.life += dt;
        if c.life >= c.max_life {
            c.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        c.vel.y -= 24.0 * dt;
        tf.translation += c.vel * dt;
        tf.rotate_x(c.ang_vel.x * dt);
        tf.rotate_y(c.ang_vel.y * dt);
        tf.rotate_z(c.ang_vel.z * dt);
        let gy = terrain.height_at(tf.translation.x, -tf.translation.z);
        if tf.translation.y < gy + 0.3 {
            tf.translation.y = gy + 0.3;
            c.vel.y = c.vel.y.abs() * 0.38;
            c.vel.x *= 0.72;
            c.vel.z *= 0.72;
        }
    }

    for (ent, mut tf, mut rem) in &mut rq {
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

pub fn update_gondolas(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut q: Query<(&mut Transform, &mut GondolaCableCar), With<Destructible>>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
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
            reach: wave_reach.max(scoop + 18.0),
            tier: ball.effective_tier(),
            scoop,
            bottom: ball.y - ball.radius,
            top: ball.y + ball.radius,
        }
    }

    fn direct_hit(&self, ball: &Snowball, pos: Vec3, half: Vec3, arch: bool) -> bool {
        let dx = (pos.x - ball.x).abs() - half.x;
        let dz = (-pos.z - ball.d).abs() - half.z;
        let clearance = self.scoop * 0.85;
        dx < clearance
            && dz < ball.radius * 0.88
            && self.bottom < pos.y + half.y * 2.0 + 0.4
            && self.top > pos.y - 0.5
            && (!arch || Arch::hits_frame(ball.x - pos.x, clearance, self.top - pos.y))
    }

    fn hits(&self, ball: &Snowball, pos: Vec3, d: &Destructible, arch: bool) -> bool {
        let width = d.half_extents.x.max(d.half_extents.z);
        if d.crushed || (-pos.z - ball.d).abs() > width + self.reach {
            return false;
        }
        self.direct_hit(ball, pos, d.half_extents, arch)
            || (d.required_tier <= self.tier
                && self.waves.iter().any(|w| {
                    let dist = Vec2::new(pos.x - w.origin.x, pos.z - w.origin.z).length();
                    dist < w.max_radius + width
                }))
    }
}

#[cfg(test)]
#[test]
fn growth_during_a_frame_changes_downhill_reach_before_scoop_and_tier() {
    let mut ball = Snowball::default();
    let frame = CollisionFrame::new(&ball, Vec::new());
    let half = Vec3::splat(0.5);
    let ahead = -Vec3::Z * 2.0;
    let beside = Vec3::X * 2.0;
    assert!(!frame.direct_hit(&ball, ahead, half, false));
    ball.radius = 2.0;
    assert!(frame.direct_hit(&ball, ahead, half, false));
    assert!(!frame.direct_hit(&ball, beside, half, false));
    assert_eq!(frame.tier, 1);
    let next = CollisionFrame::new(&ball, Vec::new());
    assert!(next.direct_hit(&ball, beside, half, false));
    assert_eq!(next.tier, 2);
}

#[derive(SystemParam)]
pub struct SmashEffects<'w> {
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
            self.feedback.audio.play_sfx(SfxKind::OversizeBounce);
            self.feedback.rumble.send(RumbleEvent {
                strong: 0.42,
                weak: 0.30,
                duration_secs: 0.18,
            });
            self.shake.send(ScreenShakeEvent { strength: 0.30 });
            self.feedback.popup.send(DestructionPopupEvent {
                label: format!("{} (Tier {})", d.name, d.required_tier),
                detail: "Grow bigger or hold RT to Ram!".to_string(),
                big: false,
                gold: false,
            });
        }
    }

    fn play_sound(&self, d: &Destructible, is_big: bool) {
        let sfx = match d.material_sfx {
            SmashSfxKind::Wood => SfxKind::WoodShatter,
            SmashSfxKind::Glass => SfxKind::GlassShatter,
            SmashSfxKind::Concrete => SfxKind::ConcreteCrumble,
            SmashSfxKind::Car => SfxKind::CarCrush,
            SmashSfxKind::Tree => SfxKind::TreeCrash,
        };
        self.feedback.audio.play_sfx(sfx);

        if is_big {
            self.feedback.audio.play_fanfare(d.is_finale_palace);
        }
    }

    fn burst(&mut self, d: &Destructible, ball: &Snowball, pos: Vec3, is_big: bool) {
        let burst_count = match d.category {
            ItemCategory::Landmark => 38,
            ItemCategory::Building => 20,
            ItemCategory::Vehicle | ItemCategory::Gondola => 12,
            ItemCategory::Nature => 9,
            ItemCategory::Prop => 6,
        };
        self.debris.send(DebrisBurstEvent {
            origin: pos + Vec3::new(0.0, d.half_extents.y * 0.85, 0.0),
            velocity: Vec3::new(ball.vx * 0.45, 5.5, -ball.speed * 0.72),
            count: burst_count,
            kind: d.material_sfx,
            color: d.debris_color,
            scale: d.half_extents.x.max(d.half_extents.z).clamp(0.8, 5.2),
        });
        self.feedback.snow.send(SnowBurstEvent {
            origin: pos + Vec3::new(0.0, d.half_extents.y * 0.6, 0.0),
            velocity: Vec3::new(ball.vx * 0.3, 4.0, -ball.speed * 0.5),
            count: if is_big { 28 } else { 9 },
            spread: d.half_extents.x.clamp(2.0, 10.0),
            confetti: d.is_finale_palace,
        });
    }

    fn shake_on_impact(&mut self, d: &Destructible, is_big: bool) {
        self.feedback.rumble.send(RumbleEvent {
            strong: if is_big { 0.85 } else { 0.36 },
            weak: if is_big { 0.65 } else { 0.28 },
            duration_secs: if is_big { 0.32 } else { 0.14 },
        });
        self.shake.send(ScreenShakeEvent {
            strength: if d.is_finale_palace {
                1.1
            } else if is_big {
                0.55
            } else {
                0.20
            },
        });
    }

    fn reward(&mut self, d: &Destructible, is_big: bool, gained: u64, rng: &mut impl Rng) {
        if matches!(d.category, ItemCategory::Vehicle) && rng.gen_bool(0.45) {
            self.trophy.send(TrophyAttachEvent { kind_index: 2 }); // Chrome bumper!
        } else if matches!(d.category, ItemCategory::Building | ItemCategory::Prop)
            && rng.gen_bool(0.28)
        {
            self.trophy.send(TrophyAttachEvent { kind_index: 3 }); // Timber plank!
        }

        self.feedback.popup.send(DestructionPopupEvent {
            label: if d.is_finale_palace {
                "PALATUL DEMOLAT!".to_string()
            } else {
                d.name.to_string()
            },
            detail: format!("+{} (+{} pts)", fmt_lei(d.lei_value), gained),
            big: is_big,
            gold: d.is_finale_palace || matches!(d.category, ItemCategory::Landmark),
        });
    }
}

impl Destructible {
    fn crush(&mut self, ball: &mut Snowball, progress: &mut RunProgress) -> u64 {
        self.crushed = true;
        ball.radius = (ball.radius + self.mass_gain).min(progress.max_radius());
        ball.ram_stamina = (ball.ram_stamina + 0.55).min(RAM_MAX_STAMINA);
        let gained = progress
            .stats
            .record_property(self.name, self.lei_value, self.score_value);
        if self.is_finale_palace {
            progress.stats.palaces_flattened += 1;
            if progress.session.mode == GameMode::ResortTour {
                progress.session.finale_timer = 3.5;
            }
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
        // Launch smaller props/vehicles/trees spinning outward before despawning!
        if matches!(
            self.category,
            ItemCategory::Vehicle
                | ItemCategory::Prop
                | ItemCategory::Nature
                | ItemCategory::Gondola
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

pub fn resolve_destructible_collisions(
    mut commands: Commands,
    state: Res<State<AppState>>,
    mut progress: RunProgress,
    mut effects: SmashEffects,
    mut ball_q: Query<&mut Snowball>,
    mut dq: Query<(Entity, &Transform, &mut Destructible, Has<Arch>)>,
    mut wave_r: EventReader<GroundSlamWaveEvent>,
) {
    if !matches!(*state.get(), AppState::Playing) {
        return;
    }
    let Ok(mut ball) = ball_q.get_single_mut() else {
        return;
    };
    let frame = CollisionFrame::new(&ball, wave_r.read().cloned().collect());
    let mut rng = rand::thread_rng();

    for (ent, tf, mut d, arch) in &mut dq {
        let pos = tf.translation;
        if !frame.hits(&ball, pos, &d, arch) {
            continue;
        }
        if frame.tier < d.required_tier {
            effects.bounce(&d, &mut ball, pos.x);
            continue;
        }

        let gained = d.crush(&mut ball, &mut progress);
        let is_big = matches!(
            d.category,
            ItemCategory::Building | ItemCategory::Landmark | ItemCategory::Gondola
        ) || d.lei_value >= 300_000;
        effects.play_sound(&d, is_big);
        effects.burst(&d, &ball, pos, is_big);
        effects.shake_on_impact(&d, is_big);
        effects.reward(&d, is_big, gained, &mut rng);
        d.remove(&mut commands, ent, pos, &ball, &mut rng);
    }
}
