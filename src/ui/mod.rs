pub mod hud;
pub mod menu;
pub mod report;

use bevy::prelude::*;

use crate::audio::{AudioEngine, foley::SfxKind};
use crate::input::PlayerInput;
use crate::state::GameSession;

pub const COL_NAVY: Color = Color::srgba(0.07, 0.11, 0.20, 0.84);
pub const COL_NAVY_SOLID: Color = Color::srgb(0.09, 0.13, 0.22);
pub const COL_CRIMSON: Color = Color::srgb(0.77, 0.14, 0.15);
pub const COL_CRIMSON_HOVER: Color = Color::srgb(0.89, 0.20, 0.20);
pub const COL_GOLD: Color = Color::srgb(0.94, 0.75, 0.22);
pub const COL_CREAM: Color = Color::srgb(0.95, 0.90, 0.80);
pub const COL_INK: Color = Color::srgb(0.11, 0.12, 0.16);
pub const COL_SNOW: Color = Color::srgb(0.96, 0.98, 1.0);
pub const COL_MUTED: Color = Color::srgb(0.76, 0.80, 0.88);
pub const COL_TEAL: Color = Color::srgb(0.14, 0.62, 0.64);

fn tick_toast(session: &mut GameSession, dt: f32) {
    if let Some((_, remaining)) = &mut session.status_toast {
        *remaining -= dt;
        if *remaining <= 0.0 {
            session.status_toast = None;
        }
    }
}

fn move_focus(input: &PlayerInput, index: &mut usize, count: usize, audio: &AudioEngine) {
    let prev = input.menu_left || input.menu_up;
    let next = input.menu_right || input.menu_down;
    if prev != next {
        let step = if prev { count - 1 } else { 1 };
        *index = (*index + step) % count;
        audio.play_sfx(SfxKind::UiClick);
    }
}

type ButtonStyle<T> = (
    &'static T,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

type MouseChanges<'w, 's, T> =
    Query<'w, 's, (&'static Interaction, &'static T), Changed<Interaction>>;

// A click takes precedence over a simultaneous keyboard or controller confirmation.
fn button_action<'a, T: Component, A>(
    index: &mut usize,
    confirm: bool,
    buttons: impl Iterator<Item = &'a T>,
    changes: &MouseChanges<T>,
    choice: impl Fn(&T) -> (usize, A),
) -> Option<A> {
    let mut confirmed = if confirm {
        buttons
            .map(&choice)
            .find(|(pos, _)| *pos == *index)
            .map(|(_, action)| action)
    } else {
        None
    };
    for (interaction, button) in changes {
        let (position, action) = choice(button);
        match interaction {
            Interaction::Hovered => *index = position,
            Interaction::Pressed => {
                *index = position;
                confirmed = Some(action);
            }
            Interaction::None => {}
        }
    }
    confirmed
}
