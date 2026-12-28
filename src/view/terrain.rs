//! Terrain meshes and the snowball track.

use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::primitives::Aabb;
use doom_resort::terrain::{MountainTerrain, TERRACE_MARGIN, TerraceAdded};
use std::collections::HashMap;

use crate::preview::RequiredAssets;
use doom_resort::config::{
    CHUNK_COLS, CHUNK_LENGTH, CHUNK_ROWS, DESPAWN_BEHIND, PISTE_HALF_WIDTH, SPAWN_AHEAD,
    TERRAIN_HALF_WIDTH,
};
use doom_resort::snowball::Snowball;
use doom_resort::state::AppState;

#[derive(Component)]
pub struct AlpineRing;

const MAX_TRENCH_ROWS: usize = 140;
const MAX_TRENCH_GAP: f32 = 8.0;

#[derive(Resource, Default)]
pub struct TerrainVisuals {
    pub snow_material: Handle<StandardMaterial>,
    pub chunks: HashMap<i32, Entity>,
    pub trench_entity: Option<Entity>,
    pub last_trench_d: Option<f32>,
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

    let ring_mesh = meshes.add(build_alpine_ring_mesh());
    commands.spawn((
        Mesh3d(ring_mesh),
        MeshMaterial3d(mountain_ring_material),
        Transform::default(),
        AlpineRing,
    ));

    let trench_mesh = meshes.add(empty_trench_mesh());
    let trench_entity = commands
        .spawn((
            Mesh3d(trench_mesh),
            MeshMaterial3d(trench_material),
            Transform::default(),
        ))
        .id();

    commands.insert_resource(TerrainVisuals {
        snow_material,
        trench_entity: Some(trench_entity),
        ..default()
    });
}

fn surface_mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices))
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
        let sample = terrain.surface_row(d);
        for c in 0..=cols {
            let fc = c as f32 / cols as f32;
            let u = (fc * 2.0 - 1.0) * TERRAIN_HALF_WIDTH;
            let x = cx + u;
            let (y, normal) = sample(x);
            positions.push([x, y, -d]);
            normals.push(normal.to_array());
            uvs.push([u * 0.14, d * 0.14]);

            let bank = ((u.abs() - PISTE_HALF_WIDTH) / (TERRAIN_HALF_WIDTH - PISTE_HALF_WIDTH))
                .clamp(0.0, 1.0);
            let edge_tint = Color::srgb(1.0 - bank * 0.14, 1.0 - bank * 0.09, 1.0 - bank * 0.01);
            colors.push(edge_tint.to_linear().to_f32_array());
        }
    }

    let mut indices = Vec::with_capacity(cols * rows * 6);
    for r in 0..rows {
        append_grid_row(&mut indices, r, cols + 1);
    }

    surface_mesh(positions, normals, indices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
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

    surface_mesh(positions, normals, indices).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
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

// A degenerate triangle keeps the mesh valid until two rows form a strip.
fn empty_trench_mesh() -> Mesh {
    surface_mesh(
        vec![[0.0, -50.0, 0.0]; 3],
        vec![[0.0, 1.0, 0.0]; 3],
        vec![0, 1, 2],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3])
}

const ROW_WIDTH: usize = TRENCH_PROFILE.len();
type TrenchRow = [[f32; 3]; ROW_WIDTH];

fn trench_row(terrain: &MountainTerrain, ball: &Snowball) -> TrenchRow {
    let hw = (ball.scoop_radius() * 0.92).max(0.8);
    let height = (hw * 0.45).clamp(0.4, 1.8);
    TRENCH_PROFILE.map(|(px, py)| {
        let x = ball.x + px * hw;
        let ground = terrain.height_at(x, ball.d);
        let y = if ball.grounded {
            ground + py * height + 0.04
        } else {
            ground - 1.5
        };
        [x, y, -ball.d]
    })
}

fn start_trench(row: TrenchRow) -> Mesh {
    let capacity = MAX_TRENCH_ROWS * ROW_WIDTH;
    let mut positions = Vec::with_capacity(capacity);
    positions.extend_from_slice(&row);
    let mut mesh = surface_mesh(
        positions,
        Vec::with_capacity(capacity),
        Vec::with_capacity((MAX_TRENCH_ROWS - 1) * (ROW_WIDTH - 1) * 6),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        Vec::<[f32; 2]>::with_capacity(capacity),
    );
    extend_trench_grid(&mut mesh, 0);
    mesh
}

fn append_trench_row(mesh: &mut Mesh, row: TrenchRow) {
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!("The trench has three position coordinates per vertex.");
    };

    // Once the strip is full, the grid, UVs and normals stay fixed. Only the
    // positions slide. Old samples keep the surface they crossed, even after pruning.
    if positions.len() == ROW_WIDTH * MAX_TRENCH_ROWS {
        positions.copy_within(ROW_WIDTH.., 0);
        let tail = positions.len() - ROW_WIDTH;
        positions[tail..].copy_from_slice(&row);
        return;
    }
    let index = positions.len() / ROW_WIDTH;
    positions.extend_from_slice(&row);
    extend_trench_grid(mesh, index);
}

fn extend_trench_grid(mesh: &mut Mesh, index: usize) {
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    else {
        unreachable!("The trench requires normals.");
    };
    normals.resize((index + 1) * ROW_WIDTH, [0.0, 1.0, 0.2]);
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    else {
        unreachable!("The trench requires texture coordinates.");
    };
    for column in 0..ROW_WIDTH {
        uvs.push([column as f32 / (ROW_WIDTH - 1) as f32, index as f32 * 0.25]);
    }
    let Some(Indices::U32(indices)) = mesh.indices_mut() else {
        unreachable!("The trench requires 32-bit indices.");
    };
    if index == 0 {
        indices.extend_from_slice(&[0, 0, 0]);
        return;
    }
    if index == 1 {
        indices.clear();
    }
    append_grid_row(indices, index - 1, ROW_WIDTH);
}

fn append_grid_row(indices: &mut Vec<u32>, row: usize, stride: usize) {
    for column in 0..stride - 1 {
        let a = (row * stride + column) as u32;
        let b = a + 1;
        let c = a + stride as u32;
        indices.extend_from_slice(&[a, b, c, b, c + 1, c]);
    }
}

pub fn reset_terrain_chunks(
    commands: &mut Commands,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
) {
    for (_, ent) in visuals.chunks.drain() {
        commands.entity(ent).despawn_recursive();
    }
    visuals.last_trench_d = None;
    if let Some(te) = visuals.trench_entity {
        let empty = meshes.add(empty_trench_mesh());
        commands.entity(te).insert(Mesh3d(empty)).remove::<Aabb>();
    }
}

/// Create a chunk or rebuild it after a terrace changes the terrain.
fn refresh_chunk_mesh(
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
            ))
            .id();
        visuals.chunks.insert(chunk_idx, ent);
    }
}

type AlpineRingFilter = (With<AlpineRing>, Without<Camera3d>);

pub fn stream_terrain_chunks(
    mut commands: Commands,
    terrain: Res<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    ball_q: Query<&Snowball>,
    mut ring_q: Query<&mut Transform, AlpineRingFilter>,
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

    let keep = min_chunk - 1..=max_chunk + 2;
    visuals.chunks.retain(|idx, entity| {
        if keep.contains(idx) {
            return true;
        }
        commands.entity(*entity).despawn_recursive();
        false
    });

    if let (Ok(cam_tf), Ok(mut ring_tf)) = (cam_q.get_single(), ring_q.get_single_mut()) {
        ring_tf.translation = cam_tf.translation - Vec3::Y * 30.0;
    }
}

pub fn update_trench_ribbon(
    mut commands: Commands,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    ball: Single<&Snowball>,
    mut handles: Query<&mut Mesh3d>,
) {
    if !state.get().in_run() {
        return;
    }
    let Some(entity) = visuals.trench_entity else {
        return;
    };
    let Ok(mut handle) = handles.get_mut(entity) else {
        return;
    };
    let step = visuals.last_trench_d.map(|d| ball.d - d);
    if step.is_some_and(|s| (0.0..1.05).contains(&s)) {
        return;
    }

    // Move the private CPU buffers to a fresh asset ID. Bevy 0.15 releases
    // render allocations on handle retirement, not when a mesh is modified.
    let previous = meshes.remove(handle.id());
    let row = trench_row(&terrain, &ball);
    let mesh = match (previous, step) {
        (Some(mut mesh), Some(0.0..=MAX_TRENCH_GAP)) => {
            append_trench_row(&mut mesh, row);
            mesh
        }
        _ => start_trench(row),
    };
    visuals.last_trench_d = Some(ball.d);
    handle.0 = meshes.add(mesh);
    // Bevy recalculates bounds only for entities without an Aabb.
    commands.entity(entity).remove::<Aabb>();
}

/// Only rebuild existing chunks whose vertices or normal samples touch a new terrace.
/// Chunks created later read the complete terrain directly.
pub fn refresh_terraces(
    mut commands: Commands,
    mut terraces: EventReader<TerraceAdded>,
    terrain: Res<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for TerraceAdded(pad) in terraces.read() {
        let reach = pad.half_l + TERRACE_MARGIN + 1.0;
        let first = ((pad.d - reach) / CHUNK_LENGTH).floor() as i32;
        let last = ((pad.d + reach) / CHUNK_LENGTH).floor() as i32;
        for index in first..=last {
            if visuals.chunks.contains_key(&index) {
                refresh_chunk_mesh(&mut commands, &terrain, &mut visuals, &mut meshes, index);
            }
        }
    }
}
