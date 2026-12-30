//! Specular lighting from the same panorama that surrounds the piste.
use super::terrain::AlpineRing;
use crate::{display::VideoSettings, lighting::MainSun};
use bevy::{image::ImageSampler, prelude::*, tasks::ComputeTaskPool};
use std::{
    collections::{HashMap, hash_map::Entry},
    f32::consts::TAU,
};
use wgpu::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

const EDGE: u32 = 64;

// The imported pine uses transparent planes for its needles. Zero roughness
// reflects the sky off the whole plane, exposing the edges of the branches.
pub(super) fn matte_needles(
    ready: Trigger<bevy::scene::SceneInstanceReady>,
    children: Query<&Children>,
    parts: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for entity in children.iter_descendants(ready.entity()) {
        if let Ok(part) = parts.get(entity)
            && let Some(material) = materials.get(part.id())
            && material.alpha_mode == AlphaMode::Blend
            && material.perceptual_roughness == 0.0
            && let Some(material) = materials.get_mut(part.id())
        {
            material.perceptual_roughness = 0.9;
            material.reflectance = 0.18;
            material.base_color = Color::srgb(0.58, 0.88, 0.94);
        }
    }
}

fn cube(edge: u32) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: edge,
            height: edge,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8Unorm,
        default(),
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}

// Cube faces are +X, -X, +Y, -Y, +Z, -Z. Bevy flips world Z before sampling.
fn direction(face: usize, u: f32, v: f32) -> Vec3 {
    [
        Vec3::new(1.0, -v, u),
        Vec3::new(-1.0, -v, -u),
        Vec3::new(u, 1.0, -v),
        Vec3::new(u, -1.0, v),
        Vec3::new(u, -v, -1.0),
        Vec3::new(-u, -v, 1.0),
    ][face]
        .normalize()
}

fn radiance(panorama: &Image, ray: Vec3) -> Vec3 {
    let u = (-ray.x).atan2(ray.z).rem_euclid(TAU) / TAU;
    let v = ray.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
    let pixel = (panorama.size().as_vec2() * Vec2::new(u, v)).as_uvec2();
    let p = pixel.min(panorama.size() - UVec2::ONE);
    panorama
        .get_color_at(p.x, p.y)
        .map_or(Vec3::ZERO, |color| color.to_linear().to_vec3())
}

fn filtered(panorama: &Image, ray: Vec3, roughness: f32) -> Vec3 {
    if roughness == 0.0 {
        return radiance(panorama, ray);
    }
    // Sample across face edges. Broaden the lobe and fade the reflection
    // into the existing diffuse light on rough cloth, wood and powder.
    let mut sum = Vec3::ZERO;
    for corner in 0..8 {
        let sign = |mask| if corner & mask == 0 { -1.0 } else { 1.0 };
        let offset = Vec3::new(sign(1), sign(2), sign(4)) * roughness * roughness;
        sum += radiance(panorama, (ray + offset).normalize_or_zero());
    }
    sum * ((1.0 - roughness * roughness) / 8.0)
}

fn fill_face(panorama: &Image, face: usize, pixels: &mut [u8]) {
    let mut levels = pixels.as_chunks_mut::<4>().0.iter_mut();
    for level in 0..=EDGE.ilog2() {
        let size = EDGE >> level;
        let roughness = level as f32 / EDGE.ilog2() as f32;
        let uv = |n| (n as f32 + 0.5) * 2.0 / size as f32 - 1.0;
        for (i, pixel) in levels.by_ref().take((size * size) as usize).enumerate() {
            let i = i as u32;
            let ray = direction(face, uv(i % size), uv(i / size));
            let rgb = filtered(panorama, ray, roughness);
            *pixel = rgb
                .extend(1.0)
                .to_array()
                .map(|c| (c * 255.0).round() as u8);
        }
    }
}

fn specular_map(panorama: &Image) -> Image {
    let mut result = cube(EDGE);
    let levels = EDGE.ilog2() + 1;
    result.texture_descriptor.mip_level_count = levels;
    // Each worker reads the same panorama and writes all levels of one face
    // in the layer-major order used by Bevy's image upload.
    let bytes = (0..levels)
        .map(|i| (EDGE >> i).pow(2) as usize * 4)
        .sum::<usize>();
    result.data.resize(bytes * 6, 0);
    ComputeTaskPool::get().scope(|scope| {
        for (face, pixels) in result.data.chunks_exact_mut(bytes).enumerate() {
            scope.spawn(async move { fill_face(panorama, face, pixels) });
        }
    });
    result
}

#[derive(Default)]
pub(super) struct Reflections {
    maps: HashMap<AssetId<Image>, Handle<Image>>,
    // The existing ambient light already supplies the diffuse term.
    black: Option<Handle<Image>>,
}

impl Reflections {
    fn map(
        &mut self,
        images: &mut Assets<Image>,
        source: AssetId<Image>,
    ) -> Option<&Handle<Image>> {
        match self.maps.entry(source) {
            Entry::Occupied(entry) => Some(entry.into_mut()),
            Entry::Vacant(entry) => {
                let specular = specular_map(images.get(source)?);
                Some(entry.insert(images.add(specular)))
            }
        }
    }
}

pub(super) fn update(
    mut commands: Commands,
    settings: Res<VideoSettings>,
    camera: Single<(Entity, Option<&EnvironmentMapLight>), With<Camera3d>>,
    ring: Single<(&MeshMaterial3d<StandardMaterial>, &Transform), With<AlpineRing>>,
    sun: Single<&DirectionalLight, With<MainSun>>,
    (materials, mut images): (Res<Assets<StandardMaterial>>, ResMut<Assets<Image>>),
    mut cache: Local<Reflections>,
) {
    let (entity, current) = *camera;
    if !settings.reflections {
        if current.is_some() {
            commands.entity(entity).remove::<EnvironmentMapLight>();
        }
        return;
    }
    let (material, pose) = *ring;
    let Some(source) = materials
        .get(material.id())
        .and_then(|m| m.base_color_texture.as_ref())
    else {
        return;
    };
    let intensity = sun.illuminance * 0.24;
    let Some(map) = cache.map(&mut images, source.id()) else {
        return;
    };
    if current.is_some_and(|light| {
        light.specular_map == *map
            && light.rotation == pose.rotation
            && light.intensity == intensity
    }) {
        return;
    }
    commands.entity(entity).insert(EnvironmentMapLight {
        specular_map: map.clone(),
        diffuse_map: cache
            .black
            .get_or_insert_with(|| images.add(cube(1)))
            .clone(),
        intensity,
        rotation: pose.rotation,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_faces_follow_the_panorama_and_share_their_edges() {
        let axes = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::NEG_Z,
            Vec3::Z,
        ];
        for (face, axis) in axes.into_iter().enumerate() {
            assert_eq!(direction(face, 0.0, 0.0), axis);
        }
        for i in -10..=10 {
            let t = i as f32 * 0.1;
            assert_eq!(direction(0, -1.0, t), direction(4, 1.0, t));
            assert_eq!(direction(1, -1.0, t), direction(5, 1.0, t));
            assert_eq!(direction(2, t, 1.0), direction(4, t, -1.0));
            assert_eq!(direction(3, t, -1.0), direction(4, t, 1.0));
        }
    }

    #[test]
    fn rough_materials_receive_less_of_the_reflected_panorama_on_every_face() {
        ComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let map = specular_map(&Image::default());
        let levels = map.texture_descriptor.mip_level_count;
        let bytes = (0..levels)
            .map(|i| (EDGE >> i).pow(2) as usize * 4)
            .sum::<usize>();
        assert_eq!(map.data.len(), bytes * 6);
        assert_eq!(
            map.texture_view_descriptor.unwrap().dimension,
            Some(TextureViewDimension::Cube)
        );
        for face in map.data.chunks_exact(bytes) {
            let mut offset = 0;
            let mut last = 256;
            for level in 0..levels {
                let red = u32::from(face[offset]);
                assert!(red < last);
                last = red;
                offset += (EDGE >> level).pow(2) as usize * 4;
            }
            assert_eq!(last, 0);
        }
    }
}
