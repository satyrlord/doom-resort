//! A temporary passenger on the snowball. The simulation still resolves one ordinary hit.

use super::CameraRig;
use bevy::prelude::*;
use doom_resort::{
    bystanders::Bystander,
    snowball::Snowball,
    state::{AppState, BystanderReactionEvent},
};

pub const RIDE_SECS: f32 = 4.0;

#[derive(Component)]
pub struct CaughtGuest {
    normal: Vec3,
    pub legs_out: bool,
    pub age: f32,
    pub exposure: f32,
}

fn landing(ball: &Snowball, offset: Vec3) -> bool {
    // Contact with a hat can precede touchdown. Estimate the remaining travel to boot height.
    let remaining = if ball.just_landed {
        0.0
    } else if !ball.grounded && ball.vy < 0.0 && ball.airborne_time > 0.12 {
        ((-offset.y - ball.radius * 0.94) / -ball.vy).clamp(0.0, 0.18)
    } else {
        return false;
    };
    let travel = Vec2::new(ball.vx, -ball.speed) * remaining;
    offset.xz().distance(travel) < (ball.radius * 0.55).max(1.0)
}

#[cfg(test)]
#[test]
fn large_ball_front_hits_are_not_landings() {
    let mut ball = Snowball::default();
    ball.radius = doom_resort::config::MAX_RADIUS;
    ball.grounded = false;
    ball.airborne_time = 0.5;
    ball.vy = -34.0;
    ball.speed = 8.5;
    for just_landed in [false, true] {
        ball.just_landed = just_landed;
        ball.grounded = just_landed;
        assert!(landing(&ball, Vec3::new(0.0, -7.0, -0.3)));
        assert!(!landing(&ball, Vec3::new(0.0, -7.0, -6.0)));
    }
}

#[cfg(test)]
#[test]
fn occasional_catches_are_symmetric_across_both_sides_of_the_road() {
    use doom_resort::bystanders::{BystanderKind::Onlooker, GuestSize::Big};
    use std::f32::consts::TAU;
    let ball = Snowball::default();
    let catches = |sign: f32| {
        (0..9_u8)
            .filter(|i| i % 3 != 1)
            .filter(|&i| {
                let angle = 0.4 + (f32::from(i) * 1.9).rem_euclid(2.4);
                let phase = (sign * angle).rem_euclid(TAU);
                let guest = Bystander::new(Onlooker(Big), 0.0, 0.0, phase, 100);
                ride_pose(&guest, &ball, Vec3::ZERO) == Some(false)
            })
            .count()
    };
    let left = catches(1.0);
    let right = catches(-1.0);
    assert!(left > 0 && left < 6);
    assert_eq!(left, right);
}

fn ride_pose(guest: &Bystander, ball: &Snowball, offset: Vec3) -> Option<bool> {
    if guest.kind.is_small() || offset.xz().length() > ball.radius + guest.kind.contact_radius() {
        return None;
    }
    let legs_out = landing(ball, offset);
    // The guest's seeded phase keeps the gag independent of gameplay random draws.
    // Fold by pi so passengers facing either kerb share the same 25% rate.
    let occasional = guest.phase.rem_euclid(std::f32::consts::PI) < std::f32::consts::FRAC_PI_4;
    (legs_out || occasional).then_some(legs_out)
}

pub fn catch_guest(
    mut commands: Commands,
    mut hits: EventReader<BystanderReactionEvent>,
    player: Single<(Entity, &Snowball, &Transform)>,
    guests: Query<(&Bystander, &Transform, &SceneRoot)>,
    riding: Query<&CaughtGuest>,
) {
    if !riding.is_empty() {
        hits.clear();
        return;
    }
    let (parent, ball, transform) = *player;
    let candidate = hits
        .read()
        .filter(|hit| !hit.is_wave)
        .filter_map(|hit| {
            let (guest, pose, scene) = guests.get(hit.entity).ok()?;
            let offset = pose.translation - hit.impact_origin;
            let legs_out = ride_pose(guest, ball, offset)?;
            Some((legs_out, hit.entity, offset, scene))
        })
        .max_by_key(|candidate| candidate.0);
    let Some((legs_out, entity, offset, scene)) = candidate else {
        return;
    };

    // The original still follows its tumble and streaming lifetime. Only its scene rides along.
    commands.entity(entity).insert(Visibility::Hidden);
    let side = (offset.x / ball.radius).clamp(-1.0, 1.0);
    let contact = Vec3::new(side * 0.58, -1.0, if legs_out { 0.0 } else { -0.65 });
    commands.entity(parent).with_child((
        SceneRoot(scene.0.clone()),
        CaughtGuest {
            normal: transform.rotation.inverse() * contact.normalize(),
            legs_out,
            age: 0.0,
            exposure: 0.0,
        },
    ));
}

pub fn roll_guest(
    mut commands: Commands,
    state: Res<State<AppState>>,
    time: Res<Time>,
    camera: Res<CameraRig>,
    player: Single<&Transform, With<Snowball>>,
    mut guests: Query<(Entity, &mut CaughtGuest, &mut Transform), Without<Snowball>>,
) {
    if !state.get().in_run() {
        return;
    }
    for (entity, mut guest, mut pose) in &mut guests {
        // Match the audio duration even when slow frames limit the simulation step.
        guest.age += time.delta_secs();
        if guest.age >= RIDE_SECS {
            commands.entity(entity).despawn_recursive();
            continue;
        }
        let radius = player.scale.x;
        let normal = player.rotation * guest.normal;
        let eye = (camera.pos - player.translation).normalize_or_zero();
        let progress = guest.age / RIDE_SECS;
        guest.exposure = exposure(normal.dot(eye), progress, guest.legs_out);

        // Models pivot at the boots. Keep them human-sized as the parent grows.
        // Compress the buried part near the core so skis cannot poke through the far side.
        let sink = progress * progress;
        let scale = (1.0 / radius + 0.09).min(1.0 - 0.65 * sink);
        let (height, flip) = if guest.legs_out {
            (0.82 - 1.38 * sink, std::f32::consts::PI)
        } else {
            (-0.32 - 2.12 * sink, 0.0)
        };
        let wobble = (guest.age * 19.0).sin() * 0.14 * (1.0 - progress);
        pose.translation = guest.normal * (1.0 + height * scale);
        pose.rotation =
            Quat::from_rotation_arc(Vec3::Y, guest.normal) * Quat::from_rotation_z(flip + wobble);
        pose.scale = Vec3::splat(scale);
    }
}

pub fn exposure(facing: f32, progress: f32, legs_out: bool) -> f32 {
    let near = (0.5 + 0.5 * facing).clamp(0.0, 1.0);
    let clear = if legs_out { 0.52 } else { 1.0 };
    (0.08 + 0.92 * near * near) * (1.0 - progress * progress) * clear
}
