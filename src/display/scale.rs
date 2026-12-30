//! Render the world at the requested size and composite it under native UI.

use super::{FrameInterval, RenderScale, VideoSettings};
use bevy::ecs::system::SystemParam;
use bevy::image::{BevyDefault, ImageSampler};
use bevy::prelude::*;
use bevy::render::{camera::RenderTarget, view::RenderLayers};
use bevy::window::PrimaryWindow;
use doom_resort::state::AppState;
use std::time::{Duration, Instant};
use wgpu::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

impl RenderScale {
    fn size(self, window: UVec2) -> UVec2 {
        let factor = match self {
            Self::Fit480 => (480.0 / window.y.max(1) as f32).min(1.0),
            Self::Half => 0.5,
            Self::ThreeQuarters => 0.75,
            Self::Full | Self::Automatic => 1.0,
        };
        (window.as_vec2() * factor)
            .round()
            .as_uvec2()
            .max(UVec2::ONE)
    }
}

// Keep the chosen scale separate from the saved profile. One slow frame
// at a zone boundary or a large impact must not resize the render target.
#[derive(Default)]
struct Automatic {
    step: usize,
    samples: u32,
    late: u32,
    seconds: f32,
    stable: f32,
    last: Option<Instant>,
}

impl Automatic {
    const SCALES: [RenderScale; 3] = [
        RenderScale::Full,
        RenderScale::ThreeQuarters,
        RenderScale::Half,
    ];

    fn sample(&mut self, elapsed: f32, budget: f32) {
        self.samples += 1;
        self.late += u32::from(elapsed > budget * 1.12);
        self.seconds += elapsed.min(budget);
        if self.samples < 24 {
            return;
        }
        if self.late >= 8 {
            self.step = (self.step + 1).min(Self::SCALES.len() - 1);
        }
        // V-sync and frame caps can hide spare capacity. Wait for several
        // seconds at the target rate before trying the next larger size.
        if self.late <= 1 && self.step > 0 {
            self.stable += self.seconds;
            if self.stable >= 6.0 {
                self.step -= 1;
                self.stable = 0.0;
            }
        } else {
            self.stable = 0.0;
        }
        self.samples = 0;
        self.late = 0;
        self.seconds = 0.0;
    }
}

#[derive(SystemParam)]
pub(super) struct Resolution<'w, 's> {
    settings: Res<'w, VideoSettings>,
    interval: Option<Res<'w, FrameInterval>>,
    state: Option<Res<'w, State<AppState>>>,
    auto: Local<'s, Automatic>,
}

impl Resolution<'_, '_> {
    fn size(&mut self, window: UVec2) -> UVec2 {
        let state = self.state.as_ref().map(|state| *state.get());
        if self.settings.scale != RenderScale::Automatic || state == Some(AppState::Menu) {
            *self.auto = Automatic::default();
            return self.settings.scale.size(window);
        }
        if state != Some(AppState::Playing) {
            // Keep the 3D image behind Pause. Never count time in a menu
            // or carry a partial sample window into the next descent.
            *self.auto = Automatic {
                step: self.auto.step,
                ..default()
            };
        } else {
            let now = Instant::now();
            if let Some(last) = self.auto.last.replace(now) {
                let cap = self
                    .interval
                    .as_ref()
                    .and_then(|i| i.0)
                    .unwrap_or(Duration::ZERO);
                let budget = cap.as_secs_f32().max(1.0 / 60.0);
                self.auto
                    .sample(now.saturating_duration_since(last).as_secs_f32(), budget);
            }
        }
        Automatic::SCALES[self.auto.step].size(window)
    }
}

pub(super) struct ScaledView {
    image: Handle<Image>,
    screen: Entity,
    ui: Entity,
    size: UVec2,
}

impl ScaledView {
    fn spawn(
        commands: &mut Commands,
        images: &mut Assets<Image>,
        camera: &mut Camera,
        size: UVec2,
        window_size: Vec2,
    ) -> Self {
        let mut target = Image::new_fill(
            extent(size),
            TextureDimension::D2,
            &[0, 0, 0, 255],
            TextureFormat::bevy_default(),
            default(),
        );
        target.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
        target.sampler = ImageSampler::linear();
        let image = images.add(target);
        camera.order = -1;
        camera.target = RenderTarget::Image(image.clone());

        let ui = commands
            .spawn((
                Camera2d,
                Msaa::Off,
                IsDefaultUiCamera,
                RenderLayers::layer(1),
            ))
            .id();
        let screen = commands
            .spawn((
                RenderLayers::layer(1),
                Sprite {
                    image: image.clone(),
                    custom_size: Some(window_size),
                    ..default()
                },
            ))
            .id();
        Self {
            image,
            screen,
            ui,
            size,
        }
    }

    fn remove(self, commands: &mut Commands, camera: &mut Camera) {
        camera.order = 0;
        camera.target = RenderTarget::default();
        commands.entity(self.screen).despawn_recursive();
        commands.entity(self.ui).despawn_recursive();
    }
}

fn extent(size: UVec2) -> Extent3d {
    Extent3d {
        width: size.x,
        height: size.y,
        depth_or_array_layers: 1,
    }
}

pub(super) fn update_scale(
    mut commands: Commands,
    mut resolution: Resolution,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Camera, &mut Projection), With<Camera3d>>,
    mut screens: Query<&mut Sprite>,
    mut images: ResMut<Assets<Image>>,
    mut view: Local<Option<ScaledView>>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    let Ok((mut camera, mut projection)) = cameras.get_single_mut() else {
        return;
    };
    let native = window.resolution.physical_size().max(UVec2::ONE);
    let size = resolution.size(native);
    if size == native {
        if let Some(view) = view.take() {
            view.remove(&mut commands, &mut camera);
            // A target change does not send a window resize event. In Pause
            // there is also no camera motion to refresh the projection.
            projection.set_changed();
        }
    } else if let Some(view) = view.as_mut() {
        if let Ok(mut sprite) = screens.get_mut(view.screen)
            && sprite.custom_size != Some(window.resolution.size())
        {
            sprite.custom_size = Some(window.resolution.size());
        }
        if view.size != size
            && let Some(image) = images.get_mut(&view.image)
        {
            image.resize(extent(size));
            view.size = size;
            projection.set_changed();
        }
    } else {
        *view = Some(ScaledView::spawn(
            &mut commands,
            &mut images,
            &mut camera,
            size,
            window.resolution.size(),
        ));
        projection.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_keeps_the_scaled_scene_and_the_main_menu_restores_native_size() {
        use bevy::ecs::system::SystemState;

        let native = UVec2::new(960, 540);
        let mut world = World::new();
        world.insert_resource(VideoSettings {
            scale: RenderScale::Automatic,
            ..default()
        });
        world.insert_resource(State::new(AppState::Playing));
        let mut state = SystemState::<Resolution>::new(&mut world);
        let mut resolution = state.get_mut(&mut world);
        for _ in 0..55 {
            resolution.auto.sample(0.06, 1.0 / 30.0);
        }
        assert_eq!(resolution.size(native), native / 2);
        world.insert_resource(State::new(AppState::Paused));
        let mut paused = state.get_mut(&mut world);
        assert_eq!(paused.size(native), native / 2);
        assert!(paused.auto.last.is_none());
        assert_eq!(paused.auto.samples, 0);
        world.insert_resource(State::new(AppState::Menu));
        assert_eq!(state.get_mut(&mut world).size(native), native);
        world.insert_resource(State::new(AppState::Playing));
        assert_eq!(state.get_mut(&mut world).size(native), native);
    }

    #[test]
    fn automatic_scale_ignores_outliers_and_steps_down_only_under_sustained_load() {
        let mut auto = Automatic::default();
        let limit = 1.0 / 60.0;
        for _ in 0..5 {
            auto.sample(1.0, limit);
            auto.sample(0.10, limit);
            for _ in 0..22 {
                auto.sample(limit, limit);
            }
        }
        assert_eq!(auto.step, 0);
        for (elapsed, expected) in [(0.30, 1), (0.043, 2), (0.043, 2)] {
            for _ in 0..24 {
                auto.sample(elapsed, limit);
            }
            assert_eq!(auto.step, expected);
        }
        // A 30 FPS cap is attainable. Hold the smaller target before
        // increasing it, and increase only one step at a time.
        for _ in 0..144 {
            auto.sample(0.034, 1.0 / 30.0);
        }
        assert_eq!(auto.step, 2);
        for _ in 0..48 {
            auto.sample(0.034, 1.0 / 30.0);
        }
        assert_eq!(auto.step, 1);
        for _ in 0..240 {
            auto.sample(0.034, 1.0 / 30.0);
        }
        assert_eq!(auto.step, 0);
    }

    #[test]
    fn scaled_resolution_fits_the_aspect_ratio_and_never_enlarges_small_windows() {
        for (window, expected) in [
            ((1280, 720), (853, 480)),
            ((3440, 1440), (1147, 480)),
            ((640, 360), (640, 360)),
            ((480, 900), (256, 480)),
        ] {
            assert_eq!(RenderScale::Fit480.size(window.into()), expected.into());
        }
        assert_eq!(RenderScale::Half.size(UVec2::ONE), UVec2::ONE);
    }

    #[test]
    fn resizing_reuses_the_render_target_and_returning_to_native_removes_the_extra_camera() {
        use bevy::render::camera::{ManualTextureViews, camera_system};
        use bevy::window::{WindowCreated, WindowResized, WindowScaleFactorChanged};

        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .init_resource::<ManualTextureViews>()
            .add_event::<WindowCreated>()
            .add_event::<WindowResized>()
            .add_event::<WindowScaleFactorChanged>()
            .add_event::<AssetEvent<Image>>()
            .add_systems(PostUpdate, camera_system::<Projection>)
            .insert_resource(VideoSettings {
                scale: RenderScale::Fit480,
                ..default()
            })
            .add_systems(Update, update_scale);
        let window = app
            .world_mut()
            .spawn((super::super::game_window(&default()), PrimaryWindow))
            .id();
        let camera = app.world_mut().spawn(Camera3d::default()).id();
        app.update();
        let world = app.world_mut();
        let RenderTarget::Image(target) = &world.get::<Camera>(camera).unwrap().target else {
            panic!("Expected an offscreen camera");
        };
        let target = target.id();
        assert_eq!(
            world
                .resource::<Assets<Image>>()
                .get(target)
                .unwrap()
                .size(),
            UVec2::new(853, 480)
        );
        let ui = world
            .query_filtered::<Entity, With<IsDefaultUiCamera>>()
            .single(world);
        assert!(world.get::<Camera2d>(ui).is_some());
        assert_eq!(world.get::<Msaa>(ui), Some(&Msaa::Off));
        world
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(1600.0, 900.0);
        world.resource_mut::<VideoSettings>().scale = RenderScale::ThreeQuarters;
        app.update();
        let image = app.world().resource::<Assets<Image>>().get(target).unwrap();
        assert_eq!(image.size(), UVec2::new(1200, 675));
        assert_eq!(
            app.world()
                .get::<Camera>(camera)
                .unwrap()
                .physical_target_size(),
            Some(image.size())
        );
        // No camera movement or resize event while the player is paused.
        app.update();
        app.world_mut().resource_mut::<VideoSettings>().scale = RenderScale::Full;
        app.update();
        let world = app.world_mut();
        assert!(world.get_entity(ui).is_err());
        assert_eq!(
            world.get::<Camera>(camera).unwrap().physical_target_size(),
            Some(UVec2::new(1600, 900))
        );
        assert!(matches!(
            world.get::<Camera>(camera).unwrap().target,
            RenderTarget::Window(_)
        ));
        assert_eq!(world.query::<&Sprite>().iter(world).count(), 0);
    }
}
