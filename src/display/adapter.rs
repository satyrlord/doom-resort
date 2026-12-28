//! Use Bevy's normal device selection unless the player picked a specific adapter.

use super::{Anisotropy, Antialiasing, VideoProfiles, VideoSettings};
use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::image::BevyDefault;
use bevy::prelude::*;
use bevy::render::{
    RenderPlugin,
    renderer::{RenderAdapter, RenderAdapterInfo, RenderInstance, RenderQueue, WgpuWrapper},
    settings::{RenderCreation, WgpuSettings, WgpuSettingsPriority},
    view::ViewTarget,
};
use bevy::{window::PrimaryWindow, winit::WinitWindows};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use wgpu::{Adapter, AdapterInfo, DeviceType, Features, Instance, TextureFormatFeatureFlags};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AdapterChoice {
    #[default]
    Automatic,
    Software,
    Hardware {
        vendor: u32,
        device: u32,
        unit: usize,
    },
}

#[derive(Resource, Debug, Default)]
pub struct Adapters {
    pub active: String,
    pub startup: AdapterChoice,
    pub hardware: Vec<(AdapterChoice, String)>,
    pub software: bool,
    pub sampling: HashMap<AdapterChoice, Sampling>,
    pub fallback: bool,
}

impl Adapters {
    pub fn limits(&self, choice: AdapterChoice) -> Sampling {
        self.sampling
            .get(&choice)
            .or_else(|| self.sampling.get(&self.startup))
            .copied()
            .unwrap_or_default()
    }

    fn enumerate(&mut self, instance: &Instance, surface: Option<&wgpu::Surface>) -> Option<bool> {
        let usable = select_supported(candidates(instance), |adapter| {
            surface.is_none_or(|s| adapter.is_surface_supported(s))
        });
        for (choice, adapter) in usable {
            self.sampling.insert(choice, Sampling::read(&adapter));
            if choice == AdapterChoice::Software {
                self.software = true;
            } else {
                self.hardware.push((choice, adapter.get_info().name));
            }
        }
        (self.startup != AdapterChoice::Automatic)
            .then(|| automatic_adapter(instance, surface))
            .flatten()
            .map(|auto| {
                let cpu = auto.get_info().device_type == DeviceType::Cpu;
                self.sampling
                    .insert(AdapterChoice::Automatic, Sampling::read(&auto));
                cpu
            })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sampling {
    pub msaa2: bool,
    pub msaa4: bool,
    pub anisotropic: bool,
}

impl Default for Sampling {
    fn default() -> Self {
        Self {
            msaa2: true,
            msaa4: true,
            anisotropic: true,
        }
    }
}

impl Sampling {
    fn read(adapter: &Adapter) -> Self {
        let target = if adapter.get_info().device_type == DeviceType::Cpu {
            wgpu::TextureFormat::bevy_default()
        } else {
            ViewTarget::TEXTURE_FORMAT_HDR
        };
        let color = adapter.get_texture_format_features(target).flags;
        let depth = adapter
            .get_texture_format_features(CORE_3D_DEPTH_FORMAT)
            .flags;
        Self {
            msaa2: supports_msaa(color, depth, 2),
            msaa4: supports_msaa(color, depth, 4),
            anisotropic: adapter
                .get_downlevel_capabilities()
                .flags
                .contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING),
        }
    }

    pub fn supports(&self, aa: Antialiasing) -> bool {
        match aa {
            Antialiasing::Off => true,
            Antialiasing::X2 => self.msaa2,
            Antialiasing::X4 => self.msaa4,
        }
    }

    pub fn supported_settings(&self, settings: &mut VideoSettings) {
        if !self.supports(settings.antialiasing) {
            settings.antialiasing = Antialiasing::Off;
        }
        if !self.anisotropic {
            settings.anisotropy = Anisotropy::Off;
        }
    }
}

// One GPU can appear under both Vulkan and DX12. Count identical units per
// backend so two cards of the same model still have separate choices.
fn identify(infos: impl IntoIterator<Item = AdapterInfo>) -> Vec<AdapterChoice> {
    let mut counts = HashMap::new();
    infos
        .into_iter()
        .map(|info| {
            if info.device_type == DeviceType::Cpu {
                return AdapterChoice::Software;
            }
            let count = counts
                .entry((info.backend, info.vendor, info.device))
                .or_insert(0);
            let unit = *count;
            *count += 1;
            AdapterChoice::Hardware {
                vendor: info.vendor,
                device: info.device,
                unit,
            }
        })
        .collect()
}

fn select_supported<T>(
    items: impl IntoIterator<Item = (AdapterChoice, T)>,
    mut supported: impl FnMut(&T) -> bool,
) -> Vec<(AdapterChoice, T)> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|(choice, adapter)| {
            !seen.contains(choice) && supported(adapter) && seen.insert(*choice)
        })
        .collect()
}

fn automatic_adapter(instance: &Instance, surface: Option<&wgpu::Surface>) -> Option<Adapter> {
    let request = wgpu::RequestAdapterOptions {
        compatible_surface: surface,
        power_preference: WgpuSettings::default().power_preference,
        ..default()
    };
    bevy::tasks::block_on(instance.request_adapter(&request))
}

fn candidates(instance: &Instance) -> Vec<(AdapterChoice, Adapter)> {
    // GL can report the same GPU with different IDs. Retain GL software devices.
    let mut devices = instance.enumerate_adapters(wgpu::Backends::PRIMARY);
    let need_hardware = devices
        .iter()
        .all(|a| a.get_info().device_type == DeviceType::Cpu);
    devices.extend(
        instance
            .enumerate_adapters(wgpu::Backends::SECONDARY)
            .into_iter()
            .filter(|a| need_hardware || a.get_info().device_type == DeviceType::Cpu),
    );
    identify(devices.iter().map(Adapter::get_info))
        .into_iter()
        .zip(devices)
        .collect()
}

fn supports_msaa(
    color: TextureFormatFeatureFlags,
    depth: TextureFormatFeatureFlags,
    samples: u32,
) -> bool {
    color.contains(TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
        && color.sample_count_supported(samples)
        && depth.sample_count_supported(samples)
}

pub(super) fn detect(
    mut commands: Commands,
    instance: Res<RenderInstance>,
    adapter: Res<RenderAdapter>,
    mut profiles: ResMut<VideoProfiles>,
    mut list: ResMut<Adapters>,
    primary: Single<Entity, With<PrimaryWindow>>,
    windows: NonSend<WinitWindows>,
) {
    let info = adapter.get_info();
    if info.device_type == DeviceType::Cpu {
        commands.insert_resource(super::SoftwareRenderer);
    }
    list.active = format!(
        "{} ({})",
        info.name,
        info.backend.to_str().to_ascii_uppercase()
    );
    list.startup = profiles.adapter;
    info!("Active video adapter: {}", list.active);

    // Winit creates the native window after plugin setup. Offer only devices
    // that can present to this window, using the same keys as renderer().
    let surface = windows
        .get_window(*primary)
        .and_then(|window| instance.create_surface(&**window).ok());
    let auto_cpu = list.enumerate(&instance, surface.as_ref());
    list.sampling
        .insert(profiles.adapter, Sampling::read(&adapter));
    profiles.automatic_software = if list.startup == AdapterChoice::Automatic {
        info.device_type == DeviceType::Cpu
    } else {
        auto_cpu.unwrap_or(list.hardware.is_empty())
    };
    let active = profiles.for_adapter_mut(list.startup);
    list.limits(list.startup).supported_settings(active);
    commands.insert_resource(*active);
}

pub(super) fn renderer(settings: &mut VideoProfiles) -> (RenderPlugin, bool) {
    if settings.adapter == AdapterChoice::Automatic {
        return (default(), false);
    }
    let options = WgpuSettings::default();
    let instance = Instance::new(wgpu::InstanceDescriptor {
        backends: options.backends.unwrap_or_default(),
        flags: options.instance_flags,
        dx12_shader_compiler: options.dx12_shader_compiler.clone(),
        gles_minor_version: options.gles3_minor_version,
    });
    for (key, adapter) in candidates(&instance) {
        if key == settings.adapter
            && let Some((device, queue)) = open_adapter(&adapter, &options)
        {
            let info = RenderAdapterInfo(WgpuWrapper::new(adapter.get_info()));
            let render_creation = RenderCreation::manual(
                device.into(),
                RenderQueue(Arc::new(WgpuWrapper::new(queue))),
                info,
                RenderAdapter(Arc::new(WgpuWrapper::new(adapter))),
                RenderInstance(Arc::new(WgpuWrapper::new(instance))),
            );
            return (
                RenderPlugin {
                    render_creation,
                    ..default()
                },
                false,
            );
        }
    }
    eprintln!("Cannot use the saved adapter. The game will select one automatically.");
    settings.adapter = AdapterChoice::Automatic;
    (default(), true)
}

fn open_adapter(adapter: &Adapter, options: &WgpuSettings) -> Option<(wgpu::Device, wgpu::Queue)> {
    // Match Bevy 0.15's native device feature policy for explicit selections.
    let mut features = Features::empty();
    let mut limits = options.limits.clone();
    if matches!(options.priority, WgpuSettingsPriority::Functionality) {
        features =
            adapter.features() - Features::RAY_QUERY - Features::RAY_TRACING_ACCELERATION_STRUCTURE;
        if adapter.get_info().device_type == DeviceType::DiscreteGpu {
            features -= Features::MAPPABLE_PRIMARY_BUFFERS;
        }
        limits = adapter.limits();
    }
    let descriptor = wgpu::DeviceDescriptor {
        label: Some("Doom Resort"),
        required_features: (features - options.disabled_features.unwrap_or_default())
            | options.features,
        required_limits: limits,
        memory_hints: options.memory_hints.clone(),
    };
    bevy::tasks::block_on(adapter.request_device(&descriptor, None))
        .inspect_err(|error| eprintln!("Cannot open the selected video adapter. {error}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::Backend;

    #[test]
    fn msaa_needs_matching_depth_samples_and_a_resolvable_color_target() {
        let depth = TextureFormatFeatureFlags::MULTISAMPLE_X4;
        let color = depth | TextureFormatFeatureFlags::MULTISAMPLE_X2;
        assert!(!supports_msaa(color, depth, 4));
        let hdr = color | TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE;
        assert!(supports_msaa(hdr, depth, 4));
        assert!(!supports_msaa(hdr, depth, 2));
    }

    #[test]
    fn cards_use_device_ids_across_backends_and_keep_identical_units_separate() {
        let gpu = |backend, name: &str, device| AdapterInfo {
            name: name.into(),
            vendor: 20,
            device,
            device_type: DeviceType::DiscreteGpu,
            backend,
            driver: String::new(),
            driver_info: String::new(),
        };
        let mut cpu = gpu(Backend::Dx12, "Software", 0);
        cpu.device_type = DeviceType::Cpu;
        let ids = identify([
            gpu(Backend::Vulkan, "Card", 1),
            gpu(Backend::Vulkan, "Card", 1),
            gpu(Backend::Vulkan, "Other", 2),
            gpu(Backend::Dx12, "Alternate name", 1),
            gpu(Backend::Dx12, "Alternate name", 1),
            cpu,
        ]);
        assert_eq!(ids[0], ids[3]);
        assert_eq!(ids[1], ids[4]);
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[0], ids[2]);
        assert_eq!(ids[5], AdapterChoice::Software);
    }

    #[test]
    fn a_new_adapter_can_have_different_sampling_support() {
        let adapters = Sampling {
            msaa2: false,
            anisotropic: false,
            ..default()
        };
        let mut settings = VideoSettings {
            antialiasing: Antialiasing::X2,
            anisotropy: Anisotropy::X8,
            ..default()
        };
        adapters.supported_settings(&mut settings);
        assert_eq!(settings.antialiasing, Antialiasing::Off);
        assert_eq!(settings.anisotropy, Anisotropy::Off);
        assert!(adapters.supports(Antialiasing::X4));
    }

    #[test]
    fn fallback_backend_is_kept_when_an_earlier_backend_is_unusable() {
        let card = AdapterChoice::Hardware {
            vendor: 20,
            device: 1,
            unit: 0,
        };
        let items = [
            (card, ("vulkan", false)),
            (card, ("dx12", true)),
            (AdapterChoice::Software, ("vulkan-cpu", false)),
            (AdapterChoice::Software, ("dx12-warp", true)),
            (AdapterChoice::Software, ("gl-llvmpipe", true)),
        ];
        let usable = select_supported(items, |(_, ok)| *ok);
        assert_eq!(
            usable,
            vec![
                (card, ("dx12", true)),
                (AdapterChoice::Software, ("dx12-warp", true)),
            ]
        );
    }
}
