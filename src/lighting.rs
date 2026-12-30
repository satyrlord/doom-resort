//! Zone lighting with separate camera and shadow costs for CPU rendering.

use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{CascadeShadowConfig, CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::pbr::{DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, ColorGradingGlobal};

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
        fog: [0.68, 0.81, 0.98],
        fog_density: 0.00115,
        sun_color: [1.0, 0.96, 0.88],
        sun_lux: 10_300.0,
        sun_dir: Vec3::new(0.0, -1.0, -0.32),
        ambient_color: [0.59, 0.73, 1.0],
        ambient_brightness: 700.0,
    },
    // Low sun
    LightPreset {
        sky: [0.68, 0.56, 0.68],
        fog: [0.98, 0.79, 0.80],
        fog_density: 0.00135,
        sun_color: [1.0, 0.81, 0.64],
        sun_lux: 11_400.0,
        sun_dir: Vec3::new(0.0, -0.47, -0.15),
        ambient_color: [0.61, 0.67, 1.0],
        ambient_brightness: 760.0,
    },
    // Dusk
    LightPreset {
        sky: [0.22, 0.24, 0.44],
        fog: [0.51, 0.42, 0.62],
        fog_density: 0.00145,
        sun_color: [1.0, 0.63, 0.43],
        sun_lux: 6_000.0,
        sun_dir: Vec3::new(0.0, -0.32, 0.25),
        ambient_color: [0.61, 0.65, 1.0],
        ambient_brightness: 620.0,
    },
    // Moonlight
    LightPreset {
        sky: [0.025, 0.044, 0.14],
        fog: [0.09, 0.16, 0.35],
        fog_density: 0.00125,
        sun_color: [0.51, 0.68, 1.0],
        sun_lux: 2_200.0,
        sun_dir: Vec3::new(0.0, -0.48, 0.48),
        ambient_color: [0.48, 0.60, 0.94],
        ambient_brightness: 430.0,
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
    // Rake light across the piste while keeping uphill signs lit in daylight.
    preset.sun_dir.x = (zone.hour - 12.0).clamp(-6.0, 6.0) * 0.15;
    let warmth = match zone.season {
        Season::Winter => 0.0,
        Season::Spring => 0.08,
        Season::Summer => 0.13,
        Season::Autumn => 0.21,
    };
    preset.sun_color[2] *= 1.0 - warmth;
    preset.fog[0] += warmth * 0.3;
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
            fov: crate::view::camera::CHASE_FOV,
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
            ColorGrading {
                global: ColorGradingGlobal {
                    exposure: -0.12,
                    post_saturation: 1.06,
                    ..default()
                },
                ..default()
            },
            Bloom {
                intensity: 0.075,
                low_frequency_boost: 0.25,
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
    use crate::view::camera::chase_view;
    use doom_resort::terrain::MountainTerrain;
    let c = sun_cascades();
    let radius = doom_resort::config::MAX_RADIUS;
    assert_eq!(c.bounds.len(), 3);
    for mode in GameMode::ALL {
        let terrain = MountainTerrain::new(mode);
        let mut ball = Snowball::default();
        for d in (0..mode.distance() as u32).step_by(10) {
            let d = d as f32;
            let x = terrain.center_x(d);
            ball.stage(mode, x, terrain.height_at(x, d), d, radius);
            for lift in [0.0, 1.0] {
                let (eye, _) = chase_view(&terrain, &ball, lift);
                assert!(
                    c.bounds[0] >= eye.distance(ball.pos()) + radius,
                    "{mode:?} at {d} m with lift {lift}"
                );
            }
        }
    }
    assert!((c.bounds[1] - 127.0).abs() < 0.1);
    assert!((c.bounds[2] - 260.0).abs() < 0.001);
    assert!(c.bounds.windows(2).all(|pair| pair[0] < pair[1]));
}

#[cfg(test)]
#[test]
fn software_shader_preserves_unlit_materials() {
    let source = include_str!("software.wgsl");
    assert!(source.contains("STANDARD_MATERIAL_FLAGS_UNLIT_BIT"));
}
