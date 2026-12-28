//! Shared placements and property specifications for the resort zones.

use super::{Bystander, BystanderKind, Destructible, Model, MountainTerrain, WorldEntity};
use bevy::prelude::*;
use rand::{Rng, rngs::StdRng};

pub(super) fn spawn_property(
    commands: &mut Commands,
    model: Model,
    pos: Vec3,
    yaw: f32,
    scale: f32,
    property: Destructible,
) -> Entity {
    commands
        .spawn((
            model,
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            WorldEntity { spawn_d: -pos.z },
            property,
        ))
        .id()
}

pub(super) fn spawn_skier(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    x: f32,
    d: f32,
    kind: BystanderKind,
    rng: &mut StdRng,
) {
    let scene = match rng.gen_range(0..3) {
        0 => Model::SkierRed,
        1 => Model::SkierTeal,
        _ => Model::SkierMustard,
    };
    let y = terrain.height_at(x, d);
    let label = if kind == BystanderKind::SkiSchool {
        "Ski School Pupil"
    } else {
        "Resort Skier"
    };
    commands.spawn((
        scene,
        Transform::from_xyz(x, y, -d).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        WorldEntity { spawn_d: d },
        Bystander {
            kind,
            label,
            lei_value: 25_000,
            score_value: 140,
            base_x: x,
            d,
            phase: rng.gen_range(0.0..std::f32::consts::TAU),
            speed_downhill: rng.gen_range(2.6..4.8),
            weave_amp: if kind == BystanderKind::SkiSchool {
                4.2
            } else {
                rng.gen_range(1.5..3.8)
            },
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
        },
    ));
}

pub(super) fn spawn_tourist(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    (x, d): (f32, f32),
    label: &'static str,
    lei: u64,
    rng: &mut StdRng,
) {
    let scene = if rng.gen_bool(0.5) {
        Model::TouristPlum
    } else {
        Model::TouristOlive
    };
    let y = terrain.height_at(x, d);
    let yaw = rng.gen_range(0.0..std::f32::consts::TAU);
    commands.spawn((
        scene,
        Transform::from_xyz(x, y, -d).with_rotation(Quat::from_rotation_y(yaw)),
        WorldEntity { spawn_d: d },
        Bystander {
            kind: BystanderKind::Tourist,
            label,
            lei_value: lei,
            score_value: 180,
            base_x: x,
            d,
            phase: rng.gen_range(0.0..std::f32::consts::TAU),
            speed_downhill: 0.0,
            weave_amp: 0.0,
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
        },
    ));
}
