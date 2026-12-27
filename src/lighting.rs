//! 4-zone atmospheric lighting, sky ClearColor, DistanceFog, 4-cascade sun shadows,
//! and HDR + Bloom + TonyMcMapface camera configuration.

use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::config::{TOUR_DISTANCE, zone_for_distance};
use crate::snowball::Snowball;

#[derive(Component)]
pub struct MainSun;

#[derive(Clone, Copy)]
struct LightPreset {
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

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    Color::srgb(
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    )
}

fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn preset_for_distance(d: f32) -> (Color, Color, f32, Color, f32, Vec3, Color, f32) {
    let zone = zone_for_distance(d);
    let next = zone.index as usize % PRESETS.len();
    let fade = if next == 0 { 220.0 } else { 240.0 };
    let t = ((d.rem_euclid(TOUR_DISTANCE) - (zone.end_d - fade)) / fade).clamp(0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    let a = PRESETS[zone.index as usize - 1];
    let b = PRESETS[next];
    (
        lerp3(a.sky, b.sky, s),
        lerp3(a.fog, b.fog, s),
        lerp_f(a.fog_density, b.fog_density, s),
        lerp3(a.sun_color, b.sun_color, s),
        lerp_f(a.sun_lux, b.sun_lux, s),
        a.sun_dir.lerp(b.sun_dir, s).normalize_or_zero(),
        lerp3(a.ambient_color, b.ambient_color, s),
        lerp_f(a.ambient_brightness, b.ambient_brightness, s),
    )
}

pub fn setup_lighting_and_camera(mut commands: Commands) {
    let p = PRESETS[0];
    commands.insert_resource(ClearColor(Color::srgb(p.sky[0], p.sky[1], p.sky[2])));
    commands.insert_resource(AmbientLight {
        color: Color::srgb(p.ambient_color[0], p.ambient_color[1], p.ambient_color[2]),
        brightness: p.ambient_brightness,
    });

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(p.sun_color[0], p.sun_color[1], p.sun_color[2]),
            illuminance: p.sun_lux,
            shadows_enabled: true,
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.4,
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.5,
            first_cascade_far_bound: 30.0,
            maximum_distance: 260.0,
            overlap_proportion: 0.18,
        }
        .build(),
        Transform::default().looking_to(p.sun_dir, Vec3::Y),
        MainSun,
    ));

    commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Msaa::Sample4,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.22,
            low_frequency_boost: 0.45,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 52.0_f32.to_radians(),
            near: 0.4,
            far: 3200.0,
            ..default()
        }),
        DistanceFog {
            color: Color::srgb(p.fog[0], p.fog[1], p.fog[2]),
            falloff: FogFalloff::ExponentialSquared {
                density: p.fog_density,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 14.0, 22.0).looking_at(Vec3::new(0.0, 0.0, -30.0), Vec3::Y),
    ));
}

pub fn update_zone_lighting(
    ball_q: Query<&Snowball>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<MainSun>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
) {
    let d = ball_q.get_single().map(|b| b.d).unwrap_or(0.0);
    let (sky, fog_col, fog_dens, sun_col, sun_lux, sun_dir, amb_col, amb_br) =
        preset_for_distance(d);

    clear_color.0 = sky;
    ambient.color = amb_col;
    ambient.brightness = amb_br;

    if let Ok((mut sun, mut tf)) = sun_q.get_single_mut() {
        sun.color = sun_col;
        sun.illuminance = sun_lux;
        tf.look_to(sun_dir, Vec3::Y);
    }
    if let Ok(mut fog) = fog_q.get_single_mut() {
        fog.color = fog_col;
        fog.falloff = FogFalloff::ExponentialSquared { density: fog_dens };
    }
}

#[cfg(test)]
#[test]
fn lighting_blends_into_the_next_zone_and_wraps_at_the_finish() {
    use crate::config::{ZONE_1_END, ZONE_2_END, ZONE_3_END};

    for (end, fade, from, to) in [
        (ZONE_1_END, 240.0, 0, 1),
        (ZONE_2_END, 240.0, 1, 2),
        (ZONE_3_END, 240.0, 2, 3),
        (TOUR_DISTANCE, 220.0, 3, 0),
    ] {
        let start = PRESETS[from].sun_lux;
        let finish = PRESETS[to].sun_lux;
        let lux = |d| preset_for_distance(d).4;
        assert_eq!(lux(end - fade), start);
        assert_eq!(lux(end - fade * 0.5), (start + finish) * 0.5);
        assert_eq!(lux(end), finish);
        assert_eq!(lux(end + TOUR_DISTANCE), finish);
    }
}
