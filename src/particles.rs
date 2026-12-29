//! Snowfall, pooled powder and confetti, and ground-slam rings.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::primitives::Aabb;
use rand::Rng;

use doom_resort::config::MAX_PARTICLES;
use doom_resort::state::{AppState, GameClock, GroundSlamWaveEvent, SnowBurstEvent};

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub gravity: f32,
    pub start_scale: f32,
    pub active: bool,
}

#[derive(Component)]
pub struct AmbientFlake {
    origin: Vec2,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
pub struct SlamRing {
    pub max_radius: f32,
    pub age: f32,
    pub duration: f32,
}

#[derive(Resource)]
pub struct ParticleAssets {
    snow_mesh: Handle<Mesh>,
    paper_mesh: Handle<Mesh>,
    pub ring_mesh: Handle<Mesh>,
    pub snow_mat: Handle<StandardMaterial>,
    pub ring_mat: Handle<StandardMaterial>,
    pub confetti_mats: [Handle<StandardMaterial>; 3],
    pub pool: Vec<Entity>,
    pub next_slot: usize,
}

fn slam_torus() -> Torus {
    Torus::new(0.84, 1.0)
}

pub fn setup_particles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let snow_mesh = meshes.add(Sphere::new(0.20).mesh().ico(0).expect("icosahedron"));
    let paper_mesh = meshes.add(Cuboid::new(0.37, 0.018, 0.16));
    let ring_mesh = meshes.add(slam_torus());
    let snow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.98, 1.0),
        emissive: LinearRgba::rgb(0.18, 0.22, 0.28),
        perceptual_roughness: 0.7,
        ..default()
    });
    let ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.98, 1.0, 0.88),
        emissive: LinearRgba::rgb(0.55, 0.75, 1.0),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let confetti_mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.14, 0.14),
            emissive: LinearRgba::rgb(0.5, 0.08, 0.05),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.78, 0.20),
            emissive: LinearRgba::rgb(0.55, 0.42, 0.08),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.56, 0.78),
            emissive: LinearRgba::rgb(0.10, 0.30, 0.52),
            ..default()
        }),
    ];

    let mut pool = Vec::with_capacity(MAX_PARTICLES);
    for _ in 0..MAX_PARTICLES {
        let e = commands
            .spawn((
                NotShadowCaster,
                Mesh3d(snow_mesh.clone()),
                MeshMaterial3d(snow_mat.clone()),
                Transform::from_xyz(0.0, -500.0, 0.0),
                Visibility::Hidden,
                // Bevy retains the first bounds when a pool slot changes between snow and confetti.
                Aabb::from_min_max(Vec3::splat(-0.20), Vec3::splat(0.20)),
                Particle {
                    vel: Vec3::ZERO,
                    life: 0.0,
                    max_life: 1.0,
                    gravity: 9.8,
                    start_scale: 1.0,
                    active: false,
                },
            ))
            .id();
        pool.push(e);
    }

    spawn_snowfall(&mut commands);
    commands.insert_resource(ParticleAssets {
        snow_mesh,
        paper_mesh,
        ring_mesh,
        snow_mat,
        ring_mat,
        confetti_mats,
        pool,
        next_slot: 0,
    });
}

pub fn spawn_snow_bursts(
    mut events: EventReader<SnowBurstEvent>,
    mut assets: ResMut<ParticleAssets>,
    mut q: Query<(
        &mut Transform,
        &mut Visibility,
        &mut Particle,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        for _ in 0..ev.count {
            let slot = assets.next_slot;
            assets.next_slot = (assets.next_slot + 1) % assets.pool.len();
            let ent = assets.pool[slot];
            if let Ok((mut tf, mut vis, mut p, mut mesh, mut mat)) = q.get_mut(ent) {
                let offset = Vec3::new(
                    rng.gen_range(-ev.spread * 0.4..ev.spread * 0.4),
                    rng.gen_range(0.0..ev.spread * 0.25),
                    rng.gen_range(-ev.spread * 0.35..ev.spread * 0.35),
                );
                tf.translation = ev.origin + offset;
                let s = if ev.confetti {
                    rng.gen_range(0.73..1.36)
                } else {
                    rng.gen_range(0.45..1.35)
                };
                tf.scale = Vec3::splat(s);
                *vis = Visibility::Visible;
                if ev.confetti {
                    mesh.0 = assets.paper_mesh.clone();
                    mat.0 =
                        assets.confetti_mats[rng.gen_range(0..assets.confetti_mats.len())].clone();
                } else {
                    mesh.0 = assets.snow_mesh.clone();
                    mat.0 = assets.snow_mat.clone();
                }
                p.vel = ev.velocity
                    + Vec3::new(
                        rng.gen_range(-ev.spread..ev.spread),
                        rng.gen_range(1.2..ev.spread * 0.8 + 2.0),
                        rng.gen_range(-ev.spread * 0.5..ev.spread * 0.5),
                    );
                p.life = 0.0;
                p.max_life = if ev.confetti {
                    rng.gen_range(1.4..2.4)
                } else {
                    rng.gen_range(0.45..1.05)
                };
                p.gravity = if ev.confetti { 5.2 } else { 12.5 };
                p.start_scale = s;
                p.active = true;
            }
        }
    }
}

pub fn spawn_slam_waves(
    mut commands: Commands,
    assets: Res<ParticleAssets>,
    mut events: EventReader<GroundSlamWaveEvent>,
) {
    for ev in events.read() {
        commands.spawn((
            Mesh3d(assets.ring_mesh.clone()),
            MeshMaterial3d(assets.ring_mat.clone()),
            Transform::from_translation(ev.origin).with_scale(Vec3::new(0.6, 0.28, 0.6)),
            SlamRing {
                max_radius: ev.max_radius,
                age: 0.0,
                duration: 0.48,
            },
        ));
    }
}

pub fn update_particles(
    mut commands: Commands,
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    mut pq: Query<(&mut Transform, &mut Visibility, &mut Particle)>,
    mut rings: Query<(Entity, &mut Transform, &mut SlamRing), Without<Particle>>,
) {
    let dt = clock.delta_secs;
    if *state.get() == AppState::Paused {
        return;
    }

    for (mut tf, mut vis, mut p) in &mut pq {
        if !p.active {
            continue;
        }
        p.life += dt;
        if p.life >= p.max_life {
            p.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        p.vel.y -= p.gravity * dt;
        tf.translation += p.vel * dt;
        tf.rotate_local_x(dt * 4.5);
        tf.rotate_local_z(dt * 3.1);
        let remain = 1.0 - (p.life / p.max_life);
        tf.scale = Vec3::splat((p.start_scale * remain).max(0.05));
    }

    for (ent, mut tf, mut ring) in &mut rings {
        ring.age += dt;
        if ring.age >= ring.duration {
            commands.entity(ent).despawn_recursive();
            continue;
        }
        let t = ring.age / ring.duration;
        let ease = 1.0 - (1.0 - t).powf(2.4);
        let r = 0.6 + (ring.max_radius - 0.6) * ease;
        tf.scale = Vec3::new(r, 0.35 * (1.0 - t * 0.7), r);
    }
}

// A sparse screen-space layer below the HUD. Only the small flake quads
// need blending, even on a large window.
fn spawn_snowfall(commands: &mut Commands) {
    let mut rng = rand::thread_rng();
    commands
        .spawn((
            GlobalZIndex(1),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|sky| {
            for _ in 0..60 {
                let depth = rng.gen_range(0.0_f32..1.0).powi(2);
                let size = Val::Px(2.0 + 4.5 * depth);
                sky.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: size,
                        height: size,
                        ..default()
                    },
                    BorderRadius::MAX,
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.38 + 0.38 * depth)),
                    AmbientFlake {
                        origin: Vec2::new(rng.gen_range(0.0..102.0), rng.gen_range(0.0..102.0)),
                        speed: rng.gen_range(3.0..6.0) + 10.0 * depth,
                        phase: rng.gen_range(0.0..std::f32::consts::TAU),
                    },
                ));
            }
        });
}

pub fn update_snowfall(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    mut flakes: Query<(&AmbientFlake, &mut Node)>,
    book: Res<doom_resort::content::MapBook>,
    terrain: Res<doom_resort::terrain::MountainTerrain>,
    ball: Single<&doom_resort::snowball::Snowball>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let time = clock.elapsed_secs;
    let (here, next, mix) = book.transition(terrain.mode, ball.d);
    let density = |season| {
        use doom_resort::content::Season;
        match season {
            Season::Winter => 1.0,
            Season::Spring => 0.38,
            Season::Autumn => 0.2,
            Season::Summer => 0.0,
        }
    };
    let density = density(here.season) * (1.0 - mix) + density(next.season) * mix;
    for (flake, mut node) in &mut flakes {
        node.display = if flake.phase < density * std::f32::consts::TAU {
            Display::Flex
        } else {
            Display::None
        };
        let drop = time * flake.speed;
        let drift = (time * 1.3 + flake.phase).sin() * flake.speed * 0.12;
        node.left = Val::Percent((flake.origin.x + drop * 0.11 + drift).rem_euclid(102.0) - 1.0);
        node.top = Val::Percent((flake.origin.y + drop).rem_euclid(102.0) - 1.0);
    }
}

#[cfg(test)]
#[test]
fn slam_ring_has_a_valid_tube_and_unit_outer_radius() {
    let ring = slam_torus();
    assert!(ring.minor_radius > 0.0 && ring.inner_radius() > 0.0);
    assert_eq!(ring.outer_radius(), 1.0);
}

#[cfg(test)]
#[test]
fn particle_pool_bounds_enclose_both_snow_and_confetti_meshes() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Startup, setup_particles);
    app.update();
    let world = app.world();
    let assets = world.resource::<ParticleAssets>();
    let meshes = world.resource::<Assets<Mesh>>();
    let bounds = world.get::<Aabb>(assets.pool[0]).unwrap();
    let half = Vec3::from(bounds.half_extents);
    for handle in [&assets.snow_mesh, &assets.paper_mesh] {
        let points = meshes
            .get(handle)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        for &point in points {
            assert!(
                Vec3::from_array(point)
                    .abs()
                    .cmple(half + Vec3::splat(1e-5))
                    .all()
            );
        }
    }
}
