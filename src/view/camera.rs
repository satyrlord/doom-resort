//! Chase camera, menu sweep, and impact shake.
use bevy::prelude::*;
use doom_resort::{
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
    let gy = terrain.height_at(cx, sweep_d);
    tf.translation = Vec3::new(
        cx + (rig.menu_time * 0.18).sin() * 24.0,
        gy + 16.5,
        -(sweep_d - 42.0),
    );
    tf.look_at(Vec3::new(cx, gy + 2.5, -(sweep_d + 22.0)), Vec3::Y);
    if let Projection::Perspective(ref mut p) = *proj {
        p.fov = 52.0_f32.to_radians();
    }
    rig.initialized = false;
}

pub fn update_camera_rig(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    ball_q: Query<&Snowball>,
    mut rig: ResMut<CameraRig>,
    mut shake_r: EventReader<ScreenShakeEvent>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    if *state.get() == AppState::Paused && rig.initialized {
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
    let target_pos = Vec3::new(
        ball.x * 0.85 + terrain.center_x(ball.d) * 0.15,
        ball.y + up,
        -ball.d + back,
    );
    let look_d = ball.d + look_ahead;
    let look_y = terrain.height_at(ball.x, look_d) + 1.0 + ball.radius * 0.35;
    let target_look = Vec3::new(
        ball.x * 0.72 + terrain.center_x(look_d) * 0.28,
        look_y,
        -look_d,
    );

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
