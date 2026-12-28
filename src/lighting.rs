//! Four lighting zones with separate camera and shadow costs for CPU rendering.

use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{CascadeShadowConfig, CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::pbr::{DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::prelude::*;

use crate::display::SoftwareRenderer;
use doom_resort::snowball::Snowball;
use doom_resort::{
    config::TOUR_DISTANCE,
    state::{GameMode, GameSession},
};

#[derive(Component)]
pub struct MainSun;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct LightPreset {
    sky: [f32; 3],
    fog: [f32; 3],
    fog_density: f32,
    sun_color: [f32; 3],
    sun_lux: f32,
    sun_dir: Vec3,
    ambient_color: [f32; 3],
    ambient_brightness: f32,
}

const PRESETS: [LightPreset; 4] = [
    // Zone 1: Afternoon
    LightPreset {
        sky: [0.34, 0.60, 0.89],
        fog: [0.74, 0.85, 0.96],
        fog_density: 0.00070,
        sun_color: [1.0, 0.94, 0.82],
        sun_lux: 15_500.0,
        sun_dir: Vec3::new(-0.48, -0.58, -0.66),
        ambient_color: [0.68, 0.81, 0.99],
        ambient_brightness: 620.0,
    },
    // Zone 2: Alpenglow
    LightPreset {
        sky: [0.68, 0.56, 0.68],
        fog: [0.89, 0.78, 0.74],
        fog_density: 0.00076,
        sun_color: [1.0, 0.83, 0.60],
        sun_lux: 15_200.0,
        sun_dir: Vec3::new(-0.56, -0.45, -0.69),
        ambient_color: [0.76, 0.82, 0.98],
        ambient_brightness: 640.0,
    },
    // Zone 3: Dusk
    LightPreset {
        sky: [0.22, 0.24, 0.44],
        fog: [0.38, 0.36, 0.56],
        fog_density: 0.00088,
        sun_color: [1.0, 0.70, 0.44],
        sun_lux: 11_200.0,
        sun_dir: Vec3::new(-0.60, -0.40, -0.69),
        ambient_color: [0.58, 0.66, 0.96],
        ambient_brightness: 580.0,
    },
    // Zone 4: Twilight
    LightPreset {
        sky: [0.11, 0.18, 0.38],
        fog: [0.22, 0.30, 0.52],
        fog_density: 0.00082,
        sun_color: [0.84, 0.90, 1.0],
        sun_lux: 8_800.0,
        sun_dir: Vec3::new(-0.45, -0.46, -0.76),
        ambient_color: [0.50, 0.62, 0.96],
        ambient_brightness: 580.0,
    },
];

fn rgb([r, g, b]: [f32; 3]) -> Color {
    Color::srgb(r, g, b)
}

fn preset_for_distance(mode: GameMode, d: f32) -> LightPreset {
    let zone = mode.zone(d);
    let next = zone.index as usize % PRESETS.len();
    let a = PRESETS[zone.index as usize - 1];
    if next == 0 && mode == GameMode::ResortTour {
        return a;
    }
    let fade = if next == 0 { 220.0 } else { 240.0 };
    let t = ((d.rem_euclid(TOUR_DISTANCE) - (zone.end_d - fade)) / fade).clamp(0.0, 1.0);
    if t == 0.0 {
        return a;
    }
    let s = t * t * (3.0 - 2.0 * t);
    let b = PRESETS[next];
    let blend = |a: f32, b: f32| a + (b - a) * s;
    let color = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|i| blend(a[i], b[i]));
    LightPreset {
        sky: color(a.sky, b.sky),
        fog: color(a.fog, b.fog),
        fog_density: blend(a.fog_density, b.fog_density),
        sun_color: color(a.sun_color, b.sun_color),
        sun_lux: blend(a.sun_lux, b.sun_lux),
        sun_dir: a.sun_dir.lerp(b.sun_dir, s),
        ambient_color: color(a.ambient_color, b.ambient_color),
        ambient_brightness: blend(a.ambient_brightness, b.ambient_brightness),
    }
}

fn sun_cascades() -> CascadeShadowConfig {
    // A single near cascade covers the ball even when the chase camera pulls
    // back. Keep the two farther splits near 127 and 260 m for the resort ahead.
    CascadeShadowConfigBuilder {
        num_cascades: 3,
        minimum_distance: 0.5,
        first_cascade_far_bound: 62.0,
        maximum_distance: 260.0,
        overlap_proportion: 0.18,
    }
    .build()
}

fn software_cascade() -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: 0.5,
        maximum_distance: 125.0,
        ..default()
    }
    .build()
}

pub fn setup_lighting_and_camera(mut commands: Commands, software: Option<Res<SoftwareRenderer>>) {
    let software = software.is_some();
    let p = PRESETS[0];
    commands.insert_resource(ClearColor(rgb(p.sky)));
    commands.insert_resource(AmbientLight {
        color: rgb(p.ambient_color),
        brightness: p.ambient_brightness,
    });

    commands.spawn((
        DirectionalLight {
            color: rgb(p.sun_color),
            illuminance: p.sun_lux,
            shadows_enabled: true,
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.4,
        },
        if software {
            software_cascade()
        } else {
            sun_cascades()
        },
        Transform::default().looking_to(p.sun_dir, Vec3::Y),
        MainSun,
    ));

    let mut camera = commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: !software,
            ..default()
        },
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection {
            fov: 52.0_f32.to_radians(),
            near: 0.4,
            far: 3200.0,
            ..default()
        }),
        DistanceFog {
            color: rgb(p.fog),
            falloff: FogFalloff::ExponentialSquared {
                density: p.fog_density,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 14.0, 22.0).looking_at(Vec3::new(0.0, 0.0, -30.0), Vec3::Y),
    ));
    if software {
        camera.insert((Tonemapping::None, ShadowFilteringMethod::Hardware2x2));
        commands.insert_resource(DirectionalLightShadowMap { size: 512 });
    } else {
        camera.insert((
            Tonemapping::TonyMcMapface,
            Bloom {
                intensity: 0.22,
                low_frequency_boost: 0.45,
                ..default()
            },
        ));
    }
}

// Keep StandardMaterial and its asset bindings. Only replace the forward
// fragment stage on the active CPU device, before any meshes are prepared.
pub fn software_lighting(mut shaders: ResMut<Assets<Shader>>) {
    shaders.insert(
        bevy::pbr::PBR_SHADER_HANDLE.id(),
        Shader::from_wgsl(include_str!("software.wgsl"), "doom_resort/software.wgsl"),
    );
}

pub fn update_zone_lighting(
    ball: Single<&Snowball>,
    session: Res<GameSession>,
    mut last: Local<Option<LightPreset>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<MainSun>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
) {
    let preset = preset_for_distance(session.mode, ball.d);
    if *last == Some(preset) {
        return;
    }
    *last = Some(preset);
    clear_color.0 = rgb(preset.sky);
    ambient.color = rgb(preset.ambient_color);
    ambient.brightness = preset.ambient_brightness;

    if let Ok((mut sun, mut transform)) = sun_q.get_single_mut() {
        sun.color = rgb(preset.sun_color);
        sun.illuminance = preset.sun_lux;
        transform.look_to(preset.sun_dir, Vec3::Y);
    }
    if let Ok(mut fog) = fog_q.get_single_mut() {
        fog.color = rgb(preset.fog);
        fog.falloff = FogFalloff::ExponentialSquared {
            density: preset.fog_density,
        };
    }
}

#[cfg(test)]
#[test]
fn lighting_blends_into_the_next_zone_and_wraps_at_the_finish() {
    use doom_resort::config::{ZONE_1_END, ZONE_2_END, ZONE_3_END};

    for (end, fade, from, to) in [
        (ZONE_1_END, 240.0, 0, 1),
        (ZONE_2_END, 240.0, 1, 2),
        (ZONE_3_END, 240.0, 2, 3),
        (TOUR_DISTANCE, 220.0, 3, 0),
    ] {
        let start = PRESETS[from].sun_lux;
        let finish = PRESETS[to].sun_lux;
        let lux = |d| preset_for_distance(GameMode::EndlessCarnival, d).sun_lux;
        assert_eq!(lux(end - fade), start);
        assert_eq!(lux(end - fade * 0.5), (start + finish) * 0.5);
        assert_eq!(lux(end), finish);
        assert_eq!(lux(end + TOUR_DISTANCE), finish);
    }
}

#[cfg(test)]
#[test]
fn tour_lighting_stays_at_twilight_during_the_finale_and_finish() {
    for d in [5180.0, 5290.0, 5399.9, 5400.0, 5401.0] {
        let preset = preset_for_distance(GameMode::ResortTour, d);
        assert_eq!(preset.sun_lux, PRESETS[3].sun_lux);
        assert_eq!(preset.sky, PRESETS[3].sky);
    }
}

#[cfg(test)]
#[test]
fn shadows_cover_the_largest_ball_and_keep_the_distant_splits() {
    let c = sun_cascades();
    let radius = doom_resort::config::MAX_ENDLESS_RADIUS;
    let camera_distance = (17.0 + radius * 3.8).hypot(11.5 + radius * 2.4);
    assert_eq!(c.bounds.len(), 3);
    assert!(c.bounds[0] >= camera_distance + radius);
    assert!((c.bounds[1] - 127.0).abs() < 0.1);
    assert!((c.bounds[2] - 260.0).abs() < 0.001);
    assert!(c.bounds.windows(2).all(|pair| pair[0] < pair[1]));
}
