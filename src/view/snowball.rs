//! Snowball surface, visual rotation, and trophy slots.
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use noise::{NoiseFn, Perlin};
use rand::Rng;

use super::terrain::load_repeating_tex;
use crate::preview::RequiredAssets;
use doom_resort::config::MAX_TROPHIES;
use doom_resort::snowball::Snowball;
use doom_resort::state::{AppState, GameClock, SnowBurstEvent, TrophyAttachEvent};

#[derive(Component)]
pub struct TrophySlot;

#[derive(Resource)]
pub struct TrophyAssets {
    pub scenes: [Handle<Scene>; 4],
    slots: Vec<Entity>,
    pub next_slot: usize,
}

/// Project six grids onto a sphere, then displace the surface with noise.
fn build_snowball_mesh() -> Mesh {
    let perlin = Perlin::new(1984);
    let n = 14usize;
    let mut positions = Vec::with_capacity(6 * (n + 1) * (n + 1));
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
                indices.extend_from_slice(&[a, b, c_idx, b, d_idx, c_idx]);
            }
        }
    }

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
        .with_computed_smooth_normals()
}

pub fn setup_snowball(
    player: Single<Entity, With<Snowball>>,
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
    commands.entity(*player).insert((
        Mesh3d(ball_mesh),
        MeshMaterial3d(ball_mat),
        Transform::default(),
    ));
    let mut slots = Vec::with_capacity(MAX_TROPHIES);
    for i in 0..MAX_TROPHIES {
        let scene = trophy_scenes[i % trophy_scenes.len()].clone();
        let child = commands
            .spawn((
                SceneRoot(scene),
                Transform::IDENTITY,
                Visibility::Hidden,
                TrophySlot,
            ))
            .id();
        slots.push(child);
        commands.entity(*player).add_child(child);
    }

    commands.insert_resource(TrophyAssets {
        scenes: trophy_scenes,
        slots,
        next_slot: 0,
    });
}

pub fn attach_trophies(
    mut events: EventReader<TrophyAttachEvent>,
    mut trophies: ResMut<TrophyAssets>,
    mut q: Query<(&mut Transform, &mut Visibility, &mut SceneRoot), With<TrophySlot>>,
) {
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        let target_idx = trophies.next_slot;
        trophies.next_slot = (trophies.next_slot + 1) % MAX_TROPHIES;
        if let Ok((mut tf, mut vis, mut root)) = q.get_mut(trophies.slots[target_idx]) {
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
            *vis = Visibility::Visible;
            root.0 = trophies.scenes[ev.kind_index as usize % trophies.scenes.len()].clone();
            let rot = Quat::from_rotation_arc(Vec3::Y, dir)
                * Quat::from_rotation_z(rng.gen_range(-0.6..0.6));
            tf.translation = dir * 0.86;
            tf.rotation = rot;
            tf.scale = Vec3::splat(0.45);
        }
    }
}

pub fn roll_snowball(
    state: Res<State<AppState>>,
    clock: Res<GameClock>,
    mut player: Single<(&Snowball, &mut Transform)>,
) {
    if !state.get().in_run() {
        return;
    }
    let (ball, tf) = &mut *player;
    let dt = clock.ball_delta(*state.get());
    let horiz = Vec3::new(ball.vx, 0.0, -ball.speed);
    let dist_step = horiz.length() * dt;
    if dist_step > 0.0001 {
        let axis = Vec3::new(-ball.speed, 0.0, -ball.vx).normalize_or_zero();
        if axis.length_squared() > 0.1 {
            let angle = dist_step / ball.radius.max(0.5);
            tf.rotation = (Quat::from_axis_angle(axis, angle) * tf.rotation).normalize();
        }
    }

    tf.translation = ball.pos();
    tf.scale = Vec3::splat(ball.radius);
}

pub fn snow_trail(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    ball: Single<&Snowball>,
    mut snow: EventWriter<SnowBurstEvent>,
) {
    if !state.get().in_run() || !ball.grounded {
        return;
    }
    let dt = clock.ball_delta(*state.get());
    let plumes_per_60hz_frame = if ball.scooping { 0.95 } else { 0.55 };
    let plumes = plumes_per_60hz_frame * dt * 60.0 + rand::thread_rng().gen_range(0.0..1.0_f32);
    if plumes >= 1.0 {
        let spread = if ball.scooping {
            ball.radius * 1.9
        } else {
            ball.radius * 0.9
        };
        snow.send(SnowBurstEvent {
            origin: Vec3::new(
                ball.x,
                ball.y - ball.radius * 0.65,
                -ball.d + ball.radius * 0.6,
            ),
            velocity: Vec3::new(
                ball.vx * 0.25,
                2.2 + if ball.ramming { 2.0 } else { 0.0 },
                3.5,
            ),
            count: plumes as u32 * if ball.scooping { 3 } else { 1 },
            spread,
            confetti: false,
        });
    }
}
