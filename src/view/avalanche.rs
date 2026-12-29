//! A rolling crest follows the ground under the avalanche. The uphill edge
//! lies low so the chase camera can see the ball, even with a small radius.
use super::terrain::append_grid_row;
use bevy::{
    pbr::NotShadowCaster,
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
        primitives::Aabb,
    },
};
use doom_resort::{
    config::{AVALANCHE_SECS, PISTE_HALF_WIDTH},
    snowball::{Avalanche, Snowball},
    state::AppState,
    terrain::MountainTerrain,
};

// Distance, height, scattering and opacity across the rolling front.
const PROFILE: [(f32, f32, f32, f32); 10] = [
    (0.24, -0.07, 0.38, 0.0),
    (0.38, 0.09, 0.65, 0.08),
    (0.58, 0.19, 0.84, 0.40),
    (0.66, 0.15, 0.54, 0.60),
    (0.74, 0.34, 0.53, 0.84),
    (0.78, 0.58, 0.79, 0.90),
    (0.85, 0.94, 1.0, 0.99),
    (0.91, 1.0, 1.05, 0.98),
    (0.98, 0.62, 0.8, 0.82),
    (1.0, -0.25, 0.50, 0.05),
];

const SWEEP: f32 = 2.52;

#[derive(Component)]
pub(crate) struct Crest {
    columns: usize,
}

#[derive(Component)]
pub(super) struct Spindrift {
    angle: f32,
    phase: f32,
    mist: bool,
}

impl Crest {
    fn mesh(&self) -> Mesh {
        let count = self.columns * PROFILE.len();
        let mut indices = Vec::with_capacity((self.columns - 1) * (PROFILE.len() - 1) * 6);
        let mut colors = Vec::with_capacity(count);
        let mut uvs = Vec::with_capacity(count);
        for (row, (radius, _, brightness, opacity)) in PROFILE.into_iter().enumerate() {
            if row > 0 {
                append_grid_row(&mut indices, row - 1, self.columns);
            }
            let tint = Vec3::new(0.25, 0.48, 0.86)
                .lerp(Vec3::new(0.93, 0.98, 1.0), brightness * brightness);
            for col in 0..self.columns {
                let angle = self.angle(col);
                let fade = (SWEEP - angle.abs()) * 1.6;
                uvs.push([angle * 2.4, radius * 2.4]);
                colors.push(
                    (tint * brightness)
                        .extend(opacity * fade.clamp(0.0, 1.0))
                        .to_array(),
                );
            }
        }
        Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; count])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_indices(Indices::U32(indices))
    }

    fn angle(&self, col: usize) -> f32 {
        SWEEP * (2.0 * col as f32 / (self.columns - 1) as f32 - 1.0)
    }

    fn roll(&self, mesh: &mut Mesh, front: &Front) {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            return;
        };
        for col in 0..self.columns {
            let angle = self.angle(col);
            let dir = Vec2::new(angle.sin(), -angle.cos());
            let crest = front.height(angle);
            let drift = (angle * 8.0 + front.time * 2.8).sin() * 0.035
                + (angle * 19.0 - front.time * 4.2).cos() * 0.022;
            for (row, &(radius, height, _, _)) in PROFILE.iter().enumerate() {
                let ripple = (angle * 23.0 + radius * 28.0 - front.time * 8.0).sin();
                let lift = if height < 0.0 {
                    height
                } else {
                    height * crest * (1.0 + 0.27 * ripple)
                };
                let eddy = (angle * 37.0 + ripple + front.time * 2.3).sin() * 0.024;
                let point = front.point(dir * (radius + drift + eddy * (1.0 - radius)), lift);
                positions[row * self.columns + col] = point.to_array();
            }
        }
        mesh.compute_smooth_normals();
    }
}

pub(super) fn setup(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    software: bool,
    powder: Handle<Image>,
    sprite: impl Fn(bool) -> (Mesh3d, MeshMaterial3d<StandardMaterial>),
) {
    let crest = Crest {
        columns: if software { 49 } else { 113 },
    };
    // The local bounds contain the largest wave on the steepest slopes.
    let mut entity = commands.spawn((
        Mesh3d(meshes.add(crest.mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(powder),
            perceptual_roughness: 0.84,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Aabb::from_min_max(Vec3::splat(-32.0), Vec3::splat(32.0)),
        NotShadowCaster,
        Visibility::Hidden,
        crest,
    ));
    let count = if software { 78 } else { 208 };
    entity.with_children(|root| {
        for i in 0..count {
            let mist = i % 2 == 0;
            root.spawn((
                sprite(mist),
                NotShadowCaster,
                Spindrift {
                    angle: (i as f32 / count as f32 - 0.5) * SWEEP * 2.0,
                    phase: (i as f32 * 0.618_034).fract(),
                    mist,
                },
            ));
        }
    });
}

struct Front<'a> {
    origin: Vec3,
    terrain: &'a MountainTerrain,
    wave: Avalanche,
    time: f32,
}

impl Front<'_> {
    fn point(&self, offset: Vec2, lift: f32) -> Vec3 {
        let mut delta = offset * self.wave.reach();
        let d = -self.origin.z - delta.y;
        let u = self.origin.x + delta.x - self.terrain.center_x(d);
        // Compress the leading edge against the bank. Up to two metres
        // of powder spill over the boundary, clear of the decorative trees.
        let excess = (u.abs() - PISTE_HALF_WIDTH).max(0.0);
        let spill = 2.0 / (2.0 + excess);
        delta.x -= u.signum() * excess * (1.0 - spill);
        let y = self.terrain.height_at(self.origin.x + delta.x, d);
        Vec3::new(delta.x, y - self.origin.y + lift * spill, delta.y)
    }

    fn height(&self, angle: f32) -> f32 {
        let taper = ((SWEEP - angle.abs()) * 1.7).clamp(0.0, 1.0);
        let wings = 1.0 - 0.32 * angle.cos().max(0.0);
        let rolls = 1.0
            + (angle * 9.0 + self.time * 3.5).sin() * 0.22
            + (angle * 17.0 - self.time * 4.4).cos() * 0.15;
        self.wave.strength() * self.wave.reach() * 0.16 * taper * wings * rolls
    }
}

impl Spindrift {
    fn fly(&self, front: &Front, pose: &mut Transform, camera: Quat) {
        let age = (self.phase + front.time * (1.2 + self.phase * 1.4)).fract();
        let arc = 4.0 * age * (1.0 - age);
        let angle = self.angle + (self.phase - 0.5) * age * 0.27;
        let dir = Vec2::new(angle.sin(), -angle.cos());
        let height = front.height(angle);
        let lift = height * (0.72 + arc * (0.72 + self.phase));
        pose.translation = front.point(dir * (0.97 - age * 0.38), lift);
        let size = if self.mist { 3.25 } else { 0.14 };
        let tilt = (self.phase - 0.5) * 0.8 + (age - 0.5) * 0.5 * self.angle.signum();
        pose.rotation = camera * Quat::from_rotation_z(tilt);
        pose.scale = Vec3::splat((size * height * arc).max(0.001));
    }
}

type ChaseCamera = (With<Camera3d>, Without<Crest>, Without<Spindrift>);

pub(super) fn update(
    state: Res<State<AppState>>,
    player: Single<&Snowball>,
    terrain: Res<MountainTerrain>,
    camera: Single<&Transform, ChaseCamera>,
    mut bank: Single<(&Crest, &Mesh3d, &mut Transform, &mut Visibility)>,
    mut spray: Query<(&Spindrift, &mut Transform), Without<Crest>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (crest, handle, pose, visible) = &mut *bank;
    let Some(wave) = player.avalanche() else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    if *state.get() != AppState::Playing {
        return;
    }
    let front = Front {
        origin: Vec3::new(player.x, terrain.height_at(player.x, player.d), -player.d),
        terrain: &terrain,
        wave,
        time: AVALANCHE_SECS - wave.remaining(),
    };
    visible.set_if_neq(Visibility::Inherited);
    pose.translation = front.origin;
    if let Some(mesh) = meshes.get_mut(handle.id()) {
        crest.roll(mesh, &front);
    }
    for (puff, mut pose) in &mut spray {
        puff.fly(&front, &mut pose, camera.rotation);
    }
}
