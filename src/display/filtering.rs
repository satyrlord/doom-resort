//! Build mip levels on the renderer's copy of each world texture. Turning
//! anisotropy off keeps trilinear filtering for distant surfaces.

use super::{Anisotropy, VideoSettings};
use crate::view::{track::SnowSurface, treeline::Treeline};
use bevy::image::{ImageFilterMode, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::{
    Extract, ExtractSchedule, Render, RenderApp, RenderSet,
    extract_resource::ExtractResourcePlugin,
    render_asset::{ExtractedAssets, RenderAssets, prepare_assets},
    renderer::RenderDevice,
    texture::GpuImage,
};
use bevy::tasks::ComputeTaskPool;
use wgpu::{TextureDimension, TextureFormat};

pub(super) struct FilteringPlugin;

impl Plugin for FilteringPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractResourcePlugin::<Anisotropy>::default())
            .add_systems(PostUpdate, refresh_material_bindings);
        app.sub_app_mut(RenderApp)
            .add_systems(ExtractSchedule, refresh_samplers)
            .add_systems(
                Render,
                filter_uploads
                    .in_set(RenderSet::PrepareAssets)
                    .before(prepare_assets::<GpuImage>),
            );
    }
}

#[derive(Default)]
struct FilterUpdate(Option<Anisotropy>);

impl FilterUpdate {
    fn changed(&mut self, settings: &VideoSettings) -> bool {
        self.0
            .replace(settings.anisotropy)
            .is_some_and(|last| last != settings.anisotropy)
    }
}

fn refresh_material_bindings(
    settings: Res<VideoSettings>,
    materials: Res<Assets<StandardMaterial>>,
    surfaces: Res<Assets<SnowSurface>>,
    mut bindings: EventWriter<AssetEvent<StandardMaterial>>,
    mut ground: EventWriter<AssetEvent<SnowSurface>>,
    (trees, mut foliage): (Res<Assets<Treeline>>, EventWriter<AssetEvent<Treeline>>),
    mut update: Local<FilterUpdate>,
) {
    if !update.changed(&settings) {
        return;
    }
    // Prepared materials hold their samplers. Rebind them on the frame
    // that extracts the new settings, without reuploading the textures.
    for (id, material) in materials.iter() {
        if material.base_color_texture.is_some()
            || material.emissive_texture.is_some()
            || material.normal_map_texture.is_some()
            || material.metallic_roughness_texture.is_some()
        {
            bindings.send(AssetEvent::Modified { id });
        }
    }
    for (id, _) in surfaces.iter() {
        ground.send(AssetEvent::Modified { id });
    }
    for (id, _) in trees.iter() {
        foliage.send(AssetEvent::Modified { id });
    }
}

fn world_texture(server: &AssetServer, id: AssetId<Image>) -> bool {
    server.get_path(id).is_some_and(|asset| {
        let path = asset.path();
        path.starts_with("textures") || path.starts_with("models")
    })
}

fn refresh_samplers(
    settings: Extract<Res<VideoSettings>>,
    sources: Extract<Res<Assets<Image>>>,
    server: Res<AssetServer>,
    device: Res<RenderDevice>,
    mut images: ResMut<RenderAssets<GpuImage>>,
    mut update: Local<FilterUpdate>,
) {
    if !update.changed(&settings) {
        return;
    }
    for (id, image) in images.iter_mut() {
        if world_texture(&server, id)
            && let Some(source) = sources.get(id)
        {
            let mut original = source.sampler.clone();
            let sampler = original.get_or_init_descriptor();
            set_filter(sampler, settings.anisotropy);
            image.sampler = device.create_sampler(&sampler.as_wgpu());
        }
    }
}

fn filter_uploads(
    filter: Res<Anisotropy>,
    server: Res<AssetServer>,
    mut uploads: ResMut<ExtractedAssets<GpuImage>>,
) {
    if uploads.extracted.is_empty() {
        return;
    }
    // The panoramas and the embedded model textures can arrive in one
    // frame. Each image has its own mip chain and can be filtered in parallel.
    let filter = *filter;
    ComputeTaskPool::get().scope(|scope| {
        for (id, image) in &mut uploads.extracted {
            if world_texture(&server, *id) {
                scope.spawn(async move { filter_image(image, filter) });
            }
        }
    });
}

fn set_filter(sampler: &mut ImageSamplerDescriptor, filter: Anisotropy) {
    sampler.anisotropy_clamp = filter as u16;
    sampler.min_filter = ImageFilterMode::Linear;
    sampler.mag_filter = ImageFilterMode::Linear;
    sampler.mipmap_filter = ImageFilterMode::Linear;
}

fn filter_image(image: &mut Image, filter: Anisotropy) {
    set_filter(image.sampler.get_or_init_descriptor(), filter);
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
    use bevy::image::{ImageAddressMode, ImageSampler};
    use wgpu::Extent3d;

    #[test]
    fn disabling_anisotropy_keeps_world_mips_and_leaves_ui_images_alone() {
        use bevy::image::{CompressedImageFormats, ImageLoader};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::game_assets()))
            .init_asset::<Image>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .insert_resource(Anisotropy::Off)
            .init_resource::<ExtractedAssets<GpuImage>>()
            .add_systems(Update, filter_uploads);
        let map = app
            .world()
            .resource::<AssetServer>()
            .load::<Image>("textures/ball_normal.png");
        let image = Image::new(
            Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            [0, 0, 255, 255, 255, 255, 255, 255].repeat(2),
            TextureFormat::Rgba8Unorm,
            default(),
        );
        let mut uploads = app.world_mut().resource_mut::<ExtractedAssets<GpuImage>>();
        uploads.extracted.push((map.id(), image.clone()));
        uploads.extracted.push((AssetId::default(), image));
        app.update();
        let images = &app
            .world()
            .resource::<ExtractedAssets<GpuImage>>()
            .extracted;
        assert_eq!(&images[0].1.data[16..], &[128, 128, 255, 255]);
        assert_eq!(images[1].1.texture_descriptor.mip_level_count, 1);
        assert_eq!(images[1].1.data.len(), 16);
    }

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
            Anisotropy::Off,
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
    fn changing_the_filter_rebinds_materials_once_without_reuploading_images() {
        let mut app = App::new();
        app.init_resource::<VideoSettings>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<SnowSurface>>()
            .init_resource::<Assets<Treeline>>()
            .add_event::<AssetEvent<Treeline>>()
            .add_event::<AssetEvent<SnowSurface>>()
            .add_event::<AssetEvent<StandardMaterial>>()
            .add_event::<AssetEvent<Image>>()
            .add_systems(PostUpdate, refresh_material_bindings);
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let _plain = materials.add(StandardMaterial::default());
        let mapped = materials.add(StandardMaterial {
            base_color_texture: Some(default()),
            emissive_texture: Some(default()),
            normal_map_texture: Some(default()),
            metallic_roughness_texture: Some(default()),
            ..default()
        });
        let trees = app
            .world_mut()
            .resource_mut::<Assets<Treeline>>()
            .add(Treeline { atlas: default() });
        let piste = app
            .world_mut()
            .resource_mut::<Assets<SnowSurface>>()
            .add(SnowSurface {
                base: default(),
                extension: crate::view::track::SnowTrack::new(default(), default()),
            });
        app.update();
        for filter in [Anisotropy::X2, Anisotropy::X16, Anisotropy::Off] {
            app.world_mut().resource_mut::<VideoSettings>().anisotropy = filter;
            app.update();
            let world = app.world_mut();
            assert_eq!(
                world
                    .resource_mut::<Events<AssetEvent<Treeline>>>()
                    .drain()
                    .collect::<Vec<_>>(),
                vec![AssetEvent::Modified { id: trees.id() }]
            );
            assert_eq!(
                world
                    .resource_mut::<Events<AssetEvent<SnowSurface>>>()
                    .drain()
                    .collect::<Vec<_>>(),
                vec![AssetEvent::Modified { id: piste.id() }]
            );
            assert_eq!(
                world
                    .resource_mut::<Events<AssetEvent<Image>>>()
                    .drain()
                    .count(),
                0
            );
            let bindings = |app: &mut App| {
                app.world_mut()
                    .resource_mut::<Events<AssetEvent<StandardMaterial>>>()
                    .drain()
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                bindings(&mut app),
                vec![AssetEvent::Modified { id: mapped.id() }]
            );
            app.update();
            assert!(bindings(&mut app).is_empty());
        }
    }
}
