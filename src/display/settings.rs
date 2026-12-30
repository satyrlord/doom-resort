//! Desktop preferences. Only Apply writes the options file.

use super::adapter::AdapterChoice;
use bevy::prelude::*;
use bevy::render::extract_resource::ExtractResource;
use bevy::window::{MonitorSelection, PresentMode, WindowMode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoOptions {
    pub adapter: AdapterChoice,
    pub hardware: VideoSettings,
}

/// Apply the saved settings within the limits of the active graphics card.
#[derive(Resource, ExtractResource, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoSettings {
    pub fullscreen: bool,
    pub scale: RenderScale,
    pub antialiasing: Antialiasing,
    pub anisotropy: Anisotropy,
    pub shadows: bool,
    #[serde(default = "enabled")]
    pub contact_shadows: bool,
    #[serde(default = "enabled")]
    pub ambient_occlusion: bool,
    #[serde(default = "enabled")]
    pub reflections: bool,
    #[serde(default = "enabled")]
    pub light_shafts: bool,
    pub vsync: bool,
    pub frame_cap: FrameCap,
    pub show_fps: bool,
}

// Keep existing video profiles when the player upgrades.
fn enabled() -> bool {
    true
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            scale: RenderScale::Full,
            antialiasing: Antialiasing::X4,
            anisotropy: Anisotropy::X4,
            shadows: true,
            contact_shadows: true,
            ambient_occlusion: true,
            reflections: true,
            light_shafts: true,
            vsync: true,
            frame_cap: FrameCap::Fps120,
            show_fps: false,
        }
    }
}

impl VideoSettings {
    pub fn window_mode(&self) -> WindowMode {
        if self.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        }
    }

    pub fn present_mode(&self) -> PresentMode {
        if self.vsync {
            PresentMode::Fifo
        } else {
            PresentMode::AutoNoVsync
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderScale {
    Fit480,
    Half,
    ThreeQuarters,
    Full,
    Automatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Antialiasing {
    Off,
    X2,
    X4,
}

impl Antialiasing {
    pub fn msaa(self) -> Msaa {
        match self {
            Self::Off => Msaa::Off,
            Self::X2 => Msaa::Sample2,
            Self::X4 => Msaa::Sample4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anisotropy {
    #[default]
    Off = 1,
    X2 = 2,
    X4 = 4,
    X8 = 8,
    X16 = 16,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameCap {
    Fps30 = 30,
    Fps60 = 60,
    #[default]
    Fps120 = 120,
    Uncapped = 0,
}

impl FrameCap {
    pub fn interval(self) -> Option<Duration> {
        (self != Self::Uncapped)
            .then(|| Duration::from_nanos(1_000_000_000_u64.div_ceil(self as u64)))
    }
}

#[derive(Resource, Default)]
pub struct OptionsFile(pub Option<PathBuf>);

impl OptionsFile {
    pub fn local() -> Self {
        Self(Some("doom_resort_options.json".into()))
    }

    pub fn load(&self) -> VideoOptions {
        let Some(path) = &self.0 else {
            return default();
        };
        match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<VideoOptions>(&bytes) {
                Ok(settings) => return settings,
                Err(error) => eprintln!("Invalid options in {}. {error}", path.display()),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => eprintln!("Cannot read options from {}. {error}", path.display()),
        }
        default()
    }

    pub fn save(&self, settings: &VideoOptions) -> io::Result<()> {
        let Some(path) = &self.0 else {
            return Ok(());
        };
        let bytes = serde_json::to_vec_pretty(settings)?;
        let temp = path.with_added_extension(format!("tmp-{:016x}", rand::random::<u64>()));
        let mut file = fs::File::create_new(&temp)?;
        let result = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        result
            .and_then(|()| fs::rename(&temp, path))
            .inspect_err(|_| {
                let _ = fs::remove_file(temp);
            })
    }
}
