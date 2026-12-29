//! Keyboard and gamepad controls, menu navigation, and dual-motor rumble.

use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use std::time::Duration;

use doom_resort::state::{AppState, DriveInput, RumbleEvent};

#[derive(Resource, Default, Debug, PartialEq)]
pub struct MenuInput {
    pub pause_pressed: bool,
    pub music_toggle_pressed: bool,
    // Menu actions fire once per press, even when the gameplay control is held.
    pub menu_up: bool,
    pub menu_down: bool,
    pub menu_left: bool,
    pub menu_right: bool,
    pub menu_confirm: bool,
    pub menu_back: bool,
    stick_nav: IVec2,
}

pub fn read_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut input: ResMut<MenuInput>,
    mut drive: ResMut<DriveInput>,
) {
    let (mut next, mut movement) = MenuInput::from_keyboard(&keys);
    let mut best_stick = Vec2::ZERO;
    for gp in &gamepads {
        let stick = next.add_gamepad(gp, &mut movement);
        if stick.abs().max_element() > best_stick.abs().max_element() {
            best_stick = stick;
        }
    }
    movement.steer = movement.steer.clamp(-1.0, 1.0);
    next.stick_nav = stick_direction(best_stick, input.stick_nav);

    if next.stick_nav.x != input.stick_nav.x {
        next.menu_left |= next.stick_nav.x < 0;
        next.menu_right |= next.stick_nav.x > 0;
    }
    if next.stick_nav.y != input.stick_nav.y {
        next.menu_down |= next.stick_nav.y < 0;
        next.menu_up |= next.stick_nav.y > 0;
    }
    drive.set_if_neq(movement);
    input.set_if_neq(next);
}

fn stick_direction(stick: Vec2, prev: IVec2) -> IVec2 {
    const ENGAGE: f32 = 0.62;
    const RELEASE: f32 = 0.40;
    // A diagonal moves focus on one axis. A tie favors vertical movement.
    let y_dominant = match (prev.x != 0, prev.y != 0) {
        (false, true) => stick.y.abs() + 0.06 >= stick.x.abs(),
        (true, false) => stick.y.abs() > stick.x.abs() + 0.06,
        _ => stick.y.abs() >= stick.x.abs(),
    };
    if y_dominant {
        let dir = stick.y.signum() as i32;
        let threshold = if prev.y == dir { RELEASE } else { ENGAGE };
        if stick.y.abs() > threshold {
            IVec2::new(0, dir)
        } else {
            IVec2::ZERO
        }
    } else {
        let dir = stick.x.signum() as i32;
        let threshold = if prev.x == dir { RELEASE } else { ENGAGE };
        if stick.x.abs() > threshold {
            IVec2::new(dir, 0)
        } else {
            IVec2::ZERO
        }
    }
}

impl MenuInput {
    fn from_keyboard(keys: &ButtonInput<KeyCode>) -> (Self, DriveInput) {
        use KeyCode::*;
        let left = [KeyA, ArrowLeft];
        let right = [KeyD, ArrowRight];
        let up = [KeyW, ArrowUp];
        let down = [KeyS, ArrowDown];
        let held = |pair| if keys.any_pressed(pair) { 1.0 } else { 0.0 };
        let movement = DriveInput {
            steer: held(right) - held(left),
            brake: held(down),
            ram: held(up),
            hop_pressed: keys.just_pressed(Space),
            avalanche_pressed: keys.just_pressed(KeyE),
            scoop_held: keys.any_pressed([ShiftLeft, ShiftRight]),
        };
        let buttons = Self {
            pause_pressed: keys.just_pressed(Escape),
            music_toggle_pressed: keys.just_pressed(KeyM),
            menu_up: keys.any_just_pressed(up),
            menu_down: keys.any_just_pressed(down),
            menu_left: keys.any_just_pressed(left),
            menu_right: keys.any_just_pressed(right),
            menu_confirm: keys.any_just_pressed([Enter, NumpadEnter, Space]),
            menu_back: keys.just_pressed(Escape),
            ..default()
        };
        (buttons, movement)
    }

    fn add_gamepad(&mut self, gp: &Gamepad, drive: &mut DriveInput) -> Vec2 {
        use GamepadButton::*;
        const DEAD_ZONE: f32 = 0.14;
        let x = gp.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let y = gp.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        if x.abs() > DEAD_ZONE {
            let scaled = (x.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE);
            drive.steer += x.signum() * scaled.clamp(0.0, 1.0);
        }
        if gp.pressed(DPadLeft) {
            drive.steer -= 1.0;
        }
        if gp.pressed(DPadRight) {
            drive.steer += 1.0;
        }

        let trigger = |button: GamepadButton| gp.get(button).unwrap_or(0.0).clamp(0.0, 1.0);
        drive.brake = drive.brake.max(trigger(LeftTrigger2));
        drive.ram = drive.ram.max(trigger(RightTrigger2));
        drive.hop_pressed |= gp.just_pressed(South);
        drive.avalanche_pressed |= gp.just_pressed(West);
        drive.scoop_held |= gp.pressed(East);
        self.pause_pressed |= gp.just_pressed(Start);
        self.music_toggle_pressed |= gp.just_pressed(Select);
        self.menu_confirm |= gp.just_pressed(South);
        self.menu_back |= gp.just_pressed(East);
        self.menu_up |= gp.just_pressed(DPadUp);
        self.menu_down |= gp.just_pressed(DPadDown);
        self.menu_left |= gp.just_pressed(DPadLeft);
        self.menu_right |= gp.just_pressed(DPadRight);
        Vec2::new(x, y)
    }
}

fn rumble_active(current: AppState, next: &NextState<AppState>) -> bool {
    let playing = current.in_run();
    let leaving = matches!(
        next,
        NextState::Pending(AppState::Paused | AppState::Menu | AppState::Report)
    );
    playing && !leaving
}

pub fn dispatch_rumble(
    state: Res<State<AppState>>,
    next_state: Res<NextState<AppState>>,
    mut events: EventReader<RumbleEvent>,
    gamepads: Query<Entity, With<Gamepad>>,
    mut writer: EventWriter<GamepadRumbleRequest>,
) {
    if !rumble_active(*state.get(), &next_state) {
        let had_events = !events.is_empty();
        events.clear();
        if had_events || state.is_changed() {
            for gamepad in &gamepads {
                writer.send(GamepadRumbleRequest::Stop { gamepad });
            }
        }
        return;
    }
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

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        use doom_resort::GameSet;
        app.init_resource::<MenuInput>()
            .add_systems(Update, read_player_input.in_set(GameSet::Input))
            .add_systems(Update, dispatch_rumble.in_set(GameSet::Present));
    }
}
