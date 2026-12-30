//! Chase camera, menu sweep, and impact shake.
use bevy::prelude::*;
use doom_resort::{
    destructibles::{Destructible, FlyingRemnant},
    snowball::Snowball,
    state::{AppState, GameClock, ScreenShakeEvent},
    terrain::MountainTerrain,
    world_gen::Model,
};

pub(crate) const CHASE_FOV: f32 = 52.0_f32.to_radians();

#[derive(Component)]
pub(super) enum Approach {
    Hall { open: f32 },
    Street,
}

type Approaches<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Destructible,
        &'static mut Approach,
    ),
    Without<Camera3d>,
>;

#[derive(Resource, Default)]
pub struct CameraRig {
    pub pos: Vec3,
    pub look: Vec3,
    pub shake: f32,
    pub initialized: bool,
    pub menu_time: f32,
    pub(crate) overlook: f32,
    pub(crate) showing_hall: bool,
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
        p.fov = CHASE_FOV;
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

pub(crate) fn chase_view(terrain: &MountainTerrain, ball: &Snowball, lift: f32) -> (Vec3, Vec3) {
    // Keep the crest and the smaller ball in view as snow moves between them.
    let surge = ball.avalanche().map_or(0.0, |wave| wave.strength());
    let radius = ball.radius + (ball.full_radius() - ball.radius) * surge;
    let back = 6.0 + radius * 4.9 + surge * 3.0;
    let up = 2.8 + radius * 2.35 + surge * 3.8;
    let ahead = 22.0 + radius * 2.8;
    let center = terrain.center_x(ball.d);
    let lateral = ball.x - center;
    // Follow the bend without swinging the camera towards the opposite bank
    // when the player carves along the edge of the piste.
    let eye_x = ball.x - terrain.center_slope_dx(ball.d) * back * 0.8;
    let eye_y = ball.y + up + back * terrain.grade(ball.d) * 0.85;
    let offset = Vec3::new(0.0, 5.0 + 1.55 * radius, -2.35 * radius) * lift;
    let eye = Vec3::new(eye_x, eye_y, -ball.d + back) + offset;
    let look_d = ball.d + ahead;
    let look_x = terrain.center_x(look_d) + lateral * 0.92;
    let look_y = terrain.height_at(look_x, look_d) + 1.7 + radius * 0.85;
    (eye, Vec3::new(look_x, look_y, -look_d))
}

// On the downhill side of a terrace the snow can hide the ball even if
// the camera itself is well above ground. Test the smoothed line of sight.
fn clear_terrain(terrain: &MountainTerrain, origin: Vec3, eye: &mut Vec3) {
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let ray = origin.lerp(*eye, t);
        let ground = terrain.height_at(ray.x, -ray.z);
        eye.y += (ground + 0.35 - ray.y).max(0.0) / t;
    }
}

// A raised terrace ahead or a sudden landing can push the ball below the
// frame. Limit the final pitch after camera lag and shake, with room for spray.
fn frame_ball(camera: &mut Transform, target: Vec3, ball: &Snowball) {
    camera.look_at(target, Vec3::Y);
    let local = camera.rotation.inverse() * (ball.pos() - camera.translation);
    let arc = (ball.radius / local.yz().length()).min(1.0).asin();
    let bottom = (-local.y).atan2(-local.z) + arc;
    camera.rotate_local_x((CHASE_FOV * 0.42 - bottom).min(0.0));
}

fn chase_fov(ball: &Snowball) -> f32 {
    if ball.ramming || ball.avalanche().is_some() {
        58.0_f32.to_radians()
    } else {
        CHASE_FOV
    }
}

// Rise over the ball to show the floor or kerb. Use the strongest lift
// across a row of targets so the camera stays steady between impacts.
fn update_overlook(
    terrain: &MountainTerrain,
    ball: &Snowball,
    approaches: &mut Approaches,
    rig: &mut CameraRig,
    dt: f32,
) {
    let lane = ball.x - terrain.center_x(ball.d);
    let mut target = 0.0_f32;
    rig.showing_hall = false;
    for (pose, property, mut approach) in approaches {
        let d = -pose.translation.z;
        let gap = d - ball.d;
        let offset = pose.translation.x - terrain.center_x(d);
        let side = (offset - lane).abs();
        let exit = ((gap + 18.0) / 18.0).clamp(0.0, 1.0);
        let (height, distance, aim) = match &mut *approach {
            Approach::Hall { open } => {
                let half = property.half_extents * pose.scale.abs();
                let aim = ((half.x + ball.radius + 5.0 - side) / 5.0).clamp(0.0, 1.0);
                let reveal = 48.0 + half.z * 1.5;
                let visible = ((reveal - gap) / 10.0).clamp(0.0, 1.0);
                let passed = ((gap + half.z + 12.0) / 12.0).clamp(0.0, 1.0);
                *open = (aim * visible * passed).max(*open - dt * 3.0);
                rig.showing_hall |= *open > 0.0;
                (1.0, reveal + 19.0, aim)
            }
            Approach::Street => (0.78, 71.0, ((16.0 - side) / 7.0).clamp(0.0, 1.0)),
        };
        let rise = ((distance - gap) / 33.0).clamp(0.0, 1.0);
        target = target.max(height * aim * exit * rise * rise * (3.0 - 2.0 * rise));
    }
    rig.overlook = target.max(rig.overlook - dt * 0.85);
}

pub(super) fn update_camera_rig(
    (clock, session): (Res<GameClock>, Res<doom_resort::state::GameSession>),
    state: Res<State<AppState>>,
    terrain: Res<MountainTerrain>,
    (ball_q, mut approaches): (Query<&Snowball>, Approaches),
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

    update_overlook(&terrain, ball, &mut approaches, &mut rig, dt);
    let (eye, look) = chase_view(&terrain, ball, rig.overlook);
    let (target_pos, target_look) = finish_view(ball, session.finale_timer, eye, look);

    let zoom = if rig.initialized {
        1.0 - (-5.0 * dt).exp()
    } else {
        1.0
    };
    if !rig.initialized {
        rig.pos = target_pos;
        rig.look = target_look;
        rig.initialized = true;
    } else {
        let follow = 1.0 - (-6.2 * dt).exp();
        let lateral = 1.0 - (-10.0 * dt).exp();
        let response = Vec3::new(lateral, follow, follow);
        let rig = &mut *rig;
        rig.pos += (target_pos - rig.pos) * response;
        rig.look += (target_look - rig.look) * response;
    }
    clear_terrain(&terrain, ball.pos(), &mut rig.pos);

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
    frame_ball(&mut tf, rig.look + shake_offset * 0.3, ball);

    if let Projection::Perspective(ref mut p) = *proj {
        p.fov += (chase_fov(ball) - p.fov) * zoom;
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

// Use the full branch width when the view cuts across a tree in a turn.
fn behind_branches(eye: Vec3, delta: Vec3, radius: f32, height: f32, trunk: f32) -> bool {
    if eye.z <= 0.0 || delta.z <= -trunk {
        return false;
    }
    let t = (delta.xz().dot(eye.xz()) / eye.xz().length_squared()).clamp(0.0, 1.0);
    let ray = eye * t;
    ray.xz().distance_squared(delta.xz()) < (radius + 1.0).powi(2) && ray.y < delta.y + height + 1.0
}

fn bounce_cutaway(tf: &Transform, half: Vec3, canopy_radius: f32, ball: &Snowball) -> f32 {
    if ball.bounce_cooldown <= 0.0 {
        return 0.0;
    }
    let trunk_z =
        (tf.rotation * Vec3::X).z.abs() * half.x + (tf.rotation * Vec3::Z).z.abs() * half.z;
    // Match the uphill contact distance of a bounce (including trunk yaw and
    // scoop reach) without hiding trees whose branches do not reach the ball.
    (trunk_z + ball.scoop_radius() * 1.35).min(canopy_radius)
}

fn sightline_size(prop: &Destructible, model: Option<&Model>, scale: Vec3) -> Vec3 {
    let mut size = prop.half_extents * scale;
    if matches!(model, Some(Model::Host(..) | Model::SpaHotel)) {
        // Rooftop host signs rise up to ~2.8 m above the main building box.
        size.y += 1.4 * scale.y;
    } else if matches!(model, Some(Model::TownHall | Model::PalaceFinale)) {
        // The clock tower and dome extend above the collision box.
        size.y = 13.0 * scale.y;
    }
    size
}

type SightlineObjects<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Destructible,
        Option<&'static Model>,
        &'static mut Visibility,
    ),
>;

// A small ball can pass into a closed lodge or under a raised floor
// after a bounce, before the building's centre passes behind the camera.
fn inside_building(model: Option<&Model>, pose: &Transform, delta: Vec3, half: Vec3) -> bool {
    let height = match model {
        Some(Model::CabanaLodge) => 8.5,
        Some(Model::PalaceFinale) => 3.65,
        Some(Model::TownHall) => 2.2,
        _ => return false,
    };
    let local = pose.rotation.inverse() * -delta / pose.scale;
    local.y < height && local.x.abs() < half.x && local.z.abs() < half.z + 1.25
}

/// Cut away scenery only while it blocks the chase view. Its collision and score stay in the simulation.
pub(super) fn clear_sightline(
    ball: Single<&Snowball>,
    rig: Res<CameraRig>,
    mut objects: SightlineObjects,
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
    for (tf, prop, model, mut visible) in &mut objects {
        let delta = tf.translation - origin;
        let scale = tf.scale.abs();
        let blocked = match model.and_then(Model::canopy) {
            Some((r, h)) => {
                let radius = r * scale.x.max(scale.z);
                let trunk = bounce_cutaway(tf, prop.half_extents * scale, radius, &ball);
                behind_branches(eye, delta, radius, h * scale.y, trunk)
            }
            None => {
                blocks_sightline(eye, delta, sightline_size(prop, model, scale))
                    || inside_building(model, tf, delta, prop.half_extents)
            }
        };
        let visibility = if blocked {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        visible.set_if_neq(visibility);
    }
}

#[cfg(test)]
#[test]
fn wide_branches_clear_the_view_on_a_bounce_and_after_a_pass() {
    let eye = Vec3::new(4.0, 6.0, 11.0);
    let (r, h) = Model::SpruceTall.canopy().unwrap();
    let blocked = |delta, trunk| behind_branches(eye, delta, r, h, trunk);
    assert!(blocked(Vec3::new(-1.6, -1.0, 6.0), 0.0));
    let contact = Vec3::new(0.0, -1.0, -1.0);
    assert!(!blocked(contact, 0.0));
    assert!(blocked(contact, 1.4));
    assert!(!blocked(Vec3::new(0.0, -1.0, -3.0), 1.4));
    assert!(!blocked(Vec3::new(-6.0, -1.0, 6.0), 0.0));
    assert!(!blocked(Vec3::new(1.0, -15.0, 3.0), 0.0));
}

#[cfg(test)]
#[test]
fn the_camera_sees_over_the_downhill_lip_of_directs_jump_platforms() {
    use doom_resort::state::GameMode;
    let terrain = MountainTerrain::new(GameMode::Direct);
    for (d, offset, radius) in [(255.0, 14.5, 1.5), (1125.0, 9.0, 2.5)] {
        let mut ball = Snowball::default();
        let x = terrain.center_x(d) + offset;
        ball.stage(terrain.mode, x, terrain.height_at(x, d), d, radius);
        for lift in [0.0, 1.0] {
            let (mut eye, _) = chase_view(&terrain, &ball, lift);
            clear_terrain(&terrain, ball.pos(), &mut eye);
            for i in 1..=32 {
                let ray = ball.pos().lerp(eye, i as f32 / 32.0);
                assert!(
                    ray.y > terrain.height_at(ray.x, -ray.z),
                    "hidden at {ray:?} with lift {lift}"
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn chase_view_keeps_the_ball_in_frame_on_bends_and_terraces() {
    use doom_resort::{
        config::{MAX_RADIUS, START_RADIUS},
        state::GameMode,
    };
    let mut ball = Snowball::default();
    for mode in GameMode::ALL {
        let terrain = MountainTerrain::new(mode);
        for d in (0..mode.distance() as u32).step_by(5) {
            let d = d as f32;
            for offset in [-50.0, -32.0, 0.0, 32.0, 50.0] {
                let x = terrain.center_x(d) + offset;
                for radius in [START_RADIUS, 3.0, MAX_RADIUS] {
                    ball.stage(mode, x, terrain.height_at(x, d), d, radius);
                    for lift in [0.0, 1.0] {
                        let (eye, look) = chase_view(&terrain, &ball, lift);
                        let mut camera = Transform::from_translation(eye);
                        frame_ball(&mut camera, look, &ball);
                        let local = camera.rotation.inverse() * (ball.pos() - eye);
                        let (sin, cos) = (CHASE_FOV * 0.5).sin_cos();
                        let clearance = local.y * cos - local.z * sin;
                        assert!(
                            clearance > radius && local.y < 0.0,
                            "{mode:?} at {d} m, x={offset}, r={radius}, lift={lift}, clearance={clearance}"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn low_motel_rooftop_signs_clear_the_chase_sightline() {
    use doom_resort::hosts::HostKind;
    use doom_resort::state::{ItemCategory, SmashSfxKind};
    let eye = Vec3::new(0.0, 9.2, 15.8);
    let delta = Vec3::new(0.0, 0.0, 8.0);
    let prop = Destructible {
        name: "Motel Mortal",
        category: ItemCategory::Building,
        lei_value: 320_000,
        score_value: 720,
        required_tier: 3,
        half_extents: Vec3::new(5.7, 1.7, 3.2),
        material_sfx: SmashSfxKind::Wood,
        mass_gain: 0.15,
        is_town_hall: false,
    };
    let motel = Model::Host(HostKind::Motel, 1);
    assert!(!blocks_sightline(eye, delta, prop.half_extents));
    assert!(blocks_sightline(
        eye,
        delta,
        sightline_size(&prop, Some(&motel), Vec3::ONE)
    ));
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
