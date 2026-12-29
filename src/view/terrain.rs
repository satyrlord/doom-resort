//! Terrain meshes and the snowball track.

use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use doom_resort::terrain::MountainTerrain;
use std::collections::HashMap;

use super::landscape;
use super::track::{SnowSurface, SnowTrack};
use crate::preview::RequiredAssets;
use doom_resort::config::{
    CHUNK_LENGTH, CHUNK_ROWS, DESPAWN_BEHIND, PISTE_HALF_WIDTH, TERRAIN_HALF_WIDTH,
};
use doom_resort::content::{MapBook, Season, Zone};
use doom_resort::routes::{District, GameMode};
use doom_resort::snowball::Snowball;

const PANORAMA_RADIUS: f32 = 580.0;

#[derive(Component)]
pub struct AlpineRing {
    winter: Handle<StandardMaterial>,
    valley: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct TerrainVisuals {
    pub snow_material: Handle<SnowSurface>,
    pub scenery: Handle<StandardMaterial>,
    pub limestone: Handle<StandardMaterial>,
    pub software: bool,
    pub chunks: HashMap<i32, Entity>,
    pub last_track_d: Option<f32>,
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
    mut surfaces: ResMut<Assets<SnowSurface>>,
    software: Option<Res<crate::display::SoftwareRenderer>>,
) {
    let snow_alb = load_repeating_tex(&asset_server, "textures/snow_albedo.png", true);
    let snow_nrm = load_repeating_tex(&asset_server, "textures/snow_normal.png", false);
    let snow_rgh = load_repeating_tex(&asset_server, "textures/snow_roughness.png", false);

    let trench_alb = load_repeating_tex(&asset_server, "textures/trench_albedo.png", true);
    let trench_nrm = load_repeating_tex(&asset_server, "textures/trench_normal.png", false);
    let limestone = load_repeating_tex(&asset_server, "textures/limestone.png", true);
    required.track(&limestone);
    for image in [&snow_alb, &snow_nrm, &snow_rgh, &trench_alb, &trench_nrm] {
        required.track(image);
    }

    let base = StandardMaterial {
        base_color: Color::srgb(0.98, 0.99, 1.0),
        base_color_texture: Some(snow_alb),
        normal_map_texture: Some(snow_nrm),
        // The snow generator measures positive Y down the image.
        flip_normal_map_y: true,
        metallic_roughness_texture: Some(snow_rgh),
        perceptual_roughness: 0.85,
        metallic: 0.0,
        reflectance: 0.42,
        ..default()
    };
    let snow_material = surfaces.add(SnowSurface {
        base,
        extension: SnowTrack::new(trench_alb, trench_nrm),
    });

    let mut panorama = |path| {
        let map = asset_server.load(path);
        required.track(&map);
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.86, 0.93),
            base_color_texture: Some(map),
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            cull_mode: None,
            ..default()
        })
    };
    let views = AlpineRing {
        winter: panorama("textures/lago_disola.png"),
        valley: panorama("textures/alps_field.png"),
    };
    commands.spawn((
        Mesh3d(meshes.add(build_alpine_ring_mesh())),
        MeshMaterial3d(views.winter.clone()),
        Transform::default(),
        bevy::pbr::NotShadowCaster,
        bevy::pbr::NotShadowReceiver,
        views,
    ));

    commands.insert_resource(TerrainVisuals {
        snow_material,
        software: software.is_some(),
        limestone: materials.add(StandardMaterial {
            base_color_texture: Some(limestone),
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            ..default()
        }),
        scenery: materials.add(StandardMaterial {
            perceptual_roughness: 0.93,
            ..default()
        }),
        ..default()
    });
}

fn surface_mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices))
}

// Narrow strips at the wheel ruts and kerbs. Both halves share the centre vertex.
const OFFSETS: &[f32] = &[
    0.0,
    0.12,
    0.26,
    1.8,
    2.1,
    2.4,
    3.54,
    3.84,
    4.14,
    5.85,
    6.1,
    6.48,
    7.0,
    8.5,
    9.0,
    12.0,
    16.0,
    20.0,
    24.0,
    28.0,
    32.0,
    36.0,
    40.0,
    46.0,
    52.0,
    56.0,
    60.0,
    64.0,
    68.0,
    72.0,
    76.0,
    80.0,
    84.0,
    88.0,
    92.0,
    TERRAIN_HALF_WIDTH,
];

fn surface_color(zone: &Zone, u: f32, d: f32, junction: f32, plaza: f32) -> [f32; 4] {
    let edge =
        ((u.abs() - PISTE_HALF_WIDTH) / (TERRAIN_HALF_WIDTH - PISTE_HALF_WIDTH)).clamp(0.0, 1.0);
    let ripples = (u * 0.45 + d * 0.07).cos() * (d * 0.18 + u * 0.15).sin();
    let snow = Vec3::new(0.82, 0.87, 0.95) + ripples * 0.032 - Vec3::new(0.26, 0.24, 0.16) * edge;
    let base = ground_cover(zone.season, u, d, snow, ripples);
    let color = match zone.district {
        District::Summit => base,
        _ if u.abs() > 8.6 => base,
        District::Village => base.lerp(street(u.abs(), d), 0.65),
        _ => base.lerp(street(u.abs(), d), 0.85),
    };
    let road = color.lerp(Vec3::new(0.52, 0.54, 0.57), junction * (1.0 - edge));
    let stone = Vec3::new(0.61, 0.63, 0.68) + ripples * 0.07;
    let color = road.lerp(stone, plaza * (1.0 - edge));
    Color::srgb(color.x, color.y, color.z)
        .to_linear()
        .to_f32_array()
}

fn ground_cover(season: Season, u: f32, d: f32, snow: Vec3, ripples: f32) -> Vec3 {
    let grass = match season {
        Season::Winter => snow,
        Season::Spring => Vec3::new(0.34, 0.46, 0.32),
        Season::Summer => Vec3::new(0.42, 0.58, 0.26),
        Season::Autumn => Vec3::new(0.49, 0.39, 0.26),
    };
    let fringe = ((u.abs() - 13.0 + 5.0 * (d * 0.06 + u * 0.05).sin()) / 16.0).clamp(0.0, 1.0);
    let thaw = match season {
        Season::Summer => 1.0,
        _ => (0.62 + 0.29 * ripples + 0.22 * (u * 0.17 - d * 0.08).sin()).clamp(0.0, 1.0),
    };
    snow.lerp(grass, fringe * thaw)
}

fn street(u: f32, d: f32) -> Vec3 {
    let shade = if u < 0.2 && d.rem_euclid(12.0) < 6.0 {
        0.91
    } else if (u - 2.1).abs() < 0.25 || (u - 3.84).abs() < 0.25 {
        0.29
    } else if u < 6.0 {
        0.46
    } else if (7.0..9.0).contains(&u) {
        0.79
    } else {
        0.99
    };
    Vec3::new(shade * 0.93, shade * 0.97, shade)
}

fn build_chunk_mesh(terrain: &MountainTerrain, maps: &MapBook, chunk_idx: i32) -> Mesh {
    let d_start = chunk_idx as f32 * CHUNK_LENGTH;
    let cols = (OFFSETS.len() - 1) * 2;
    let rows = CHUNK_ROWS;
    let vert_count = (cols + 1) * (rows + 1);

    let mut positions = Vec::with_capacity(vert_count);
    let mut normals = Vec::with_capacity(vert_count);
    let mut tangents = Vec::with_capacity(vert_count);
    let mut uvs = Vec::with_capacity(vert_count);
    let mut colors = Vec::with_capacity(vert_count);

    for r in 0..=rows {
        let fr = r as f32 / rows as f32;
        let d = d_start + fr * CHUNK_LENGTH;
        let cx = terrain.center_x(d);
        let sample = landscape::snow_row(terrain, d);
        let (zone, next, mix) = maps.transition(terrain.mode, d);
        let junction = terrain
            .mode
            .route()
            .crossings
            .iter()
            .map(|&at| (2.1 - (f32::from(at) - d).abs() / 3.0).clamp(0.0, 1.0))
            .fold(0.0_f32, f32::max);
        let plaza = ((d - terrain.mode.distance() + 92.0) / 15.0).clamp(0.0, 1.0);
        for c in 0..=cols {
            let u = OFFSETS[c.abs_diff(cols / 2)] * if c < cols / 2 { -1.0 } else { 1.0 };
            let x = cx + u;
            let (y, normal) = sample(x);
            positions.push([x, y, -d]);
            normals.push(normal.to_array());
            // U runs across a row at fixed Z. Derive its direction from the
            // shared height samples so adjacent chunks agree at the seam.
            let across = Vec3::new(normal.y, -normal.x, 0.0).normalize();
            tangents.push(across.extend(-1.0).to_array());
            uvs.push([u * 0.36, d * 0.36]);

            let color = surface_color(zone, u, d, junction, plaza);
            colors.push(if mix > 0.0 {
                let other = surface_color(next, u, d, junction, plaza);
                Vec4::from_array(color)
                    .lerp(Vec4::from_array(other), mix)
                    .to_array()
            } else {
                color
            });
        }
    }

    let mut indices = Vec::with_capacity(cols * rows * 6);
    for r in 0..rows {
        append_grid_row(&mut indices, r, cols + 1);
    }

    surface_mesh(positions, normals, indices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn build_alpine_ring_mesh() -> Mesh {
    // At the valley floor the foreground hides the bottom strip. On steep
    // slopes the extra skirt fills the space between the piste and the skyline.
    const SAMPLES: usize = 64;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for (row, (height, v)) in [
        (-560.0, 0.514),
        (-125.0, 0.486),
        (195.0, 0.325),
        (620.0, 0.09),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..=SAMPLES {
            let u = i as f32 / SAMPLES as f32;
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            positions.push([-PANORAMA_RADIUS * s, height, PANORAMA_RADIUS * c]);
            uvs.push([u, v]);
        }
        if row > 0 {
            append_grid_row(&mut indices, row - 1, SAMPLES + 1);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    surface_mesh(positions, normals, indices).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

type Horizon<'a> = (
    &'a AlpineRing,
    &'a mut Transform,
    &'a mut MeshMaterial3d<StandardMaterial>,
);

impl AlpineRing {
    fn view(&self, mode: GameMode) -> (&Handle<StandardMaterial>, f32) {
        match mode {
            GameMode::Direct => (&self.winter, 0.777),
            GameMode::Standard => (&self.valley, 0.459),
            GameMode::Scenic => (&self.valley, 0.684),
            GameMode::Extended => (&self.winter, 0.885),
        }
    }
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
    surfaces: &mut Assets<SnowSurface>,
) {
    for (_, ent) in visuals.chunks.drain() {
        commands.entity(ent).despawn_recursive();
    }
    visuals.last_track_d = None;
    if let Some(snow) = surfaces.get_mut(&visuals.snow_material) {
        snow.extension.clear();
    }
}

/// Paint two rows across the full width of the run. Follow the same ground as the ball.
fn finish_line(terrain: &MountainTerrain) -> Mesh {
    let finish = terrain.mode.distance();
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for row in 0..2 {
        for col in -23..23 {
            let ink = if (row + col) % 2 == 0 {
                Color::srgb(0.13, 0.12, 0.15)
            } else {
                Color::WHITE
            };
            let first = positions.len() as u32;
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let d = finish + (row + dz - 1) as f32 * 2.0;
                let x = terrain.center_x(d) + (col + dx) as f32 * 2.0;
                positions.push([x, terrain.height_at(x, d) + 0.045, -d]);
                colors.push(ink.to_linear().to_f32_array());
            }
            indices.extend([0, 1, 2, 1, 3, 2].map(|i| first + i));
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    surface_mesh(positions, normals, indices).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn spawn_chunk(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    maps: &MapBook,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
    chunk_idx: i32,
) {
    let mesh = meshes.add(build_chunk_mesh(terrain, maps, chunk_idx));
    let mut entity = commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(visuals.snow_material.clone()),
        Transform::default(),
    ));
    let start = chunk_idx as f32 * CHUNK_LENGTH;
    let banks = landscape::banks(terrain, maps, start, visuals.software);
    entity.with_child((
        Mesh3d(meshes.add(banks.stone)),
        MeshMaterial3d(visuals.limestone.clone()),
        bevy::pbr::NotShadowCaster,
    ));
    // Both levels must fade from the same world origin. Bevy measures the
    // shader's distance from the transform, not from individual vertices.
    let d = start + CHUNK_LENGTH * 0.5;
    let (x, y) = terrain.mode.route().position(d);
    let origin = Vec3::new(x, y, -d);
    entity.with_children(|root| {
        for (trees, range) in banks.trees {
            let mut forest = root.spawn((
                Mesh3d(meshes.add(trees.translated_by(-origin))),
                MeshMaterial3d(visuals.scenery.clone()),
                Transform::from_translation(origin),
                range,
            ));
            if visuals.software {
                forest.insert(bevy::pbr::NotShadowCaster);
            }
        }
    });
    if (start..start + CHUNK_LENGTH).contains(&terrain.mode.distance()) {
        entity.with_child((
            Mesh3d(meshes.add(finish_line(terrain))),
            MeshMaterial3d(visuals.scenery.clone()),
            bevy::pbr::NotShadowCaster,
        ));
    }
    visuals.chunks.insert(chunk_idx, entity.id());
}

fn chunk_window(player_d: f32, cam_d: f32, finish: f32) -> std::ops::RangeInclusive<i32> {
    // At the finish the camera turns uphill. Retain the last part of the valley
    // as the player approaches it to avoid rebuilding it during the orbit.
    let tail = (player_d - DESPAWN_BEHIND).min(finish - PANORAMA_RADIUS);
    let min_chunk = (tail / CHUNK_LENGTH).floor() as i32 - 1;
    // Hide the leading edge behind the panorama, including during the menu sweep.
    let lead = player_d.max(cam_d);
    let max_chunk = ((lead + PANORAMA_RADIUS) / CHUNK_LENGTH).ceil() as i32;
    min_chunk..=max_chunk
}

pub fn stream_terrain_chunks(
    mut commands: Commands,
    (terrain, maps): (Res<MountainTerrain>, Res<MapBook>),
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    ball_q: Query<&Snowball>,
    mut ring_q: Query<Horizon, Without<Camera3d>>,
    cam_q: Query<&Transform, With<Camera3d>>,
) {
    let player_d = ball_q.get_single().map_or(0.0, |b| b.d);
    let cam_tf = cam_q.get_single().ok();
    let cam_d = cam_tf.map_or(player_d, |tf| -tf.translation.z);
    let window = chunk_window(player_d, cam_d, terrain.mode.distance());

    for idx in window.clone() {
        if !visuals.chunks.contains_key(&idx) {
            spawn_chunk(
                &mut commands,
                &terrain,
                &maps,
                &mut visuals,
                &mut meshes,
                idx,
            );
        }
    }

    let keep = *window.start() - 1..=*window.end() + 2;
    visuals.chunks.retain(|idx, entity| {
        if keep.contains(idx) {
            return true;
        }
        commands.entity(*entity).despawn_recursive();
        false
    });

    if let (Some(cam_tf), Ok((views, mut ring, mut material))) = (cam_tf, ring_q.get_single_mut()) {
        let (texture, angle) = views.view(terrain.mode);
        if &material.0 != texture {
            material.0 = texture.clone();
        }
        let profile = terrain.mode.route();
        let drop = profile.position(player_d).1 - profile.position(player_d + 220.0).1;
        ring.translation = cam_tf.translation - Vec3::Y * drop * 1.86;
        ring.rotation = Quat::from_rotation_y((angle - 0.5) * std::f32::consts::TAU);
    }
}

#[cfg(test)]
#[test]
fn road_and_snow_shading_matches_at_chunk_edges_during_zone_changes() {
    use bevy::render::mesh::VertexAttributeValues;
    let maps = MapBook::default();
    for mode in GameMode::ALL {
        let terrain = MountainTerrain::new(mode);
        for &(_, end) in mode.route().zones.iter().take(mode.route().zones.len() - 1) {
            let idx = (f32::from(end) / CHUNK_LENGTH).floor() as i32;
            let a = build_chunk_mesh(&terrain, &maps, idx - 1);
            let b = build_chunk_mesh(&terrain, &maps, idx);
            for attribute in [Mesh::ATTRIBUTE_COLOR, Mesh::ATTRIBUTE_TANGENT] {
                let (
                    Some(VertexAttributeValues::Float32x4(a)),
                    Some(VertexAttributeValues::Float32x4(b)),
                ) = (a.attribute(attribute), b.attribute(attribute))
                else {
                    panic!("expected four components")
                };
                let width = 2 * OFFSETS.len() - 1;
                assert_eq!(a[a.len() - width..], b[..width]);
            }
            let (current, next, mix) = maps.transition(mode, f32::from(end) - 90.0);
            assert_eq!(mix, 0.5);
            assert_ne!(current.district, next.district);
        }
    }
}
