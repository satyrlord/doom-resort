//! The table of controls: one column for each action, one row for each device.

use bevy::prelude::*;

use super::{
    COL_INK, COL_PAPER,
    type_face::{SMALL, text},
    widgets::notice,
};

struct Hint {
    action: &'static str,
    keys: &'static [&'static str],
    button: &'static str,
}

const HINTS: [Hint; 8] = [
    Hint::new("Steer", &["A", "D"], "LS"),
    Hint::new("Ram", &["W"], "RT"),
    Hint::new("Brake", &["S"], "LT"),
    Hint::new("Hop, slam", &["Space"], "A"),
    Hint::new("Drift", &["Shift"], "B"),
    Hint::new("Avalanche", &["E"], "X"),
    Hint::new("Music", &["M"], "View"),
    Hint::new("Pause", &["Esc"], "Menu"),
];

impl Hint {
    const fn new(
        action: &'static str,
        keys: &'static [&'static str],
        button: &'static str,
    ) -> Self {
        Self {
            action,
            keys,
            button,
        }
    }
}

/// The shape separates the devices: a square key and a round, filled gamepad button.
#[derive(Clone, Copy, PartialEq)]
enum Cap {
    Key,
    Button,
}

pub(super) fn spawn_key_hints(parent: &mut ChildBuilder) {
    parent
        .spawn(notice(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::auto(HINTS.len() as u16 + 1),
            justify_items: JustifyItems::Center,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: Val::Px(14.0),
            row_gap: Val::Px(7.0),
            padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
            ..default()
        }))
        .with_children(|table| {
            spawn_label(table, "");
            for hint in &HINTS {
                spawn_label(table, hint.action);
            }
            spawn_label(table, "Keyboard");
            for hint in &HINTS {
                spawn_caps(table, hint.keys, Cap::Key);
            }
            spawn_label(table, "Gamepad");
            for hint in &HINTS {
                spawn_caps(table, &[hint.button], Cap::Button);
            }
        });
}

fn spawn_label(table: &mut ChildBuilder, label: &str) {
    table.spawn((Text::new(label), text(SMALL), TextColor(COL_INK)));
}

fn spawn_caps(table: &mut ChildBuilder, labels: &[&str], cap: Cap) {
    let (ground, ink, border, radius) = match cap {
        Cap::Key => (COL_PAPER, COL_INK, 2.0, 3.0),
        Cap::Button => (COL_INK, COL_PAPER, 0.0, 13.0),
    };
    table
        .spawn(Node {
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|caps| {
            for &label in labels {
                caps.spawn((
                    Node {
                        min_width: Val::Px(26.0),
                        height: Val::Px(26.0),
                        padding: UiRect::horizontal(Val::Px(6.0)),
                        border: UiRect::all(Val::Px(border)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor(COL_INK),
                    BorderRadius::all(Val::Px(radius)),
                    BackgroundColor(ground),
                ))
                .with_child((Text::new(label), text(SMALL), TextColor(ink)));
            }
        });
}
