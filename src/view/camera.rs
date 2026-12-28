//! Chase camera, menu sweep, and impact shake.
use bevy::prelude::*;
use doom_resort::{
    destructibles::{Destructible, FlyingRemnant},
    snowball::Snowball,
    state::{AppState, GameClock, ScreenShakeEvent},
    terrain::MountainTerrain,
};

#[derive(Resource, Default)]
pub struct CameraRig {
    pub pos: Vec3,
    pub look: Vec3,
    pub shake: f32,
    pub initialized: bool,
    pub menu_time: f32,
}

fn apply_menu_camera(
    terrain: &MountainTerrain,
    rig: &mut CameraRig,
    tf: &mut Transform,
    proj: &mut Projection,
    dt: f32,
) {
    rig.menu_time += dt;
    // The camera is 42 m uphill from the target. Stay past the 46 m opening arch.
    let sweep_d = 110.0 + (rig.menu_time * 0.14).sin() * 15.0;
    let cx = terrain.center_x(sweep_d);
    let gy = terrain.height_at(cx, sweep_d - 42.0);
    tf.translation = Vec3::new(
        cx + (rig.menu_time * 0.18).sin() * 24.0,
        gy + 16.5,
        -(sweep_d - 42.0),
    );
    tf.look_at(
        Vec3::new(
            cx,
            terrain.height_at(cx, sweep_d + 22.0) + 2.5,
            -(sweep_d + 22.0),
        ),
        Vec3::Y,
    );
    if let Projection::Perspective(ref mut p) = *proj {
        p.fov = 52.0_f32.to_radians();
    }
    rig.initialized = false;
}

fn finish_view(ball: &Snowball, remaining: f32, position: Vec3, look: Vec3) -> (Vec3, Vec3) {
    if remaining <= 0.0 {
        return (position, look);
    }
    let progress = 1.0 - remaining / doom_resort::config::CELEBRATION_SECS;
    let ease = progress * progress * (3.0 - 2.0 * progress);
    let (s, c) = (2.84 * ease).sin_cos();
    let radius = position.z + ball.d;
    let camera = ball.pos() + Vec3::new(s * radius, position.y - ball.y + 16.0 * ease, c * radius);
    let subject = ball.pos() + Vec3::Y * 2.0;
    (camera, look.lerp(subject, (progress * 2.5).min(1.0)))
}

pub fn update_camera_rig(
    (clock, session): (Res<GameClock>, Res<doom_resort::state::GameSession>),
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    ball_q: Query<&Snowball>,
    mut rig: ResMut<CameraRig>,
    mut shake_r: EventReader<ScreenShakeEvent>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    if matches!(state.get(), AppState::Paused | AppState::Report) && rig.initialized {
        return;
    }
    let dt = clock.delta_secs;
    let Ok((mut tf, mut proj)) = cam_q.get_single_mut() else {
        return;
    };

    for ev in shake_r.read() {
        rig.shake = (rig.shake + ev.strength).min(1.4);
    }
    rig.shake = (rig.shake - dt * 3.2).max(0.0);

    if *state.get() == AppState::Menu {
        apply_menu_camera(&terrain, &mut rig, &mut tf, &mut proj, dt);
        return;
    }

    let Ok(ball) = ball_q.get_single() else {
        return;
    };

    // Pull the camera back as the ball grows.
    let back = 17.0 + ball.radius * 3.8;
    let up = 11.5 + ball.radius * 2.4;
    let look_ahead = 26.0 + ball.radius * 2.5;
    let center = terrain.center_x(ball.d);
    let tangent = terrain.center_slope_dx(ball.d);
    let target_pos = Vec3::new(
        ball.x * 0.85 + center * 0.15 - tangent * back * 0.65,
        ball.y + up + back * (terrain.grade(ball.d) - 0.2).max(0.0),
        -ball.d + back,
    );
    let look_d = ball.d + look_ahead;
    let look_x = ball.x * 0.72 + center * 0.28 + (terrain.center_x(look_d) - center) * 0.84;
    let look_y = terrain.height_at(look_x, look_d) + 3.2 + ball.radius * 0.65;
    let target_look = Vec3::new(look_x, look_y, -look_d);
    let (target_pos, target_look) =
        finish_view(ball, session.finale_timer, target_pos, target_look);

    if !rig.initialized {
        rig.pos = target_pos;
        rig.look = target_look;
        rig.initialized = true;
    } else {
        let k = 1.0 - (-6.2 * dt).exp();
        rig.pos = rig.pos.lerp(target_pos, k);
        rig.look = rig.look.lerp(target_look, k);
    }

    let shake_offset = if rig.shake > 0.01 {
        let t = clock.elapsed_secs * 52.0;
        Vec3::new(
            t.sin() * rig.shake * 0.45,
            (t * 1.3).cos() * rig.shake * 0.38,
            0.0,
        )
    } else {
        Vec3::ZERO
    };

    tf.translation = rig.pos + shake_offset;
    tf.look_at(rig.look + shake_offset * 0.3, Vec3::Y);

    if let Projection::Perspective(ref mut p) = *proj {
        let desired_fov = if ball.ramming { 58.0_f32 } else { 52.0_f32 }.to_radians();
        p.fov += (desired_fov - p.fov) * (1.0 - (-5.0 * dt).exp());
    }
}

fn blocks_sightline(eye: Vec3, delta: Vec3, size: Vec3) -> bool {
    if eye.z <= 0.0 || delta.z <= 1.0 || delta.z > eye.z + size.z {
        return false;
    }
    let ray = eye * (delta.z / eye.z.max(1.0)).min(1.0);
    let width = size.x.max(size.z);
    (ray.x - delta.x).abs() < width + 1.0 && ray.y < delta.y + 2.0 * size.y + 1.0
}

/// Cut away scenery only while it blocks the chase view. Its collision and score stay in the simulation.
pub fn clear_sightline(
    ball: Single<&Snowball>,
    rig: Res<CameraRig>,
    mut objects: Query<(&Transform, &Destructible, &mut Visibility)>,
    mut remnants: Query<&mut Visibility, (Added<FlyingRemnant>, Without<Destructible>)>,
) {
    for mut visible in &mut remnants {
        visible.set_if_neq(Visibility::Inherited);
    }
    if !rig.initialized {
        return;
    }
    let origin = ball.pos();
    let eye = rig.pos - origin;
    for (tf, prop, mut visible) in &mut objects {
        let size = prop.half_extents * tf.scale.abs();
        let visibility = if blocks_sightline(eye, tf.translation - origin, size) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        visible.set_if_neq(visibility);
    }
}

#[cfg(test)]
#[test]
fn the_menu_sweep_never_passes_through_the_opening_arch() {
    let mut rig = CameraRig::default();
    let mut tf = Transform::default();
    let mut projection = Projection::default();
    let terrain = MountainTerrain::default();
    for _ in 0..1000 {
        apply_menu_camera(&terrain, &mut rig, &mut tf, &mut projection, 0.05);
        assert!(-tf.translation.z > 46.0 + doom_resort::destructibles::Arch::HALF_EXTENTS.z);
    }
}
