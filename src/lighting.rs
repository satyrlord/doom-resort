//! Zone lighting with separate camera and shadow costs for CPU rendering.

use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{CascadeShadowConfig, CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::pbr::{DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::prelude::*;

use crate::display::SoftwareRenderer;
use doom_resort::snowball::Snowball;
use doom_resort::{
    content::{MapBook, Season, Zone},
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
    // Midday
    LightPreset {
        sky: [0.34, 0.60, 0.89],
        fog: [0.74, 0.85, 0.96],
        fog_density: 0.00070,
        sun_color: [1.0, 0.94, 0.82],
        sun_lux: 10_300.0,
        sun_dir: Vec3::new(-0.48, -0.58, -0.66),
        ambient_color: [0.68, 0.81, 0.99],
        ambient_brightness: 620.0,
    },
    // Low sun
    LightPreset {
        sky: [0.68, 0.56, 0.68],
        fog: [0.89, 0.78, 0.74],
        fog_density: 0.00076,
        sun_color: [1.0, 0.83, 0.60],
        sun_lux: 8_600.0,
        sun_dir: Vec3::new(-0.56, -0.45, -0.69),
        ambient_color: [0.76, 0.82, 0.98],
        ambient_brightness: 640.0,
    },
    // Dusk
    LightPreset {
        sky: [0.22, 0.24, 0.44],
        fog: [0.38, 0.36, 0.56],
        fog_density: 0.00088,
        sun_color: [1.0, 0.70, 0.44],
        sun_lux: 5_100.0,
        sun_dir: Vec3::new(-0.60, -0.40, -0.69),
        ambient_color: [0.58, 0.66, 0.96],
        ambient_brightness: 415.0,
    },
    // Moonlight
    LightPreset {
        sky: [0.025, 0.044, 0.14],
        fog: [0.08, 0.14, 0.32],
        fog_density: 0.00082,
        sun_color: [0.44, 0.61, 1.0],
        sun_lux: 2_350.0,
        sun_dir: Vec3::new(-0.45, -0.46, -0.76),
        ambient_color: [0.50, 0.62, 0.96],
        ambient_brightness: 415.0,
    },
];

fn rgb([r, g, b]: [f32; 3]) -> Color {
    Color::srgb(r, g, b)
}

fn daylight(zone: &Zone) -> LightPreset {
    let noon = ((zone.hour - 12.0).abs() / 12.0).min(1.0);
    // Keep snow and obstacles legible under moonlight on both renderers.
    let sun = ((0.71 - noon) / 0.52).clamp(0.0, 1.0);
    let mut preset = if sun > 0.55 {
        blend(PRESETS[1], PRESETS[0], (sun - 0.55) / 0.45)
    } else if sun > 0.25 {
        blend(PRESETS[2], PRESETS[1], (sun - 0.25) / 0.30)
    } else {
        blend(PRESETS[3], PRESETS[2], sun / 0.25)
    };
    preset.sun_dir.x = (zone.hour - 12.0).clamp(-6.0, 6.0) * 0.105;
    preset.sun_dir.y = -0.32 - sun * 0.58;
    let warmth = match zone.season {
        Season::Winter => 0.0,
        Season::Spring => 0.08,
        Season::Summer => 0.13,
        Season::Autumn => 0.21,
    };
    preset.sun_color[2] *= 1.0 - warmth;
    preset.fog[0] += warmth * 0.3;
    preset.fog_density += 0.00016;
    preset
}

fn preset_for_distance(book: &MapBook, mode: GameMode, d: f32) -> LightPreset {
    let (here, next, mix) = book.transition(mode, d);
    let from = daylight(here);
    if mix == 0.0 {
        return from;
    }
    blend(from, daylight(next), mix)
}

fn blend(a: LightPreset, b: LightPreset, s: f32) -> LightPreset {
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
    (session, book): (Res<GameSession>, Res<MapBook>),
    mut last: Local<Option<LightPreset>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<MainSun>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
) {
    let preset = preset_for_distance(&book, session.mode, ball.d);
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
fn lighting_changes_smoothly_and_stays_in_town_at_the_finish() {
    let maps = MapBook::default();
    for mode in GameMode::ALL {
        let light = |d| preset_for_distance(&maps, mode, d);
        for &(_, end) in mode.route().zones {
            let d = f32::from(end);
            let before = light(d - 180.0);
            let after = light(d);
            if d < mode.distance() {
                assert!(before != after);
                assert!(light(d - 90.0) == blend(before, after, 0.5));
                assert!((light(d - 0.01).sun_lux - after.sun_lux).abs() < 0.01);
            } else {
                assert!(before == after && after == light(d + 1.0));
            }
        }
    }
}

#[cfg(test)]
#[test]
fn shadows_cover_the_largest_ball_and_keep_the_distant_splits() {
    let c = sun_cascades();
    let radius = doom_resort::config::MAX_RADIUS;
    let camera_distance = (17.0 + radius * 3.8).hypot(11.5 + radius * 2.4);
    assert_eq!(c.bounds.len(), 3);
    assert!(c.bounds[0] >= camera_distance + radius);
    assert!((c.bounds[1] - 127.0).abs() < 0.1);
    assert!((c.bounds[2] - 260.0).abs() < 0.001);
    assert!(c.bounds.windows(2).all(|pair| pair[0] < pair[1]));
}
