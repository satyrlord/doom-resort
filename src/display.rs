//! Window, renderer selection, live video settings and render timing.

mod adapter;
mod filtering;
mod scale;
mod settings;

#[cfg(test)]
pub use adapter::Sampling;
pub use adapter::{AdapterChoice, Adapters};
pub use settings::{
    Anisotropy, Antialiasing, FrameCap, OptionsFile, RenderScale, VideoProfiles, VideoSettings,
};

use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::{Render, RenderApp, RenderSet, renderer::render_system};
use bevy::window::PrimaryWindow;
use bevy::winit::WinitWindows;
use doom_resort::GameSet;
use std::time::{Duration, Instant};

/// Marks the active renderer, independent of any adapter saved for the next launch.
#[derive(Resource)]
pub struct SoftwareRenderer;

const SOFTWARE_SIZE: (f32, f32) = (960.0, 540.0);

pub fn install(app: &mut App, assets: AssetPlugin, preview: bool) {
    let file = if preview {
        OptionsFile::default()
    } else {
        OptionsFile::local()
    };
    let mut profiles = file.load();
    let (mut render, fallback) = adapter::renderer(&mut profiles);
    // Loaded images alone do not guarantee that the terrain pipeline is
    // ready for the first menu screenshot. Keep normal play asynchronous.
    render.synchronous_pipeline_compilation = preview;
    let settings = profiles.for_adapter(profiles.adapter);
    let window = WindowPlugin {
        primary_window: Some(game_window(&profiles)),
        ..default()
    };
    app.insert_resource(file)
        .insert_resource(profiles)
        .insert_resource(settings)
        .add_plugins(DefaultPlugins.set(assets).set(window).set(render))
        .add_plugins((DisplayPlugin { fallback }, filtering::FilteringPlugin));
    if !preview {
        app.add_systems(Startup, size_automatic_window);
    }
}

// Automatic selection resolves after the window is created. Set its starting
// size once and leave subsequent player resizes alone.
fn size_automatic_window(
    profiles: Res<VideoProfiles>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if profiles.adapter == AdapterChoice::Automatic
        && profiles.automatic_software
        && !profiles.software.fullscreen
        && let Ok(mut window) = windows.get_single_mut()
    {
        window.resolution.set(SOFTWARE_SIZE.0, SOFTWARE_SIZE.1);
    }
}

pub(crate) fn game_window(profiles: &VideoProfiles) -> Window {
    let settings = profiles.for_adapter(profiles.adapter);
    let size = if profiles.uses_software(profiles.adapter) {
        SOFTWARE_SIZE
    } else {
        (1280.0, 720.0)
    };
    Window {
        title: "Doom Resort: Piscu Roșu ’84".into(),
        resolution: size.into(),
        mode: settings.window_mode(),
        present_mode: settings.present_mode(),
        ..default()
    }
}

#[derive(Default)]
pub struct DisplayPlugin {
    fallback: bool,
}

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VideoSettings>().add_systems(
            Update,
            (
                apply_settings.run_if(resource_changed::<VideoSettings>),
                scale::update_scale,
            )
                .chain()
                .in_set(GameSet::Present),
        );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.init_resource::<FrameInterval>().add_systems(
                Render,
                limit_frame_rate
                    .in_set(RenderSet::Render)
                    .before(render_system),
            );
            app.init_resource::<FrameInterval>()
                .add_plugins(ExtractResourcePlugin::<FrameInterval>::default())
                .add_systems(PostUpdate, update_frame_interval);
        }
    }

    fn finish(&self, app: &mut App) {
        use bevy::render::renderer::RenderInstance;
        if let Some(instance) = app
            .get_sub_app(RenderApp)
            .and_then(|render| render.world().get_resource::<RenderInstance>())
            .cloned()
        {
            app.insert_resource(instance)
                .insert_resource(Adapters {
                    fallback: self.fallback,
                    ..default()
                })
                .add_systems(PreStartup, adapter::detect);
        }
    }
}

fn apply_settings(
    settings: Res<VideoSettings>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Msaa, With<Camera3d>>,
    mut sun: Query<&mut DirectionalLight, With<crate::lighting::MainSun>>,
) {
    if let Ok(mut window) = window.get_single_mut() {
        window.present_mode = settings.present_mode();
        window.mode = settings.window_mode();
    }
    for mut msaa in &mut cameras {
        msaa.set_if_neq(settings.antialiasing.msaa());
    }
    for mut light in &mut sun {
        light.shadows_enabled = settings.shadows;
    }
}

#[derive(Resource, ExtractResource, Clone, Copy, PartialEq, Eq)]
struct FrameInterval(Option<Duration>);

impl Default for FrameInterval {
    fn default() -> Self {
        Self(FrameCap::default().interval())
    }
}

impl FrameInterval {
    fn new(settings: &VideoSettings, millihertz: Option<u32>) -> Self {
        // Some window compositors keep accepting frames faster than the
        // display refreshes even with FIFO presentation.
        let refresh = millihertz
            .filter(|rate| settings.vsync && *rate > 0)
            .map(|rate| Duration::from_nanos(1_000_000_000_000_u64.div_ceil(u64::from(rate))));
        Self(settings.frame_cap.interval().max(refresh))
    }
}

fn update_frame_interval(
    settings: Res<VideoSettings>,
    primary: Query<Entity, With<PrimaryWindow>>,
    windows: NonSend<WinitWindows>,
    mut interval: ResMut<FrameInterval>,
    mut last_check: Local<Option<Instant>>,
) {
    // Recheck after a monitor or refresh-rate change without querying the OS every frame.
    if !settings.is_changed()
        && (!settings.vsync || last_check.is_some_and(|t| t.elapsed() < Duration::from_secs(1)))
    {
        return;
    }
    *last_check = Some(Instant::now());
    let rate = primary
        .get_single()
        .ok()
        .and_then(|entity| windows.get_window(entity))
        .and_then(|window| window.current_monitor())
        .and_then(|monitor| monitor.refresh_rate_millihertz());
    interval.set_if_neq(FrameInterval::new(&settings, rate));
}

fn limit_frame_rate(limit: Res<FrameInterval>, mut previous: Local<Option<Instant>>) {
    let Some(interval) = limit.0 else {
        *previous = None;
        return;
    };
    // Include time spent waiting for V-sync. A slow frame needs no extra delay.
    if let Some(start) = *previous {
        let remaining = interval.saturating_sub(start.elapsed());
        if !remaining.is_zero() {
            std::thread::sleep(remaining);
        }
    }
    *previous = Some(Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::PresentMode;

    #[test]
    fn desktop_uses_strict_vsync() {
        assert_eq!(game_window(&default()).present_mode, PresentMode::Fifo);
    }

    #[test]
    fn automatic_cpu_selection_uses_the_smaller_window_only_at_startup() {
        let mut app = App::new();
        let window = app
            .world_mut()
            .spawn((game_window(&default()), PrimaryWindow))
            .id();
        app.insert_resource(VideoProfiles {
            automatic_software: true,
            ..default()
        })
        .add_systems(Startup, size_automatic_window);
        app.update();
        let mut window = app.world_mut().get_mut::<Window>(window).unwrap();
        assert_eq!(window.resolution.size(), Vec2::new(960.0, 540.0));
        window.resolution.set(800.0, 450.0);
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world.query::<&Window>().single(world).resolution.size(),
            Vec2::new(800.0, 450.0)
        );
    }

    #[test]
    fn closing_the_window_before_post_update_leaves_only_the_explicit_cap() {
        let mut app = App::new();
        app.init_non_send_resource::<WinitWindows>()
            .init_resource::<VideoSettings>()
            .init_resource::<FrameInterval>()
            .add_systems(PostUpdate, update_frame_interval);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.update();
        app.world_mut().despawn(window);
        app.world_mut().resource_mut::<VideoSettings>().frame_cap = FrameCap::Fps30;
        app.update();
        assert_eq!(
            app.world().resource::<FrameInterval>().0,
            FrameCap::Fps30.interval()
        );
    }

    #[test]
    fn the_lower_rate_wins_and_uncapped_with_vsync_off_has_no_wait() {
        let mut settings = VideoSettings::default();
        let refresh = Some(59_940);
        assert_eq!(
            FrameInterval::new(&settings, refresh).0,
            Some(Duration::from_nanos(16_683_351))
        );
        assert_eq!(
            FrameInterval::new(&settings, Some(144_000)).0,
            FrameCap::Fps120.interval()
        );
        settings.frame_cap = FrameCap::Fps30;
        assert_eq!(
            FrameInterval::new(&settings, refresh).0,
            FrameCap::Fps30.interval()
        );
        settings.frame_cap = FrameCap::Uncapped;
        assert_eq!(
            FrameInterval::new(&settings, Some(60_000)).0,
            FrameCap::Fps60.interval()
        );
        assert_eq!(FrameInterval::new(&settings, Some(0)).0, None);
        settings.vsync = false;
        assert_eq!(FrameInterval::new(&settings, refresh).0, None);
    }

    #[test]
    fn caps_round_up_to_whole_nanoseconds_and_uncapped_skips_the_wait() {
        for (cap, nanos) in [
            (FrameCap::Fps30, 33_333_334),
            (FrameCap::Fps60, 16_666_667),
            (FrameCap::Fps120, 8_333_334),
        ] {
            assert_eq!(cap.interval(), Some(Duration::from_nanos(nanos)));
        }
        assert_eq!(FrameCap::Uncapped.interval(), None);
    }

    #[test]
    fn invalid_options_do_not_change_files_on_load() {
        crate::tests::with_test_dir(|dir| {
            let path = dir.join("video.json");
            let file = OptionsFile(Some(path.clone()));
            let defaults = VideoProfiles::default();
            assert_eq!(file.load(), defaults);
            assert!(!path.exists());
            for bytes in [
                "{",
                r#"{"hardware":{"frame_cap":"Fps0"}}"#,
                r#"{"software":{"anisotropy":"X32"}}"#,
            ] {
                std::fs::write(&path, bytes).unwrap();
                assert_eq!(file.load(), defaults);
                assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
            }
            std::fs::write(&path, r#"{"adapter":"Software"}"#).unwrap();
            assert_eq!(file.load().software, VideoSettings::software());
        });
    }

    #[test]
    fn consecutive_frames_are_limited_even_without_a_display() {
        let mut app = App::new();
        app.insert_sub_app(RenderApp, bevy::app::SubApp::new());
        app.add_plugins(DisplayPlugin::default());
        let world = app.sub_app_mut(RenderApp).world_mut();
        world.run_schedule(Render);
        let start = Instant::now();
        for _ in 0..4 {
            world.run_schedule(Render);
        }
        assert!(start.elapsed() >= Duration::from_millis(25));
    }
}
