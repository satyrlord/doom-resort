//! Desktop window and render timing.

use bevy::prelude::*;
use bevy::render::{Render, RenderApp, RenderSet, renderer::render_system};
use bevy::window::PresentMode;
use std::time::{Duration, Instant};

const MAX_FPS: u64 = 120;
const MIN_FRAME_TIME: Duration = Duration::from_nanos(1_000_000_000_u64.div_ceil(MAX_FPS));

pub fn game_window() -> Window {
    Window {
        title: "Doom Resort: Piscu Rosu '84".into(),
        resolution: (1280.0_f32, 720.0_f32).into(),
        present_mode: PresentMode::Fifo,
        ..default()
    }
}

pub struct FrameLimitPlugin;

impl Plugin for FrameLimitPlugin {
    fn build(&self, app: &mut App) {
        app.sub_app_mut(RenderApp).add_systems(
            Render,
            limit_frame_rate
                .in_set(RenderSet::Render)
                .before(render_system),
        );
    }
}

fn limit_frame_rate(mut previous: Local<Option<Instant>>) {
    // Include time spent waiting for V-sync. A slow frame needs no extra delay.
    if let Some(start) = *previous {
        let remaining = MIN_FRAME_TIME.saturating_sub(start.elapsed());
        if !remaining.is_zero() {
            std::thread::sleep(remaining);
        }
    }
    *previous = Some(Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_uses_strict_vsync() {
        assert_eq!(game_window().present_mode, PresentMode::Fifo);
    }

    #[test]
    fn consecutive_frames_are_limited_even_without_a_display() {
        let mut app = App::new();
        app.insert_sub_app(RenderApp, bevy::app::SubApp::new());
        app.add_plugins(FrameLimitPlugin);
        let world = app.sub_app_mut(RenderApp).world_mut();
        world.run_schedule(Render);
        let start = Instant::now();
        for _ in 0..4 {
            world.run_schedule(Render);
        }
        assert!(start.elapsed() >= Duration::from_millis(25));
    }
}
