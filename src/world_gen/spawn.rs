//! Shared placements and property specifications for the resort zones.

use super::{Bystander, Destructible, Kind, Model, MountainTerrain, Site, WorldEntity};
use crate::bystanders::{
    BystanderKind::*,
    GuestSize::{Big, Small},
};
use crate::hosts::HostKind;
use crate::routes::District;
use bevy::prelude::*;
use rand::{Rng, rngs::StdRng};
use std::f32::consts::TAU;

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

pub(super) fn spawn_riders(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    site: &Site,
    rng: &mut StdRng,
) {
    let school = site.kind == Kind::School;
    let spread = if school { 1.3 } else { 8.0 };
    for i in 0..site.count {
        let d = f32::from(site.at) + f32::from(i) * 2.8;
        let x = terrain.center_x(d) + f32::from(site.x) + rng.gen_range(-spread..spread);
        let kind = match site.kind {
            Kind::Sledders => Sledder,
            Kind::Bobsledders => Bobsledder,
            Kind::School => Skier(Small),
            _ => Skier(if i % 3 == 1 { Small } else { Big }),
        };
        let mut guest = Bystander::new(kind, x, d, rng.gen_range(0.0..TAU), 25_000);
        guest.ski_school = school;
        if school {
            guest.weave_amp = 4.2;
        }
        place_guest(commands, guest.rider_pose(terrain, 0.0), guest);
    }
}

fn visitor_value(district: District) -> u64 {
    match district {
        District::Summit => 35_000,
        District::Village => 55_000,
        District::Boulevard => 75_000,
        District::Congress => 120_000,
        District::Town => 80_000,
    }
}

/// Face uphill and towards the kerb. Keep the queue independent of the random
/// stream used for the rest of the route.
pub(super) fn spawn_passenger(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    district: District,
    d: f32,
    offset: f32,
    index: u8,
) {
    let size = if index % 3 == 1 { Small } else { Big };
    let x = terrain.center_x(d) + offset;
    let angle = 0.4 + (f32::from(index) * 1.9).rem_euclid(2.4);
    let phase = (-offset.signum() * angle).rem_euclid(TAU);
    let guest = Bystander::new(Onlooker(size), x, d, phase, visitor_value(district));
    let pose = Transform::from_xyz(x, terrain.height_at(x, d), -d)
        .with_rotation(Quat::from_rotation_y(phase.sin() * 0.75));
    place_guest(commands, pose, guest);
}

pub(super) fn spawn_crowd(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    site: &Site,
    district: District,
    rng: &mut StdRng,
) {
    let value = visitor_value(district);
    let street = matches!(
        district,
        District::Boulevard | District::Congress | District::Town
    );
    let at = f32::from(site.at);
    for i in 0..site.count {
        let kind = match i % 6 {
            0 | 5 => Onlooker(Big),
            1 => Walker(Small),
            2 => Onlooker(Small),
            4 if street => Cop,
            _ => Walker(Big),
        };
        let x = terrain.center_x(at) + f32::from(site.x) + rng.gen_range(-3.2..3.2);
        let d = at + rng.gen_range(-3.0..3.0);
        let guest = Bystander::new(kind, x, d, rng.gen_range(0.0..TAU), value);
        let pose = Transform::from_xyz(x, terrain.height_at(x, d), -d)
            .with_rotation(Quat::from_rotation_y(rng.gen_range(-0.9..0.9)));
        place_guest(commands, pose, guest);
    }
}

// Occupants enter the simulation only after the walls come down. Place them
// inside the footprint, with space to scatter before the ball reaches them.
pub(crate) fn release_tourists(
    commands: &mut Commands,
    model: Option<&Model>,
    building: &Transform,
    half: Vec3,
) {
    let value = match model {
        Some(Model::HotelPanelak | Model::SpaHotel | Model::Host(HostKind::Hotel, _)) => {
            visitor_value(District::Boulevard)
        }
        Some(Model::CabanaLodge | Model::Chalet | Model::Host(..)) => {
            visitor_value(District::Village)
        }
        _ => return,
    };
    let turn = building.rotation.inverse();
    let across = turn * Vec3::X;
    let downhill = turn * -Vec3::Z;
    for (size, side) in [(Small, -1.0), (Big, 1.0)] {
        let local = across * (side * 0.45) + downhill * 0.4;
        let pos = building.transform_point(Vec3::new(local.x * half.x, 0.0, local.z * half.z));
        let phase = (pos.x - pos.z).rem_euclid(TAU);
        let mut guest = Bystander::new(IndoorTourist(size), pos.x, -pos.z, phase, value);
        guest.sheltered = true;
        place_guest(commands, Transform::from_translation(pos), guest);
    }
}

fn place_guest(commands: &mut Commands, pose: Transform, guest: Bystander) {
    commands.spawn((
        Model::Person(guest.kind),
        pose,
        WorldEntity { spawn_d: guest.d },
        guest,
    ));
}
