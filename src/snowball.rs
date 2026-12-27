//! Lumpy high-fidelity Snowball mesh, stuck trophy slots, relaxed physics,
//! LT brake/carve, RT ram (+1 crush tier), A hop & ground-slam shockwave,
//! B wide scoop-drift, zero-death oversize bounce, and elevated 3/4 chase camera.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use noise::{NoiseFn, Perlin};
use rand::Rng;

use crate::audio::AudioEngine;
use crate::audio::foley::SfxKind;
use crate::config::{
    BRAKE_MIN_SPEED, MAX_ENDLESS_RADIUS, MAX_TOUR_RADIUS, MAX_TROPHIES, PISTE_HALF_WIDTH,
    RAM_BONUS_SPEED, RAM_DRAIN_RATE, RAM_MAX_STAMINA, RAM_RECHARGE_RATE, SLOPE_GRADE, START_RADIUS,
    base_crush_tier, cruise_speed_for_distance, effective_crush_tier, oversize_bounce_radius,
};
use crate::input::{PlayerInput, RumbleEvent};
use crate::preview::RequiredAssets;
use crate::state::{
    AppState, DestructionPopupEvent, GameMode, GameSession, GroundSlamWaveEvent, RunStats,
    ScreenShakeEvent, SnowBurstEvent, TierUpEvent, TrophyAttachEvent,
};
use crate::terrain::{MountainTerrain, load_repeating_tex};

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
    pub airborne_time: f32,
    pub slamming: bool,
    pub ramming: bool,
    pub ram_stamina: f32,
    pub scooping: bool,
    pub braking: bool,
    pub roll_quat: Quat,
    pub bounce_cooldown: f32,
    ram_needs_release: bool,
}

impl Default for Snowball {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: START_RADIUS,
            d: 0.0,
            vx: 0.0,
            vy: 0.0,
            speed: 13.5,
            radius: START_RADIUS,
            grounded: true,
            airborne_time: 0.0,
            slamming: false,
            ramming: false,
            ram_stamina: RAM_MAX_STAMINA,
            scooping: false,
            braking: false,
            roll_quat: Quat::IDENTITY,
            bounce_cooldown: 0.0,
            ram_needs_release: false,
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
        effective_crush_tier(self.radius, self.ramming)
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
        self.radius = oversize_bounce_radius(self.radius);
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
            d: 0.0,
            ..default()
        };
    }

    pub fn stage(&mut self, x: f32, ground_y: f32, distance: f32, radius: f32) {
        *self = Self {
            x,
            y: ground_y + radius * 0.94,
            d: distance,
            speed: cruise_speed_for_distance(distance),
            radius,
            ..default()
        };
    }
}

#[derive(Component)]
pub struct TrophySlot {
    pub active: bool,
    pub local_dir: Vec3,
}

#[derive(Resource)]
pub struct TrophyAssets {
    pub scenes: [Handle<Scene>; 4],
    pub next_slot: usize,
}

#[derive(Resource, Default)]
pub struct CameraRig {
    pub pos: Vec3,
    pub look: Vec3,
    pub shake: f32,
    pub initialized: bool,
    pub menu_time: f32,
}

/// Build a seamless, pole-free lumpy noise-displaced cube-sphere snow mesh.
fn build_snowball_mesh() -> Mesh {
    let perlin = Perlin::new(1984);
    let n = 14usize;
    let mut positions = Vec::with_capacity(6 * (n + 1) * (n + 1));
    let mut normals = Vec::with_capacity(6 * (n + 1) * (n + 1));
    let mut uvs = Vec::with_capacity(6 * (n + 1) * (n + 1));
    let mut indices = Vec::with_capacity(6 * n * n * 6);

    // Cross(right, down) == normal so triangle winding faces outward on all 6 faces.
    let faces: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::X, Vec3::Z, -Vec3::Y),
        (-Vec3::X, -Vec3::Z, -Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (-Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, -Vec3::X, Vec3::Y),
    ];

    for (normal, right, down) in faces {
        let base = positions.len() as u32;
        for r in 0..=n {
            let v = r as f32 / n as f32;
            let sy = v * 2.0 - 1.0;
            for c in 0..=n {
                let u = c as f32 / n as f32;
                let sx = u * 2.0 - 1.0;
                let dir = (normal + right * sx + down * sy).normalize();
                let n1 =
                    perlin.get([dir.x as f64 * 2.4, dir.y as f64 * 2.4, dir.z as f64 * 2.4]) as f32;
                let n2 = perlin.get([
                    dir.x as f64 * 5.8 + 7.1,
                    dir.y as f64 * 5.8,
                    dir.z as f64 * 5.8,
                ]) as f32;
                let disp = 1.0 + n1 * 0.08 + n2 * 0.03;
                positions.push((dir * disp).to_array());
                normals.push(dir.to_array());
                uvs.push([u * 1.6, v * 1.6]);
            }
        }
        let stride = (n + 1) as u32;
        for r in 0..n as u32 {
            for c in 0..n as u32 {
                let a = base + r * stride + c;
                let b = a + 1;
                let c_idx = base + (r + 1) * stride + c;
                let d_idx = c_idx + 1;
                // Winding ensures outward normals matching (right x down) = -normal? Check below:
                // Cross((b-a), (c-a)) = right x down. For +X face: Z x (-Y) = +X outward!
                indices.extend_from_slice(&[a, b, c_idx, b, d_idx, c_idx]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

pub fn setup_snowball(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let alb = load_repeating_tex(&asset_server, "textures/snow_albedo.png", true);
    let nrm = load_repeating_tex(&asset_server, "textures/snow_normal.png", false);

    let ball_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.99, 0.995, 1.0),
        base_color_texture: Some(alb),
        normal_map_texture: Some(nrm),
        emissive: LinearRgba::rgb(0.06, 0.075, 0.10),
        perceptual_roughness: 0.74,
        metallic: 0.0,
        reflectance: 0.48,
        ..default()
    });

    let trophy_scenes = [
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/trophy_ski.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/trophy_hat.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/trophy_bumper.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/trophy_plank.glb")),
    ];
    for scene in &trophy_scenes {
        required.track(scene);
    }

    let ball_mesh = meshes.add(build_snowball_mesh());
    let ball_ent = commands
        .spawn((
            Mesh3d(ball_mesh),
            MeshMaterial3d(ball_mat),
            Transform::from_xyz(0.0, START_RADIUS, 0.0).with_scale(Vec3::splat(START_RADIUS)),
            Snowball::default(),
        ))
        .id();

    // Pool of stuck trophy children embedded directly onto the rolling sphere.
    for i in 0..MAX_TROPHIES {
        let scene = trophy_scenes[i % trophy_scenes.len()].clone();
        let child = commands
            .spawn((
                SceneRoot(scene),
                Transform::IDENTITY,
                Visibility::Hidden,
                TrophySlot {
                    active: false,
                    local_dir: Vec3::Y,
                },
            ))
            .id();
        commands.entity(ball_ent).add_child(child);
    }

    commands.insert_resource(TrophyAssets {
        scenes: trophy_scenes,
        next_slot: 0,
    });
    commands.insert_resource(CameraRig::default());
}

pub fn attach_trophies(
    mut events: EventReader<TrophyAttachEvent>,
    mut trophies: ResMut<TrophyAssets>,
    mut q: Query<(
        &mut TrophySlot,
        &mut Transform,
        &mut Visibility,
        &mut SceneRoot,
    )>,
) {
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        let target_idx = trophies.next_slot % MAX_TROPHIES;
        trophies.next_slot = (trophies.next_slot + 1) % MAX_TROPHIES;
        if let Some((mut slot, mut tf, mut vis, mut root)) = q.iter_mut().nth(target_idx) {
            let dir = Vec3::new(
                rng.gen_range(-1.0..1.0),
                rng.gen_range(-1.0..1.0),
                rng.gen_range(-1.0..1.0),
            )
            .normalize_or_zero();
            let dir = if dir.length_squared() < 0.1 {
                Vec3::Y
            } else {
                dir
            };
            slot.active = true;
            slot.local_dir = dir;
            *vis = Visibility::Visible;
            root.0 = trophies.scenes[(ev.kind_index as usize) % 4].clone();
            let rot = Quat::from_rotation_arc(Vec3::Y, dir)
                * Quat::from_rotation_z(rng.gen_range(-0.6..0.6));
            tf.translation = dir * 0.86;
            tf.rotation = rot;
            tf.scale = Vec3::splat(0.45);
        }
    }
}

pub fn clear_stuck_trophies(mut q: Query<(&mut TrophySlot, &mut Visibility)>) {
    for (mut slot, mut vis) in &mut q {
        slot.active = false;
        *vis = Visibility::Hidden;
    }
}

#[derive(SystemParam)]
pub struct RunProgress<'w> {
    pub session: ResMut<'w, GameSession>,
    pub stats: ResMut<'w, RunStats>,
}

impl RunProgress<'_> {
    pub fn max_radius(&self) -> f32 {
        match self.session.mode {
            GameMode::ResortTour => MAX_TOUR_RADIUS,
            GameMode::EndlessCarnival => MAX_ENDLESS_RADIUS,
        }
    }

    fn update(&mut self, ball: &Snowball, dt: f32, in_climax: bool, effects: &mut BallEffects) {
        let session = &mut self.session;
        let stats = &mut self.stats;
        stats.distance_m = ball.d;
        let lap = crate::config::lap_for_distance(ball.d);
        if session.mode == GameMode::EndlessCarnival && lap > session.lap {
            session.lap = lap;
            effects.feedback.popup.send(DestructionPopupEvent {
                label: format!("ENDLESS LAP {lap}!"),
                detail: "Keep rolling downhill!".to_string(),
                big: true,
                gold: true,
            });
        }
        stats.max_diameter_m = stats.max_diameter_m.max(ball.radius * 2.0);
        if !in_climax {
            stats.elapsed_secs += dt;
        }
        if stats.combo_timer > 0.0 {
            stats.combo_timer = (stats.combo_timer - dt).max(0.0);
            if stats.combo_timer <= 0.0 {
                stats.combo = 0;
            }
        }

        // Detect base Crush Tier progression upgrades!
        let new_tier = base_crush_tier(ball.radius);
        if new_tier > session.last_tier {
            for tier in (session.last_tier + 1)..=new_tier {
                let label = crate::config::CRUSH_TIERS[(tier - 1) as usize].label;
                effects.tier.send(TierUpEvent {
                    new_tier: tier,
                    unlocked_label: label,
                });
            }
            session.last_tier = new_tier;
            effects.feedback.audio.play_fanfare(false);
            effects.feedback.snow.send(SnowBurstEvent {
                origin: ball.pos(),
                velocity: Vec3::new(0.0, 6.0, -ball.speed * 0.5),
                count: 26,
                spread: 8.5,
                confetti: true,
            });
        }
    }
}

/// Shared channels for snowball actions, bystander reactions and property impacts.
#[derive(SystemParam)]
pub struct ImpactFeedback<'w> {
    pub audio: Res<'w, AudioEngine>,
    pub rumble: EventWriter<'w, RumbleEvent>,
    pub snow: EventWriter<'w, SnowBurstEvent>,
    pub popup: EventWriter<'w, DestructionPopupEvent>,
}

#[derive(SystemParam)]
pub struct BallEffects<'w> {
    feedback: ImpactFeedback<'w>,
    shake: EventWriter<'w, ScreenShakeEvent>,
    wave: EventWriter<'w, GroundSlamWaveEvent>,
    tier: EventWriter<'w, TierUpEvent>,
}

impl Snowball {
    fn apply_controls(
        &mut self,
        input: &PlayerInput,
        dt: f32,
        in_climax: bool,
        effects: &mut BallEffects,
    ) {
        self.bounce_cooldown = (self.bounce_cooldown - dt).max(0.0);
        self.braking = !in_climax && input.brake > 0.15;
        self.scooping = !in_climax && input.scoop_held;

        if self.update_ram(if in_climax { 0.0 } else { input.ram }, dt) {
            effects.feedback.audio.play_sfx(SfxKind::RamBurst);
            effects.feedback.rumble.send(RumbleEvent {
                strong: 0.22,
                weak: 0.45,
                duration_secs: 0.18,
            });
        }
    }

    fn update_speed(&mut self, input: &PlayerInput, dt: f32, in_climax: bool) {
        let base_cruise = cruise_speed_for_distance(self.d);
        let target_speed = if in_climax {
            11.0
        } else if self.ramming {
            base_cruise + RAM_BONUS_SPEED * input.ram
        } else if self.braking {
            base_cruise + (BRAKE_MIN_SPEED - base_cruise) * input.brake
        } else {
            base_cruise
        };
        let speed_resp = if self.ramming { 4.2 } else { 2.4 };
        self.speed += (target_speed - self.speed) * (1.0 - (-speed_resp * dt).exp());
    }

    fn steer(&mut self, input: &PlayerInput, dt: f32, terrain: &MountainTerrain) {
        let size_drag = 1.0 + (self.radius - START_RADIUS) * 0.11;
        let brake_agility = if self.braking { 1.45 } else { 1.0 };
        let air_ctrl = if self.grounded { 1.0 } else { 0.58 };
        let steer_accel = (44.0 * brake_agility * air_ctrl) / size_drag;
        let max_vx = (19.0 * brake_agility) / (1.0 + (self.radius - START_RADIUS) * 0.06);

        self.vx += input.steer * steer_accel * dt;
        if input.steer.abs() < 0.08 && self.grounded {
            self.vx *= (-4.5 * dt).exp();
        }
        // Gentle terrain banking pushes back toward the valley center outside |u| > 36m.
        let cx = terrain.center_x(self.d);
        let u = self.x - cx;
        if u.abs() > PISTE_HALF_WIDTH - 4.0 {
            let excess = u.abs() - (PISTE_HALF_WIDTH - 4.0);
            self.vx -= u.signum() * (14.0 + excess * 4.5) * dt;
        }
        // Subtle corner drift hint so turns feel alive without throwing the player unfairly.
        self.vx += terrain.center_slope_dx(self.d) * self.speed * 0.14 * dt;
        self.vx = self.vx.clamp(-max_vx, max_vx);

        self.x += self.vx * dt;
        self.d += self.speed * dt;
        self.x = self.x.clamp(
            cx - (PISTE_HALF_WIDTH + 10.0),
            cx + (PISTE_HALF_WIDTH + 10.0),
        );
    }

    fn hop_or_slam(&mut self, effects: &mut BallEffects) {
        if self.grounded {
            self.grounded = false;
            self.airborne_time = 0.0;
            self.slamming = false;
            self.vy = (-self.speed * SLOPE_GRADE) + 12.6;
            effects.feedback.audio.play_sfx(SfxKind::Hop);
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

    fn follow_ground(&mut self, target_y: f32, ramp_grade: Option<f32>, dt: f32, max_radius: f32) {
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
        let growth = 0.028 * (self.speed / 15.0) / self.radius.powf(0.45);
        self.radius = (self.radius + growth * dt).min(max_radius);
    }

    fn fall(&mut self, ground_y: f32, target_y: f32, dt: f32, effects: &mut BallEffects) {
        self.airborne_time += dt;
        let grav = if self.slamming { 48.0 } else { 22.0 };
        self.vy -= grav * dt;
        self.y += self.vy * dt;
        if self.y <= target_y {
            let impact_v = (self.vy + self.speed * SLOPE_GRADE).abs();
            self.y = target_y;
            self.grounded = true;
            self.vy = -self.speed * SLOPE_GRADE;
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
        effects.feedback.audio.play_sfx(SfxKind::GroundSlam);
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
            effects.feedback.popup.send(DestructionPopupEvent {
                label: "SEISMIC SLAM!".to_string(),
                detail: "SHOCKWAVE!".to_string(),
                big: true,
                gold: true,
            });
        }
    }

    fn roll(&mut self, tf: &mut Transform, dt: f32) {
        // Visual rolling rotation around horizontal axis perpendicular to velocity
        let horiz = Vec3::new(self.vx, 0.0, -self.speed);
        let dist_step = horiz.length() * dt;
        if dist_step > 0.0001 {
            let axis = Vec3::new(-self.speed, 0.0, -self.vx).normalize_or_zero();
            if axis.length_squared() > 0.1 {
                let angle = dist_step / self.radius.max(0.5);
                self.roll_quat = (Quat::from_axis_angle(axis, angle) * self.roll_quat).normalize();
            }
        }

        tf.translation = self.pos();
        tf.rotation = self.roll_quat;
        tf.scale = Vec3::splat(self.radius);
    }

    fn snow_trail(&self, effects: &mut BallEffects, dt: f32) {
        let plumes_per_60hz_frame = if self.scooping { 0.95 } else { 0.55 };
        let plumes = plumes_per_60hz_frame * dt * 60.0 + rand::thread_rng().gen_range(0.0..1.0_f32);
        if self.grounded && plumes >= 1.0 {
            let spread = if self.scooping {
                self.radius * 1.9
            } else {
                self.radius * 0.9
            };
            effects.feedback.snow.send(SnowBurstEvent {
                origin: Vec3::new(
                    self.x,
                    self.y - self.radius * 0.65,
                    -self.d + self.radius * 0.6,
                ),
                velocity: Vec3::new(
                    self.vx * 0.25,
                    2.2 + if self.ramming { 2.0 } else { 0.0 },
                    3.5,
                ),
                count: plumes as u32 * if self.scooping { 3 } else { 1 },
                spread,
                confetti: false,
            });
        }
    }
}

pub fn step_snowball_physics(
    time: Res<Time>,
    state: Res<State<AppState>>,
    input: Res<PlayerInput>,
    terrain: Res<MountainTerrain>,
    mut progress: RunProgress,
    mut effects: BallEffects,
    mut ball_q: Query<(&mut Snowball, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut ball, mut tf)) = ball_q.get_single_mut() else {
        return;
    };

    if !matches!(*state.get(), AppState::Playing | AppState::FinaleClimax) {
        effects
            .feedback
            .audio
            .set_roll_state(0.0, ball.radius, false, false);
        return;
    }

    let in_climax = *state.get() == AppState::FinaleClimax;
    let time_scale = if in_climax { 0.42 } else { 1.0 };
    let dt = dt * time_scale;
    ball.apply_controls(&input, dt, in_climax, &mut effects);
    ball.update_speed(&input, dt, in_climax);
    ball.steer(&input, dt, &terrain);
    if !in_climax && input.hop_pressed {
        ball.hop_or_slam(&mut effects);
    }

    let (ground_y, ramp_grade) = terrain.ground_with_ramps(ball.x, ball.d);
    let target_y = ground_y + ball.radius * 0.94;
    if ball.grounded {
        ball.follow_ground(target_y, ramp_grade, dt, progress.max_radius());
    } else {
        ball.fall(ground_y, target_y, dt, &mut effects);
    }

    ball.roll(&mut tf, dt);
    ball.snow_trail(&mut effects, dt);
    progress.update(&ball, dt, in_climax, &mut effects);
    effects
        .feedback
        .audio
        .set_roll_state(ball.speed, ball.radius, ball.grounded, ball.braking);
}

pub fn update_camera_rig(
    time: Res<Time>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    ball_q: Query<&Snowball>,
    mut rig: ResMut<CameraRig>,
    mut shake_r: EventReader<ScreenShakeEvent>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut tf, mut proj)) = cam_q.get_single_mut() else {
        return;
    };

    for ev in shake_r.read() {
        rig.shake = (rig.shake + ev.strength).min(1.4);
    }
    rig.shake = (rig.shake - dt * 3.2).max(0.0);

    if *state.get() == AppState::Menu {
        rig.menu_time += dt;
        let sweep_d = 95.0 + (rig.menu_time * 0.14).sin() * 28.0;
        let cx = terrain.center_x(sweep_d);
        let gy = terrain.height_at(cx, sweep_d);
        let cam_pos = Vec3::new(
            cx + (rig.menu_time * 0.18).sin() * 24.0,
            gy + 16.5,
            -(sweep_d - 42.0),
        );
        let look = Vec3::new(cx, gy + 2.5, -(sweep_d + 22.0));
        tf.translation = cam_pos;
        tf.look_at(look, Vec3::Y);
        if let Projection::Perspective(ref mut p) = *proj {
            p.fov = 52.0_f32.to_radians();
        }
        rig.initialized = false;
        return;
    }

    let Ok(ball) = ball_q.get_single() else {
        return;
    };

    // Elevated 3/4 downhill chase camera giving 5-8 seconds of clear advance sightlines!
    let back = 17.0 + ball.radius * 3.8;
    let up = 11.5 + ball.radius * 2.4;
    let look_ahead = 26.0 + ball.radius * 2.5;
    let target_pos = Vec3::new(
        ball.x * 0.85 + terrain.center_x(ball.d) * 0.15,
        ball.y + up,
        -ball.d + back,
    );
    let look_d = ball.d + look_ahead;
    let look_y = terrain.height_at(ball.x, look_d) + 1.0 + ball.radius * 0.35;
    let target_look = Vec3::new(
        ball.x * 0.72 + terrain.center_x(look_d) * 0.28,
        look_y,
        -look_d,
    );

    if !rig.initialized {
        rig.pos = target_pos;
        rig.look = target_look;
        rig.initialized = true;
    } else {
        let k = 1.0 - (-6.2 * dt).exp();
        rig.pos = rig.pos.lerp(target_pos, k);
        rig.look = rig.look.lerp(target_look, k);
    }

    let shake_offset = if rig.shake > 0.01 {
        let t = time.elapsed_secs() * 52.0;
        Vec3::new(
            t.sin() * rig.shake * 0.45,
            (t * 1.3).cos() * rig.shake * 0.38,
            0.0,
        )
    } else {
        Vec3::ZERO
    };

    tf.translation = rig.pos + shake_offset;
    tf.look_at(rig.look + shake_offset * 0.3, Vec3::Y);

    if let Projection::Perspective(ref mut p) = *proj {
        let desired_fov = if ball.ramming { 58.0_f32 } else { 52.0_f32 }.to_radians();
        p.fov += (desired_fov - p.fov) * (1.0 - (-5.0 * dt).exp());
    }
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
