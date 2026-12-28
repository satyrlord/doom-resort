//! Shared placements and property specifications for the resort zones.

use super::{
    Bystander, BystanderKind, Destructible, ItemCategory, Model, MountainTerrain, SmashSfxKind,
    WorldEntity,
};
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

pub(super) fn random_retro_car(rng: &mut StdRng) -> (Model, Destructible) {
    let (scene, label, lei) = match rng.gen_range(0..5) {
        0 => (Model::DaciaCream, "Dacia 1310", 75_000),
        1 => (Model::DaciaBlue, "Dacia 1310", 75_000),
        2 => (Model::DaciaRed, "Dacia 1310", 85_000),
        3 => (Model::LadaNiva, "Lada Niva 4×4", 120_000),
        _ => (Model::TrabantCar, "Trabant 601", 45_000),
    };
    (
        scene,
        Destructible {
            name: label,
            category: ItemCategory::Vehicle,
            lei_value: lei,
            score_value: 340,
            required_tier: 2,
            half_extents: Vec3::new(0.95, 0.85, 2.15),
            material_sfx: SmashSfxKind::Car,
            mass_gain: 0.095,
            is_finale_palace: false,
        },
    )
}

pub(super) fn spawn_scenic_edges(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    d0: f32,
    len: f32,
    rng: &mut StdRng,
) {
    let steps = (len / 18.0).max(2.0) as i32;
    for i in 0..steps {
        let d = d0 + i as f32 * 18.0 + rng.gen_range(-4.0..4.0);
        let cx = terrain.center_x(d);
        for side in [-1.0_f32, 1.0_f32] {
            let u = side * rng.gen_range(36.0..54.0);
            let x = cx + u;
            let y = terrain.height_at(x, d);
            let tall = rng.gen_bool(0.6);
            spawn_property(
                commands,
                if tall {
                    Model::SpruceTall
                } else {
                    Model::SpruceSmall
                },
                Vec3::new(x, y, -d),
                rng.gen_range(0.0..std::f32::consts::TAU),
                rng.gen_range(0.9..1.2),
                scenic_tree(tall),
            );
        }
    }
}

pub(super) fn cabana(name: &'static str) -> Destructible {
    Destructible {
        name,
        category: ItemCategory::Building,
        lei_value: 1_250_000,
        score_value: 1150,
        required_tier: 3,
        half_extents: Vec3::new(5.2, 4.2, 4.8),
        material_sfx: SmashSfxKind::Wood,
        mass_gain: 0.22,
        is_finale_palace: false,
    }
}

pub(super) fn streetlamp(name: &'static str) -> Destructible {
    Destructible {
        name,
        category: ItemCategory::Prop,
        lei_value: 45_000,
        score_value: 160,
        required_tier: 2,
        half_extents: Vec3::new(0.4, 2.8, 0.4),
        material_sfx: SmashSfxKind::Glass,
        mass_gain: 0.04,
        is_finale_palace: false,
    }
}

pub(super) fn bus(name: &'static str, lei_value: u64, score_value: u64) -> Destructible {
    Destructible {
        name,
        category: ItemCategory::Vehicle,
        lei_value,
        score_value,
        required_tier: 3,
        half_extents: Vec3::new(1.35, 1.65, 5.5),
        material_sfx: SmashSfxKind::Car,
        mass_gain: 0.22,
        is_finale_palace: false,
    }
}

fn scenic_tree(tall: bool) -> Destructible {
    Destructible {
        name: if tall {
            "Carpathian Spruce"
        } else {
            "Young Spruce"
        },
        category: ItemCategory::Nature,
        lei_value: 20_000,
        score_value: 150,
        required_tier: if tall { 3 } else { 2 },
        half_extents: Vec3::new(
            if tall { 1.4 } else { 0.9 },
            if tall { 5.2 } else { 2.5 },
            if tall { 1.4 } else { 0.9 },
        ),
        material_sfx: SmashSfxKind::Tree,
        mass_gain: if tall { 0.06 } else { 0.035 },
        is_finale_palace: false,
    }
}
