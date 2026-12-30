//! Reuse the same debris slots for each impact.
mod fragments;
mod halls;

use bevy::{prelude::*, render::primitives::Aabb};
use doom_resort::{
    config::MAX_DEBRIS,
    state::{AppState, DebrisBurstEvent, GameClock, SmashSfxKind},
    terrain::MountainTerrain,
    world_gen::Model,
};
pub(super) use halls::{attach_hall, cut_away_shell, light_halls};
use rand::Rng;
use std::collections::HashMap;

#[derive(Component, Default)]
pub struct DebrisChunk {
    vel: Vec3,
    ang_vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
    furniture_bounds: Option<Aabb>,
    bounce: f32,
    drag: f32,
    pub active: bool,
}

struct Fragment {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    bounce: f32,
    drag: f32,
}

#[derive(Resource)]
pub struct DebrisAssets {
    glass: Fragment,
    concrete: Fragment,
    wood: Fragment,
    newspaper: Fragment,
    branch: Fragment,
    panel: Fragment,
    tyre: Fragment,
    paint: HashMap<Model, Handle<Mesh>>,
    furniture: HashMap<Model, Vec<halls::Piece>>,
    pool: Vec<Entity>,
    next_slot: usize,
}

/// The first avalanche can hit a fence before any of the pooled effects have drawn.
pub(super) fn prepare_impacts(
    _: Trigger<crate::loading::SceneryReady>,
    mut commands: Commands,
    crest: Single<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), With<super::avalanche::Crest>>,
    debris: Res<DebrisAssets>,
    particles: Res<crate::particles::ParticleAssets>,
) {
    let mut sample = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((
            super::loading_sample(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
        ));
    };
    let (mesh, material) = *crest;
    sample(mesh, material);
    sample(&particles.ring_mesh, &particles.ring_mat);
    for fragment in [&debris.concrete, &debris.glass, &debris.tyre] {
        sample(&fragment.mesh, &fragment.material);
    }
}

fn vehicle_paint(meshes: &mut Assets<Mesh>) -> HashMap<Model, Handle<Mesh>> {
    // Match the body panels in tools/resort_assets/materials.py (linear RGB).
    [
        (Model::DaciaCream, [0.89, 0.84, 0.69]),
        (Model::DaciaBlue, [0.18, 0.35, 0.58]),
        (Model::DaciaRed, [0.69, 0.13, 0.13]),
        (Model::LadaNiva, [0.78, 0.54, 0.13]),
        (Model::TrabantCar, [0.45, 0.68, 0.61]),
        (Model::IkarusBus, [0.84, 0.58, 0.12]),
        (Model::TractorPlow, [0.82, 0.25, 0.09]),
    ]
    .into_iter()
    .map(|(model, color)| {
        (
            model,
            meshes.add(fragments::tint(fragments::panel(), Vec3::from_array(color))),
        )
    })
    .collect()
}

pub fn setup_debris_pool(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // The D3D12 sampler heap is shared by every loaded material. Store
    // colour in the small meshes and share three material bindings.
    let paint = vehicle_paint(&mut meshes);
    let rough = materials.add(StandardMaterial {
        perceptual_roughness: 0.87,
        ..default()
    });
    let mut fragment = |mesh: Mesh, material, bounce, drag| Fragment {
        mesh: meshes.add(mesh),
        material,
        bounce,
        drag,
    };
    let glass = fragment(
        fragments::glass(),
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.90, 1.0, 0.68),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.09,
            metallic: 0.12,
            ..default()
        }),
        0.16,
        0.82,
    );
    let concrete = fragment(
        fragments::tint(fragments::masonry(), Vec3::new(0.48, 0.42, 0.35)),
        rough.clone(),
        0.23,
        0.13,
    );
    let wood = fragment(
        fragments::tint(fragments::wood(), Vec3::new(0.38, 0.15, 0.04)),
        rough.clone(),
        0.37,
        0.48,
    );
    let branch = fragment(fragments::branch(), rough.clone(), 0.24, 1.20);
    let newspaper = fragment(fragments::newspaper(), rough.clone(), 0.10, 1.92);
    let panel = fragment(
        fragments::panel(),
        materials.add(StandardMaterial {
            metallic: 0.3,
            perceptual_roughness: 0.32,
            ..default()
        }),
        0.40,
        0.43,
    );
    let tyre = fragment(
        fragments::tint(
            Torus::new(0.15, 0.34)
                .mesh()
                .minor_resolution(6)
                .major_resolution(14)
                .build(),
            Vec3::splat(0.013),
        ),
        rough,
        0.68,
        0.18,
    );

    let mut pool = Vec::with_capacity(MAX_DEBRIS);
    for _ in 0..MAX_DEBRIS {
        let entity = commands.spawn((
            Mesh3d(concrete.mesh.clone()),
            MeshMaterial3d(concrete.material.clone()),
            Visibility::Hidden,
            // Bevy retains the first bounds when a pool slot changes mesh.
            Aabb::from_min_max(Vec3::splat(-1.3), Vec3::splat(1.3)),
            DebrisChunk::default(),
        ));
        pool.push(entity.id());
    }

    commands.insert_resource(DebrisAssets {
        glass,
        concrete,
        wood,
        newspaper,
        branch,
        panel,
        tyre,
        paint,
        furniture: HashMap::new(),
        pool,
        next_slot: 0,
    });
}

impl DebrisAssets {
    fn fragment(&self, ev: &DebrisBurstEvent, i: u32) -> &Fragment {
        if ev.model == Some(Model::Newsstand) && !i.is_multiple_of(3) {
            return &self.newspaper;
        }
        match ev.kind {
            SmashSfxKind::Concrete => &self.concrete,
            SmashSfxKind::Tree if !i.is_multiple_of(3) => &self.branch,
            SmashSfxKind::Wood | SmashSfxKind::Tree => &self.wood,
            SmashSfxKind::Glass => &self.glass,
            SmashSfxKind::Car => self.vehicle_fragment(i),
        }
    }

    fn vehicle_fragment(&self, i: u32) -> &Fragment {
        match i {
            0 | 1 => &self.tyre,
            i if i.is_multiple_of(4) => &self.glass,
            _ => &self.panel,
        }
    }

    fn mesh(&self, piece: &Fragment, model: Option<Model>) -> Handle<Mesh> {
        if piece.mesh == self.panel.mesh
            && let Some(paint) = model.and_then(|m| self.paint.get(&m))
        {
            return paint.clone();
        }
        piece.mesh.clone()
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
                let fragment = assets.fragment(ev, i);
                mat.0 = fragment.material.clone();
                chunk.launch(&mut tf, ev, fragment, &mut rng);
                if let Some(piece) = assets.furniture_piece(ev, i) {
                    mesh.0 = piece.mesh.clone();
                    piece.toss(&mut chunk, &mut tf, ev);
                } else {
                    mesh.0 = assets.mesh(fragment, ev.model);
                }
                *vis = Visibility::Inherited;
            }
        }
    }
}

impl DebrisChunk {
    fn launch(
        &mut self,
        tf: &mut Transform,
        ev: &DebrisBurstEvent,
        piece: &Fragment,
        rng: &mut impl Rng,
    ) {
        self.furniture_bounds = None;
        tf.translation = ev.source.translation
            + Vec3::Y * ev.burst_height
            + Vec3::new(
                rng.gen_range(-ev.scale..ev.scale),
                rng.gen_range(0.2..ev.scale * 1.4 + 0.8),
                rng.gen_range(-ev.scale..ev.scale),
            );
        self.size = rng.gen_range(0.56..1.24) * (ev.scale * 0.42).clamp(0.62, 1.85);
        tf.scale = Vec3::splat(self.size);
        self.vel = ev.velocity
            + Vec3::new(
                rng.gen_range(-11.0..11.0),
                rng.gen_range(3.0..11.0),
                rng.gen_range(-10.0..2.0),
            );
        self.ang_vel = Vec3::new(
            rng.gen_range(-9.0..9.0),
            rng.gen_range(-9.0..9.0),
            rng.gen_range(-9.0..9.0),
        );
        tf.rotation = Quat::from_scaled_axis(self.ang_vel * 0.25);
        self.bounce = piece.bounce;
        self.drag = piece.drag;
        self.life = 0.0;
        self.max_life = rng.gen_range(1.6..3.2);
        self.active = true;
    }

    fn advance(&mut self, tf: &mut Transform, terrain: &MountainTerrain, dt: f32) {
        self.vel *= (-self.drag * dt).exp();
        self.vel.y -= 24.0 * dt;
        tf.translation += self.vel * dt;
        tf.rotate(Quat::from_scaled_axis(self.ang_vel * dt));
        let scale = self.size * ((self.max_life - self.life) / 0.35).min(1.0);
        tf.scale = Vec3::splat(scale);
        // A seat can pivot below its centre. Project its rotated box onto the vertical.
        let clearance = self.furniture_bounds.map_or(0.22, |bounds| {
            let up = tf.rotation.inverse() * Vec3::Y;
            up.abs().dot(bounds.half_extents.into()) - up.dot(bounds.center.into())
        });
        let floor = terrain.height_at(tf.translation.x, -tf.translation.z) + clearance * scale;
        if tf.translation.y < floor {
            tf.translation.y = floor;
            self.vel.y = self.vel.y.abs() * self.bounce;
            self.vel.x *= 0.72;
            self.vel.z *= 0.72;
            self.ang_vel *= 0.70;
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
        c.advance(&mut tf, &terrain, dt);
    }
}

#[cfg(test)]
#[test]
fn the_pool_reuses_distinct_fragments_and_matches_the_struck_cars_paint() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_event::<DebrisBurstEvent>()
        .add_systems(Startup, setup_debris_pool)
        .add_systems(Update, spawn_debris_bursts);
    app.update();
    let world = app.world_mut();
    let assets = world.resource::<DebrisAssets>();
    let burst = |kind, model| DebrisBurstEvent {
        kind,
        model,
        source: Transform::IDENTITY,
        burst_height: 0.0,
        velocity: Vec3::ZERO,
        count: 12,
        scale: 1.0,
    };
    let car = burst(SmashSfxKind::Car, Some(Model::DaciaBlue));
    assert_eq!(assets.fragment(&car, 0).mesh, assets.tyre.mesh);
    assert_eq!(assets.fragment(&car, 4).mesh, assets.glass.mesh);
    let paint = assets.fragment(&car, 2);
    assert_eq!(paint.mesh, assets.panel.mesh);
    for model in [
        Model::DaciaBlue,
        Model::DaciaRed,
        Model::DaciaCream,
        Model::LadaNiva,
        Model::TrabantCar,
        Model::TractorPlow,
        Model::IkarusBus,
    ] {
        assert_eq!(assets.mesh(paint, Some(model)), assets.paint[&model]);
    }
    let tree = burst(SmashSfxKind::Tree, Some(Model::SpruceTall));
    assert_eq!(assets.fragment(&tree, 0).mesh, assets.wood.mesh);
    assert_eq!(assets.fragment(&tree, 1).mesh, assets.branch.mesh);
    let kiosk = burst(SmashSfxKind::Wood, Some(Model::Newsstand));
    assert_eq!(assets.fragment(&kiosk, 0).mesh, assets.wood.mesh);
    assert_eq!(assets.fragment(&kiosk, 1).mesh, assets.newspaper.mesh);
    assert!(assets.newspaper.drag > assets.wood.drag);
    let mesh = assets.paint[&Model::DaciaBlue].id();
    let enamel = assets.panel.material.id();
    assert_eq!(world.resource::<Assets<StandardMaterial>>().len(), 3);
    assert_ne!(mesh, assets.paint[&Model::DaciaRed].id());
    let slot = assets.pool[2];
    let tyre = assets.pool[0];
    world.get_mut::<Transform>(slot).unwrap().scale = Vec3::splat(0.01);
    world.send_event(car);
    app.update();
    let world = app.world_mut();
    let launched = world.get::<DebrisChunk>(slot).unwrap();
    assert_eq!(
        world.get::<Transform>(slot).unwrap().scale,
        Vec3::splat(launched.size)
    );
    assert_eq!(world.get::<Mesh3d>(slot).unwrap().id(), mesh);
    assert_eq!(
        world
            .get::<MeshMaterial3d<StandardMaterial>>(slot)
            .unwrap()
            .id(),
        enamel
    );
    assert!(
        world.get::<DebrisChunk>(tyre).unwrap().bounce
            > world.get::<DebrisChunk>(slot).unwrap().bounce
    );
    for _ in 0..(MAX_DEBRIS / 12 + 1) {
        world.send_event(tree.clone());
    }
    app.update();
    let world = app.world_mut();
    assert_ne!(world.get::<Mesh3d>(slot).unwrap().id(), mesh);
    assert_eq!(
        world.query::<&DebrisChunk>().iter(world).count(),
        MAX_DEBRIS
    );
}
