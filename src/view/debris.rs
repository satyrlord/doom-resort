//! Reuse the same debris slots for each impact.
use bevy::prelude::*;
use doom_resort::{
    config::MAX_DEBRIS,
    state::{AppState, DebrisBurstEvent, GameClock, SmashSfxKind},
    terrain::MountainTerrain,
};
use rand::Rng;

#[derive(Component)]
pub struct DebrisChunk {
    pub vel: Vec3,
    pub ang_vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub active: bool,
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
            let slot = assets.next_slot;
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

pub fn update_debris(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut cq: Query<(&mut Transform, &mut Visibility, &mut DebrisChunk)>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let dt = clock.delta_secs;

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
}
