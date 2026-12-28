//! Filter the renderer's copy of each world texture. The source stays intact
//! so switching filtering off restores the original samplers and mip levels.

use super::{Anisotropy, VideoSettings};
use crate::view::track::SnowSurface;
use bevy::image::ImageFilterMode;
use bevy::prelude::*;
use bevy::render::{
    Render, RenderApp, RenderSet,
    extract_resource::ExtractResourcePlugin,
    render_asset::{ExtractedAssets, prepare_assets},
    texture::GpuImage,
};
use wgpu::{TextureDimension, TextureFormat};

pub(super) struct FilteringPlugin;

impl Plugin for FilteringPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractResourcePlugin::<Anisotropy>::default())
            .add_systems(PostUpdate, refresh_textures);
        app.sub_app_mut(RenderApp).add_systems(
            Render,
            filter_uploads
                .in_set(RenderSet::PrepareAssets)
                .before(prepare_assets::<GpuImage>),
        );
    }
}

#[derive(Default)]
struct FilterUpdate {
    last: Anisotropy,
    rebind: bool,
}

fn refresh_textures(
    settings: Res<VideoSettings>,
    materials: Res<Assets<StandardMaterial>>,
    surfaces: Res<Assets<SnowSurface>>,
    mut images: EventWriter<AssetEvent<Image>>,
    mut bindings: EventWriter<AssetEvent<StandardMaterial>>,
    mut ground: EventWriter<AssetEvent<SnowSurface>>,
    mut update: Local<FilterUpdate>,
) {
    let changed = update.last != settings.anisotropy;
    if !changed && !update.rebind {
        return;
    }
    // A material holds the sampler it bound when prepared. Rebuild the binding
    // on the next frame, after the renderer has uploaded the new images.
    for (id, material) in materials.iter() {
        if refresh_maps(material, changed, &mut images) && !changed {
            bindings.send(AssetEvent::Modified { id });
        }
    }
    for (id, snow) in surfaces.iter() {
        if changed {
            refresh_maps(&snow.base, true, &mut images);
            for image in [&snow.extension.packed, &snow.extension.relief] {
                images.send(AssetEvent::Modified { id: image.id() });
            }
        } else {
            ground.send(AssetEvent::Modified { id });
        }
    }
    update.last = settings.anisotropy;
    update.rebind = changed;
}

fn refresh_maps(
    material: &StandardMaterial,
    changed: bool,
    images: &mut EventWriter<AssetEvent<Image>>,
) -> bool {
    let maps = [
        &material.base_color_texture,
        &material.emissive_texture,
        &material.normal_map_texture,
        &material.metallic_roughness_texture,
    ];
    if changed {
        for map in maps.into_iter().flatten() {
            images.send(AssetEvent::Modified { id: map.id() });
        }
    }
    maps.iter().any(|map| map.is_some())
}

fn filter_uploads(
    filter: Res<Anisotropy>,
    server: Res<AssetServer>,
    mut uploads: ResMut<ExtractedAssets<GpuImage>>,
) {
    if *filter == Anisotropy::Off {
        return;
    }
    for (id, image) in &mut uploads.extracted {
        let Some(asset) = server.get_path(*id) else {
            continue;
        };
        let path = asset.path();
        if path.starts_with("textures") || path.starts_with("models") {
            filter_image(image, *filter);
        }
    }
}

fn filter_image(image: &mut Image, filter: Anisotropy) {
    let sampler = image.sampler.get_or_init_descriptor();
    sampler.anisotropy_clamp = filter as u16;
    sampler.min_filter = ImageFilterMode::Linear;
    sampler.mag_filter = ImageFilterMode::Linear;
    sampler.mipmap_filter = ImageFilterMode::Linear;

    let desc = &mut image.texture_descriptor;
    let size = desc.size;
    if desc.mip_level_count != 1
        || desc.dimension != TextureDimension::D2
        || size.depth_or_array_layers != 1
        || !matches!(
            desc.format,
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
        )
    {
        return;
    }
    // PNG files have only the base level. At grazing angles the sampler needs
    // smaller levels to filter across the narrow axis of a footprint.
    desc.mip_level_count = size.max_mips(desc.dimension);
    let mut offset = 0;
    for level in 1..desc.mip_level_count {
        let source = size.mip_level_size(level - 1, desc.dimension);
        offset = append_mip(&mut image.data, offset, source, desc.format.is_srgb());
    }
}

fn append_mip(pixels: &mut Vec<u8>, start: usize, size: wgpu::Extent3d, srgb: bool) -> usize {
    let (width, height) = (size.width as usize, size.height as usize);
    let next = pixels.len();
    let stride = if height > 1 { width * 4 } else { 0 };
    let step = if width > 1 { 4 } else { 0 };
    for y in 0..(height / 2).max(1) {
        for x in 0..(width / 2).max(1) {
            let base = start + (y * width + x) * 8;
            for channel in 0..4 {
                let samples =
                    [0, step, stride, stride + step].map(|offset| pixels[base + channel + offset]);
                pixels.push(average(samples, srgb && channel < 3));
            }
        }
    }
    next
}

fn average(samples: [u8; 4], srgb: bool) -> u8 {
    if !srgb {
        return ((samples.map(u16::from).iter().sum::<u16>() + 2) / 4) as u8;
    }
    // Average colors in linear light. Alpha, normals and roughness are already linear.
    static LINEAR: std::sync::LazyLock<[f32; 256]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|i| Srgba::gamma_function(i as f32 / 255.0))
    });
    let total = samples.map(|v| LINEAR[usize::from(v)]).iter().sum::<f32>();
    (Srgba::gamma_function_inverse(total * 0.25) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
    use wgpu::Extent3d;

    #[test]
    fn filtering_preserves_tiling_and_builds_the_complete_mip_chain() {
        let mut source = Image::new(
            Extent3d {
                width: 4,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            [0, 0, 0, 0, 255, 255, 255, 255].repeat(4),
            TextureFormat::Rgba8UnormSrgb,
            default(),
        );
        source.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..default()
        });
        for filter in [
            Anisotropy::X2,
            Anisotropy::X4,
            Anisotropy::X8,
            Anisotropy::X16,
        ] {
            let mut image = source.clone();
            filter_image(&mut image, filter);
            let sampler = image.sampler.get_or_init_descriptor().as_wgpu();
            assert_eq!(sampler.address_mode_u, wgpu::AddressMode::Repeat);
            assert_eq!(sampler.address_mode_v, wgpu::AddressMode::Repeat);
            assert_eq!(sampler.anisotropy_clamp, filter as u16);
            assert_eq!(sampler.mag_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.min_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.mipmap_filter, wgpu::FilterMode::Linear);
            assert_eq!(image.texture_descriptor.mip_level_count, 3);
            assert_eq!(&image.data[32..], [188, 188, 188, 128].repeat(3));
        }
        assert_eq!(source.texture_descriptor.mip_level_count, 1);
        assert_eq!(source.sampler.get_or_init_descriptor().anisotropy_clamp, 1);
    }

    #[test]
    fn changing_the_filter_reuploads_maps_then_rebinds_their_materials_once() {
        let mut app = App::new();
        app.init_resource::<VideoSettings>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<SnowSurface>>()
            .add_event::<AssetEvent<SnowSurface>>()
            .add_event::<AssetEvent<StandardMaterial>>()
            .add_event::<AssetEvent<Image>>()
            .add_systems(PostUpdate, refresh_textures);
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let _plain = materials.add(StandardMaterial::default());
        let mapped = materials.add(StandardMaterial {
            base_color_texture: Some(default()),
            emissive_texture: Some(default()),
            normal_map_texture: Some(default()),
            metallic_roughness_texture: Some(default()),
            ..default()
        });
        app.update();
        for filter in [Anisotropy::X2, Anisotropy::X16, Anisotropy::Off] {
            app.world_mut().resource_mut::<VideoSettings>().anisotropy = filter;
            app.update();
            let world = app.world_mut();
            assert_eq!(
                world
                    .resource_mut::<Events<AssetEvent<Image>>>()
                    .drain()
                    .count(),
                4
            );
            let bindings = |app: &mut App| {
                app.world_mut()
                    .resource_mut::<Events<AssetEvent<StandardMaterial>>>()
                    .drain()
                    .collect::<Vec<_>>()
            };
            assert!(bindings(&mut app).is_empty());
            app.update();
            assert_eq!(
                bindings(&mut app),
                vec![AssetEvent::Modified { id: mapped.id() }]
            );
            app.update();
            assert!(bindings(&mut app).is_empty());
        }
    }
}
