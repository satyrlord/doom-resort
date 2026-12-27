//! Unified Xbox Controller (gilrs) + Keyboard input and dual-motor haptic rumble.

use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Resource, Default, Debug)]
pub struct PlayerInput {
    pub steer: f32,
    pub brake: f32,
    pub ram: f32,
    pub hop_pressed: bool,
    pub scoop_held: bool,
    pub pause_pressed: bool,
    pub music_toggle_pressed: bool,
    // Menu navigation edge-triggered actions
    pub menu_up: bool,
    pub menu_down: bool,
    pub menu_left: bool,
    pub menu_right: bool,
    pub menu_confirm: bool,
    pub menu_back: bool,
    pub controller_connected: bool,
    // Internal edge-tracking state
    prev_nav_y: i8,
    prev_nav_x: i8,
}

#[derive(Event, Clone, Copy, Debug)]
pub struct RumbleEvent {
    pub strong: f32,
    pub weak: f32,
    pub duration_secs: f32,
}

pub fn read_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut input: ResMut<PlayerInput>,
) {
    let mut steer = 0.0_f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        steer -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        steer += 1.0;
    }

    let mut brake: f32 = if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        1.0
    } else {
        0.0
    };
    let mut ram: f32 = if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        1.0
    } else {
        0.0
    };
    let mut hop_pressed = keys.just_pressed(KeyCode::Space);
    let mut scoop_held = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let mut pause_pressed = keys.just_pressed(KeyCode::Escape);
    let mut music_toggle_pressed = keys.just_pressed(KeyCode::KeyM);

    let mut menu_up = keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW);
    let mut menu_down = keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS);
    let mut menu_left = keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA);
    let mut menu_right = keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD);
    let mut menu_confirm = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
    let mut menu_back = keys.just_pressed(KeyCode::Escape);

    let mut stick_nav_x = 0i8;
    let mut stick_nav_y = 0i8;
    let mut connected = false;

    for (_entity, gp) in &gamepads {
        connected = true;

        // Left Stick X with 0.14 radial deadzone + D-Pad
        let lx = gp.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let ly = gp.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        if lx.abs() > 0.14 {
            let scaled = (lx.abs() - 0.14) / (1.0 - 0.14);
            steer += lx.signum() * scaled.clamp(0.0, 1.0);
        }
        if gp.pressed(GamepadButton::DPadLeft) {
            steer -= 1.0;
        }
        if gp.pressed(GamepadButton::DPadRight) {
            steer += 1.0;
        }

        // Analog triggers (Xbox LT brake, RT ram)
        let lt = gp.get(GamepadButton::LeftTrigger2).unwrap_or(0.0);
        let rt = gp.get(GamepadButton::RightTrigger2).unwrap_or(0.0);
        brake = brake.max(lt.clamp(0.0, 1.0));
        ram = ram.max(rt.clamp(0.0, 1.0));

        // Buttons: A hop/slam, B scoop-drift, Start pause, Select music toggle
        if gp.just_pressed(GamepadButton::South) {
            hop_pressed = true;
            menu_confirm = true;
        }
        if gp.pressed(GamepadButton::East) {
            scoop_held = true;
        }
        if gp.just_pressed(GamepadButton::East) {
            menu_back = true;
        }
        if gp.just_pressed(GamepadButton::Start) {
            pause_pressed = true;
        }
        if gp.just_pressed(GamepadButton::Select) {
            music_toggle_pressed = true;
        }

        // D-Pad menu nav
        if gp.just_pressed(GamepadButton::DPadUp) {
            menu_up = true;
        }
        if gp.just_pressed(GamepadButton::DPadDown) {
            menu_down = true;
        }
        if gp.just_pressed(GamepadButton::DPadLeft) {
            menu_left = true;
        }
        if gp.just_pressed(GamepadButton::DPadRight) {
            menu_right = true;
        }

        if ly.abs() >= lx.abs() {
            if ly > 0.62 {
                stick_nav_y = 1;
            } else if ly < -0.62 {
                stick_nav_y = -1;
            }
        } else if lx > 0.62 {
            stick_nav_x = 1;
        } else if lx < -0.62 {
            stick_nav_x = -1;
        }
    }

    if stick_nav_y == 1 && input.prev_nav_y != 1 {
        menu_up = true;
    } else if stick_nav_y == -1 && input.prev_nav_y != -1 {
        menu_down = true;
    }
    if stick_nav_x == -1 && input.prev_nav_x != -1 {
        menu_left = true;
    } else if stick_nav_x == 1 && input.prev_nav_x != 1 {
        menu_right = true;
    }

    input.prev_nav_y = stick_nav_y;
    input.prev_nav_x = stick_nav_x;

    input.steer = steer.clamp(-1.0, 1.0);
    input.brake = brake.clamp(0.0, 1.0);
    input.ram = ram.clamp(0.0, 1.0);
    input.hop_pressed = hop_pressed;
    input.scoop_held = scoop_held;
    input.pause_pressed = pause_pressed;
    input.music_toggle_pressed = music_toggle_pressed;
    input.menu_up = menu_up;
    input.menu_down = menu_down;
    input.menu_left = menu_left;
    input.menu_right = menu_right;
    input.menu_confirm = menu_confirm;
    input.menu_back = menu_back;
    input.controller_connected = connected;
}

pub fn dispatch_rumble(
    mut events: EventReader<RumbleEvent>,
    gamepads: Query<Entity, With<Gamepad>>,
    mut writer: EventWriter<GamepadRumbleRequest>,
) {
    for ev in events.read() {
        for gamepad in &gamepads {
            writer.send(GamepadRumbleRequest::Add {
                gamepad,
                duration: Duration::from_secs_f32(ev.duration_secs.clamp(0.04, 1.2)),
                intensity: GamepadRumbleIntensity {
                    strong_motor: ev.strong.clamp(0.0, 1.0),
                    weak_motor: ev.weak.clamp(0.0, 1.0),
                },
            });
        }
    }
}
