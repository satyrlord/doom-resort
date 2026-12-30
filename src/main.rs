//! Compose the simulation and the desktop plugins.

mod audio;
mod display;
mod input;
mod lighting;
mod loading;
mod particles;
mod preview;
#[cfg(test)]
mod tests;
mod ui;
mod view;

use bevy::asset::io::file::FileAssetReader;
use bevy::prelude::*;
use doom_resort::{GameSet, SimulationPlugin};
use std::path::PathBuf;

use audio::{AudioSettings, GameAudioPlugin, export_audio_preview};
use doom_resort::scores::{HIGHSCORE_PATH, ScorePlugin};
use input::ControlsPlugin;
use preview::{PreviewCapture, run_preview_capture};
use ui::InterfacePlugin;
use view::ResortViewPlugin;

fn game_assets() -> AssetPlugin {
    let mut plugin = AssetPlugin::default();
    // Keep explicit Bevy roots and assets packaged next to the executable.
    if std::env::var_os("BEVY_ASSET_ROOT").is_none()
        && !FileAssetReader::get_base_path()
            .join("assets/models")
            .is_dir()
        && let Ok(assets) = std::fs::canonicalize("assets")
    {
        plugin.file_path = assets.to_string_lossy().into_owned();
    }
    plugin
}

enum Launch {
    Play { silent: bool },
    Capture(PathBuf),
    Export(PathBuf),
}

impl Launch {
    fn preview(flag: &str, path: Option<String>) -> Result<Self, String> {
        let path = path
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .ok_or_else(|| format!("Specify an output path after {flag}."))?;
        Ok(if flag == "--capture-preview" {
            Self::Capture(path.into())
        } else {
            Self::Export(path.into())
        })
    }

    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut args = args.into_iter();
        let mut silent = false;
        let mut output = None;
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--silent" => silent = true,
                "--export-audio-preview" | "--capture-preview" => {
                    if output.is_some() {
                        return Err("Specify only one preview output.".into());
                    }
                    output = Some(Self::preview(&flag, args.next())?);
                }
                _ => return Err(format!("Unknown option {flag}.")),
            }
        }
        Ok(output.unwrap_or(Self::Play { silent }))
    }
}

fn run(launch: Launch) -> Result<AppExit, String> {
    match launch {
        Launch::Export(path) => {
            export_audio_preview(&path)
                .map_err(|error| format!("Cannot export the audio preview. {error}"))?;
            println!(
                "Exported finale music and effects preview to {}",
                path.display()
            );
            Ok(AppExit::Success)
        }
        Launch::Capture(path) => {
            let capture = PreviewCapture::create(path)
                .map_err(|error| format!("Cannot prepare the preview directory. {error}"))?;
            desktop(true, Some(capture))
        }
        Launch::Play { silent } => desktop(silent, None),
    }
}

fn desktop(silent: bool, preview: Option<PreviewCapture>) -> Result<AppExit, String> {
    let mut app = App::new();
    let assets = game_assets();
    let maps = FileAssetReader::get_base_path()
        .join(&assets.file_path)
        .join("maps");
    app.insert_resource(doom_resort::content::MapBook::load(&maps)?);
    display::install(&mut app, assets, preview.is_some())?;
    app.insert_resource(AudioSettings {
        music_enabled: !silent,
        sound_enabled: !silent,
        ..default()
    })
    .add_plugins((
        SimulationPlugin {
            seed: preview.as_ref().map(|_| doom_resort::config::MENU_SEED),
        },
        GameAudioPlugin { silent },
        ScorePlugin {
            path: preview.is_none().then(|| HIGHSCORE_PATH.into()),
        },
        ResortViewPlugin,
        InterfacePlugin,
    ));

    if let Some(capture) = preview {
        install_preview(&mut app, capture);
    } else {
        app.add_plugins((ControlsPlugin, loading::LoadingPlugin));
    }
    Ok(app.run())
}

fn install_preview(app: &mut App, capture: PreviewCapture) {
    // The Bevy UI still receives mouse interactions without the keyboard plugin.
    app.insert_resource(capture)
        .configure_sets(
            Update,
            GameSet::Controls.run_if(not(resource_exists::<PreviewCapture>)),
        )
        .add_systems(Update, run_preview_capture.in_set(GameSet::Input));
}

fn main() -> AppExit {
    Launch::parse(std::env::args().skip(1))
        .and_then(run)
        .unwrap_or_else(|error| {
            eprintln!("{error}");
            AppExit::error()
        })
}
