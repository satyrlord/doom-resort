//! Curved Carpathian valley terrain, leveled terraces, chunked mesh streaming,
//! 360-degree distant alpine mountain ring, and carved snow trench ribbon.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::primitives::Aabb;
use std::collections::HashMap;
use std::f32::consts::PI;

use crate::config::{
    CHUNK_COLS, CHUNK_LENGTH, CHUNK_ROWS, DESPAWN_BEHIND, PISTE_HALF_WIDTH, SLOPE_GRADE,
    SPAWN_AHEAD, TERRAIN_HALF_WIDTH,
};
use crate::preview::RequiredAssets;
use crate::snowball::Snowball;
use crate::state::AppState;

#[derive(Clone, Copy, Debug)]
pub struct TerracePad {
    pub x: f32,
    pub d: f32,
    pub half_w: f32,
    pub half_l: f32,
    pub target_y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct JumpRampSurface {
    pub x: f32,
    pub d_start: f32,
    pub length: f32,
    pub half_w: f32,
    pub height: f32,
    pub base_y: f32,
}

#[derive(Resource, Clone)]
pub struct MountainTerrain {
    pub p1: f32,
    pub p2: f32,
    pub p3: f32,
    pub terraces: Vec<TerracePad>,
    pub ramps: Vec<JumpRampSurface>,
}

impl Default for MountainTerrain {
    fn default() -> Self {
        Self::new(1984)
    }
}

impl MountainTerrain {
    pub fn new(seed: u32) -> Self {
        let s = seed as f32 * 0.137;
        Self {
            p1: s.sin() * PI,
            p2: (s * 1.7).cos() * PI,
            p3: (s * 0.6).sin() * PI,
            terraces: Vec::new(),
            ramps: Vec::new(),
        }
    }

    pub fn add_terrace(&mut self, x: f32, d: f32, half_w: f32, half_l: f32) -> f32 {
        let y = self.base_height(x, d);
        self.terraces.push(TerracePad {
            x,
            d,
            half_w,
            half_l,
            target_y: y,
        });
        y
    }

    pub fn add_ramp(&mut self, x: f32, d_start: f32, length: f32, half_w: f32, height: f32) -> f32 {
        let base_y = self.height_at(x, d_start);
        self.ramps.push(JumpRampSurface {
            x,
            d_start,
            length,
            half_w,
            height,
            base_y,
        });
        base_y
    }

    /// Smooth S-curve valley centerline as a function of downhill distance `d` (where Bevy z = -d).
    #[inline]
    pub fn center_x(&self, d: f32) -> f32 {
        // Keep the very start gentle and clear for opening sightlines.
        let fade = (d / 160.0).clamp(0.0, 1.0);
        let c = (d * 0.0042 + self.p1).sin() * 18.0
            + (d * 0.0085 + self.p2).sin() * 7.5
            + (d * 0.0019 + self.p3).sin() * 10.0;
        c * fade
    }

    #[inline]
    pub fn center_slope_dx(&self, d: f32) -> f32 {
        let e = 1.0;
        (self.center_x(d + e) - self.center_x(d - e)) / (2.0 * e)
    }

    #[inline]
    pub fn base_height(&self, x: f32, d: f32) -> f32 {
        let u = (x - self.center_x(d)).abs();
        let roll = (d * 0.017 + self.p2).sin() * 1.15
            + (d * 0.007 + self.p1).cos() * 1.45
            + ((x - self.center_x(d)) * 0.055).cos() * 0.25;
        let piste = -d * SLOPE_GRADE + roll;
        if u <= PISTE_HALF_WIDTH {
            piste
        } else {
            let t =
                ((u - PISTE_HALF_WIDTH) / (TERRAIN_HALF_WIDTH - PISTE_HALF_WIDTH)).clamp(0.0, 1.5);
            piste + t * t * 34.0
        }
    }

    /// Height including smoothstep-blended leveled resort terraces (zero floating corners!).
    pub fn height_at(&self, x: f32, d: f32) -> f32 {
        let mut h = self.base_height(x, d);
        let margin = 9.0_f32;
        for pad in &self.terraces {
            let dx = (x - pad.x).abs() - pad.half_w;
            let dd = (d - pad.d).abs() - pad.half_l;
            if dx >= margin || dd >= margin {
                continue;
            }
            let edge = dx.max(dd);
            let w = if edge <= 0.0 {
                1.0
            } else {
                let t = 1.0 - (edge / margin).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            h = h + (pad.target_y - h) * w;
        }
        h
    }

    /// Ground height for snowball physics, plus the grade of the kicker ramp under the ball.
    pub fn ground_with_ramps(&self, x: f32, d: f32) -> (f32, Option<f32>) {
        let mut h = self.height_at(x, d);
        let mut ramp_grade = None;
        for r in &self.ramps {
            if d >= r.d_start && d <= r.d_start + r.length && (x - r.x).abs() <= r.half_w {
                let t = ((d - r.d_start) / r.length).clamp(0.0, 1.0);
                let ry = r.base_y + r.height * t;
                if ry > h {
                    h = ry;
                    ramp_grade = Some(r.height / r.length);
                }
            }
        }
        (h, ramp_grade)
    }

    pub fn normal_at(&self, x: f32, d: f32) -> Vec3 {
        let e = 0.85;
        let hl = self.height_at(x - e, d);
        let hr = self.height_at(x + e, d);
        let hb = self.height_at(x, d - e); // +Z (uphill)
        let hf = self.height_at(x, d + e); // -Z (downhill)
                                           // Bevy z = -d, so dH/dz = (hb - hf) / (2e)
        let dhdx = (hr - hl) / (2.0 * e);
        let dhdz = (hb - hf) / (2.0 * e);
        Vec3::new(-dhdx, 1.0, -dhdz).normalize_or_zero()
    }

    pub fn prune_behind(&mut self, min_d: f32) {
        self.terraces.retain(|p| p.d + p.half_l > min_d - 40.0);
        self.ramps.retain(|r| r.d_start + r.length > min_d - 40.0);
    }
}

#[derive(Component)]
pub struct TerrainChunk;

#[derive(Component)]
pub struct AlpineRing;

#[derive(Component)]
pub struct TrenchMesh;

#[derive(Resource)]
pub struct TerrainVisuals {
    pub snow_material: Handle<StandardMaterial>,
    pub chunks: HashMap<i32, Entity>,
    pub trench_entity: Option<Entity>,
    pub trench_rows: Vec<(f32, f32, f32, bool)>, // (x, d, half_width, on_ground)
    pub last_trench_d: f32,
}

pub(crate) fn load_repeating_tex(
    asset_server: &AssetServer,
    path: &'static str,
    srgb: bool,
) -> Handle<Image> {
    asset_server.load_with_settings(path, move |settings: &mut ImageLoaderSettings| {
        settings.is_srgb = srgb;
        settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            address_mode_w: ImageAddressMode::Repeat,
            ..default()
        });
    })
}

pub fn setup_terrain_visuals(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let snow_alb = load_repeating_tex(&asset_server, "textures/snow_albedo.png", true);
    let snow_nrm = load_repeating_tex(&asset_server, "textures/snow_normal.png", false);
    let snow_rgh = load_repeating_tex(&asset_server, "textures/snow_roughness.png", false);

    let trench_alb = load_repeating_tex(&asset_server, "textures/trench_albedo.png", true);
    let trench_nrm = load_repeating_tex(&asset_server, "textures/trench_normal.png", false);
    for image in [&snow_alb, &snow_nrm, &snow_rgh, &trench_alb, &trench_nrm] {
        required.track(image);
    }

    let snow_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.99, 1.0),
        base_color_texture: Some(snow_alb),
        normal_map_texture: Some(snow_nrm),
        metallic_roughness_texture: Some(snow_rgh),
        perceptual_roughness: 0.85,
        metallic: 0.0,
        reflectance: 0.42,
        ..default()
    });

    let trench_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.84, 0.96),
        base_color_texture: Some(trench_alb),
        normal_map_texture: Some(trench_nrm),
        perceptual_roughness: 0.65,
        metallic: 0.0,
        ..default()
    });

    let mountain_ring_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.94,
        metallic: 0.0,
        cull_mode: None,
        ..default()
    });

    // Spawn 360-degree distant Carpathian alpine mountain ring following camera.
    let ring_mesh = meshes.add(build_alpine_ring_mesh());
    commands.spawn((
        Mesh3d(ring_mesh),
        MeshMaterial3d(mountain_ring_material.clone()),
        Transform::default(),
        AlpineRing,
    ));

    // Spawn empty carved snow trench ribbon.
    let trench_mesh = meshes.add(build_trench_mesh(&[]));
    let trench_entity = commands
        .spawn((
            Mesh3d(trench_mesh),
            MeshMaterial3d(trench_material.clone()),
            Transform::default(),
            TrenchMesh,
        ))
        .id();

    commands.insert_resource(TerrainVisuals {
        snow_material,
        chunks: HashMap::new(),
        trench_entity: Some(trench_entity),
        trench_rows: Vec::with_capacity(140),
        last_trench_d: -999.0,
    });
}

fn build_chunk_mesh(terrain: &MountainTerrain, chunk_idx: i32) -> Mesh {
    let d_start = chunk_idx as f32 * CHUNK_LENGTH;
    let cols = CHUNK_COLS;
    let rows = CHUNK_ROWS;
    let vert_count = (cols + 1) * (rows + 1);

    let mut positions = Vec::with_capacity(vert_count);
    let mut normals = Vec::with_capacity(vert_count);
    let mut uvs = Vec::with_capacity(vert_count);
    let mut colors = Vec::with_capacity(vert_count);

    for r in 0..=rows {
        let fr = r as f32 / rows as f32;
        let d = d_start + fr * CHUNK_LENGTH;
        let cx = terrain.center_x(d);
        for c in 0..=cols {
            let fc = c as f32 / cols as f32;
            let u = (fc * 2.0 - 1.0) * TERRAIN_HALF_WIDTH;
            let x = cx + u;
            let y = terrain.height_at(x, d);
            let n = terrain.normal_at(x, d);
            positions.push([x, y, -d]);
            normals.push([n.x, n.y, n.z]);
            uvs.push([u * 0.14, d * 0.14]);

            // Subtle alpine tinting on outer embankments so the central piste reads crisply.
            let bank = ((u.abs() - PISTE_HALF_WIDTH) / (TERRAIN_HALF_WIDTH - PISTE_HALF_WIDTH))
                .clamp(0.0, 1.0);
            let edge_tint = Color::srgb(1.0 - bank * 0.14, 1.0 - bank * 0.09, 1.0 - bank * 0.01);
            colors.push(edge_tint.to_linear().to_f32_array());
        }
    }

    let mut indices = Vec::with_capacity(cols * rows * 6);
    for r in 0..rows {
        for c in 0..cols {
            let a = (r * (cols + 1) + c) as u32;
            let b = a + 1;
            let c_idx = ((r + 1) * (cols + 1) + c) as u32;
            let d_idx = c_idx + 1;
            // Counter-clockwise winding facing +Y up in Bevy (z decreases with r).
            indices.push(a);
            indices.push(b);
            indices.push(c_idx);
            indices.push(b);
            indices.push(d_idx);
            indices.push(c_idx);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

fn build_alpine_ring_mesh() -> Mesh {
    let segs = 96usize;
    let inner_r = 460.0_f32;
    let mid_r = 720.0_f32;
    let outer_r = 1040.0_f32;

    let mut positions = Vec::with_capacity(segs * 3 + 3);
    let mut normals = Vec::with_capacity(segs * 3 + 3);
    let mut colors = Vec::with_capacity(segs * 3 + 3);
    let mut indices = Vec::new();

    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let ca = ang.cos();
        let sa = ang.sin();
        let ridge = (ang * 7.0).sin().abs() * 115.0
            + (ang * 13.0 + 1.4).sin().abs() * 78.0
            + (ang * 23.0 + 0.7).cos().abs() * 38.0
            + 75.0;
        let back_ridge = ridge * 1.42 + (ang * 11.0 + 2.1).sin().abs() * 68.0 + 55.0;

        // Inner base skirt (sits comfortably below camera downhill horizon)
        positions.push([ca * inner_r, -240.0, sa * inner_r]);
        normals.push([-ca, 0.3, -sa]);
        colors.push(Color::srgb(0.42, 0.50, 0.66).to_linear().to_f32_array());

        // Mid snow-capped peaks
        positions.push([ca * mid_r, ridge, sa * mid_r]);
        normals.push([-ca * 0.65, 0.76, -sa * 0.65]);
        colors.push(Color::srgb(0.95, 0.97, 1.0).to_linear().to_f32_array());

        // Outer taller glacial Carpathian ridge
        positions.push([ca * outer_r, back_ridge, sa * outer_r]);
        normals.push([-ca * 0.7, 0.71, -sa * 0.7]);
        colors.push(Color::srgb(0.76, 0.85, 0.96).to_linear().to_f32_array());
    }

    for i in 0..segs {
        let b = (i * 3) as u32;
        let n = ((i + 1) * 3) as u32;
        // Inner -> Mid (facing inward)
        indices.extend_from_slice(&[b, n, b + 1, b + 1, n, n + 1]);
        // Mid -> Outer (facing inward)
        indices.extend_from_slice(&[b + 1, n + 1, b + 2, b + 2, n + 1, n + 2]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

const TRENCH_PROFILE: [(f32, f32); 7] = [
    (-1.35, -0.02),
    (-1.05, 0.14),
    (-0.78, 0.24),
    (0.0, 0.03),
    (0.78, 0.24),
    (1.05, 0.14),
    (1.35, -0.02),
];

fn build_trench_mesh(_rows: &[(f32, f32, f32, bool)]) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, -50.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

fn build_trench_mesh_with_terrain(
    terrain: &MountainTerrain,
    rows: &[(f32, f32, f32, bool)],
) -> Mesh {
    if rows.len() < 2 {
        return build_trench_mesh(&[]);
    }

    let k = TRENCH_PROFILE.len();
    let mut positions = Vec::with_capacity(rows.len() * k);
    let mut normals = Vec::with_capacity(rows.len() * k);
    let mut uvs = Vec::with_capacity(rows.len() * k);
    let mut indices = Vec::with_capacity((rows.len() - 1) * (k - 1) * 6);

    for (ri, &(cx, d, hw, on_ground)) in rows.iter().enumerate() {
        let v = ri as f32 * 0.25;
        for (pi, &(px, py)) in TRENCH_PROFILE.iter().enumerate() {
            let x = cx + px * hw;
            let ground_y = terrain.height_at(x, d);
            let y = if on_ground {
                ground_y + py * (hw * 0.45).clamp(0.4, 1.8) + 0.04
            } else {
                ground_y - 1.5
            };
            positions.push([x, y, -d]);
            normals.push([0.0, 1.0, 0.2]);
            uvs.push([pi as f32 / (k - 1) as f32, v]);
        }
    }

    for r in 0..(rows.len() - 1) {
        if rows[r + 1].1 - rows[r].1 > 8.0 {
            continue;
        }
        for c in 0..(k - 1) {
            let a = (r * k + c) as u32;
            let b = a + 1;
            let c_idx = ((r + 1) * k + c) as u32;
            let d_idx = c_idx + 1;
            indices.extend_from_slice(&[a, b, c_idx, b, d_idx, c_idx]);
        }
    }

    if indices.is_empty() {
        return build_trench_mesh(&[]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn reset_terrain_chunks(
    commands: &mut Commands,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
) {
    for (_, ent) in visuals.chunks.drain() {
        commands.entity(ent).despawn_recursive();
    }
    visuals.trench_rows.clear();
    visuals.last_trench_d = -999.0;
    if let Some(te) = visuals.trench_entity {
        let empty = meshes.add(build_trench_mesh(&[]));
        commands.entity(te).insert(Mesh3d(empty)).remove::<Aabb>();
    }
}

/// Force-rebuild existing chunk meshes in-place after new terrace pads are registered.
pub fn refresh_chunk_mesh(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
    chunk_idx: i32,
) {
    let mesh = meshes.add(build_chunk_mesh(terrain, chunk_idx));
    if let Some(&ent) = visuals.chunks.get(&chunk_idx) {
        commands.entity(ent).insert(Mesh3d(mesh)).remove::<Aabb>();
    } else {
        let ent = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(visuals.snow_material.clone()),
                Transform::default(),
                TerrainChunk,
            ))
            .id();
        visuals.chunks.insert(chunk_idx, ent);
    }
}

pub fn stream_terrain_chunks(
    mut commands: Commands,
    terrain: Res<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    ball_q: Query<&Snowball>,
    mut ring_q: Query<&mut Transform, (With<AlpineRing>, Without<Camera3d>)>,
    cam_q: Query<&Transform, With<Camera3d>>,
) {
    let player_d = ball_q.get_single().map(|b| b.d).unwrap_or(0.0);
    let min_chunk = ((player_d - DESPAWN_BEHIND) / CHUNK_LENGTH).floor() as i32 - 1;
    let max_chunk = ((player_d + SPAWN_AHEAD) / CHUNK_LENGTH).ceil() as i32;

    for idx in min_chunk..=max_chunk {
        if !visuals.chunks.contains_key(&idx) {
            refresh_chunk_mesh(&mut commands, &terrain, &mut visuals, &mut meshes, idx);
        }
    }

    let stale: Vec<i32> = visuals
        .chunks
        .keys()
        .copied()
        .filter(|&k| k < min_chunk - 1 || k > max_chunk + 2)
        .collect();
    for k in stale {
        if let Some(ent) = visuals.chunks.remove(&k) {
            commands.entity(ent).despawn_recursive();
        }
    }

    if let Ok(cam_tf) = cam_q.get_single() {
        if let Ok(mut ring_tf) = ring_q.get_single_mut() {
            ring_tf.translation = Vec3::new(
                cam_tf.translation.x,
                cam_tf.translation.y - 30.0,
                cam_tf.translation.z,
            );
        }
    }
}

pub fn update_trench_ribbon(
    mut commands: Commands,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    ball_q: Query<&Snowball>,
) {
    if !matches!(*state.get(), AppState::Playing | AppState::FinaleClimax) {
        return;
    }
    let Ok(ball) = ball_q.get_single() else {
        return;
    };
    if ball.d >= visuals.last_trench_d && ball.d - visuals.last_trench_d < 1.05 {
        return;
    }
    if ball.d < visuals.last_trench_d
        || (visuals.last_trench_d >= 0.0 && ball.d - visuals.last_trench_d > 8.0)
    {
        visuals.trench_rows.clear();
    }
    visuals.last_trench_d = ball.d;
    let width_mult = if ball.scooping { 1.65 } else { 1.0 };
    let hw = (ball.radius * 0.92 * width_mult).max(0.8);
    visuals
        .trench_rows
        .push((ball.x, ball.d, hw, ball.grounded));
    if visuals.trench_rows.len() > 140 {
        visuals.trench_rows.remove(0);
    }
    if let Some(te) = visuals.trench_entity {
        let m = meshes.add(build_trench_mesh_with_terrain(
            &terrain,
            &visuals.trench_rows,
        ));
        // Bevy recalculates bounds only for entities without an Aabb.
        commands.entity(te).insert(Mesh3d(m)).remove::<Aabb>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrace_pad_flattens_terrain_accurately() {
        let mut t = MountainTerrain::new(1984);
        let pad_x = t.center_x(600.0);
        let target = t.add_terrace(pad_x, 600.0, 14.0, 12.0);
        assert!((t.height_at(pad_x, 600.0) - target).abs() < 1e-3);
        assert!((t.height_at(pad_x + 12.0, 610.0) - target).abs() < 1e-3);
        // Outside feather margin, height returns cleanly to base slope.
        let far_h = t.height_at(pad_x + 30.0, 600.0);
        let base_h = t.base_height(pad_x + 30.0, 600.0);
        assert!((far_h - base_h).abs() < 1e-3);
    }
}
