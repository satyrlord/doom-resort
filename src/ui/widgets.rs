//! Common controls and printed surfaces for the menu, report, and HUD.

use super::{
    COL_INK, COL_PAPER, COL_PAPER_SHADE, COL_RED, set_display, set_text,
    type_face::{BODY, slogan, text},
};
use crate::audio::AudioSettings;
use bevy::prelude::*;

/// A flat paper notice with a black edge. The content supplies its own padding.
pub(super) fn notice(node: Node) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            border: UiRect::all(Val::Px(2.0)),
            ..node
        },
        BorderColor(COL_INK),
        BackgroundColor(COL_PAPER),
    )
}

/// The full-width printed band at the head or foot of a notice.
pub(super) fn band(color: Color, node: Node) -> impl Bundle {
    (
        Node {
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
            ..node
        },
        BackgroundColor(color),
    )
}

/// A button is a line of type on paper. The focus prints it white on a red band.
pub(super) fn spawn_menu_button(
    parent: &mut ChildBuilder,
    label: &str,
    size: f32,
    marker: impl Component,
) {
    spawn_button(parent, label, size, JustifyContent::Start, marker);
}

/// A centered button for a row of actions.
pub(super) fn spawn_row_button(
    parent: &mut ChildBuilder,
    label: &str,
    size: f32,
    marker: impl Component,
) {
    spawn_button(parent, label, size, JustifyContent::Center, marker);
}

fn spawn_button(
    parent: &mut ChildBuilder,
    label: &str,
    size: f32,
    justify_content: JustifyContent,
    marker: impl Component,
) {
    let edge = if justify_content == JustifyContent::Center {
        COL_INK
    } else {
        COL_PAPER
    };
    parent
        .spawn((
            Button,
            Node {
                height: Val::Px((size * 1.7).round()),
                padding: UiRect::horizontal(Val::Px(16.0)),
                justify_content,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor(edge),
            BackgroundColor(COL_PAPER),
            marker,
        ))
        .with_child((Text::new(label), slogan(size), TextColor(COL_INK)));
}

pub(super) fn paint_focus(background: &mut Mut<BackgroundColor>, focused: bool) {
    let color = if focused { COL_RED } else { COL_PAPER };
    background.set_if_neq(BackgroundColor(color));
}

type ButtonPaint = (With<Button>, Changed<BackgroundColor>);

/// Keep the label readable on the present color of its button.
pub(super) fn ink_button_labels(
    buttons: Query<(&BackgroundColor, &Children), ButtonPaint>,
    mut labels: Query<&mut TextColor>,
) {
    for (background, children) in &buttons {
        let color = if background.0 == COL_RED {
            COL_PAPER
        } else {
            COL_INK
        };
        for &child in children {
            if let Ok(mut label) = labels.get_mut(child) {
                label.0 = color;
            }
        }
    }
}

/// A flat meter. The fill entity gets the marker.
pub(super) fn spawn_meter(
    parent: &mut ChildBuilder,
    width: Val,
    height: f32,
    color: Color,
    marker: impl Component,
) {
    parent
        .spawn((
            Node {
                width,
                height: Val::Px(height),
                ..default()
            },
            BackgroundColor(COL_PAPER_SHADE),
        ))
        .with_child((
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(color),
            marker,
        ));
}

#[derive(Component)]
pub(crate) struct MusicToast;

pub(super) fn spawn_music_toast(parent: &mut ChildBuilder) {
    parent
        .spawn((
            MusicToast,
            band(
                COL_INK,
                Node {
                    display: Display::None,
                    ..default()
                },
            ),
        ))
        .with_child((Text::new(""), text(BODY), TextColor(COL_PAPER)));
}

pub(super) fn update_music_toasts(
    settings: Res<AudioSettings>,
    mut toasts: Query<(&mut Node, &Children), With<MusicToast>>,
    mut labels: Query<&mut Text>,
) {
    if !settings.is_changed() {
        return;
    }
    let message = settings
        .status_toast
        .as_ref()
        .map(|(msg, _)| msg.as_str())
        .unwrap_or_default();
    let display = if message.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    for (mut node, children) in &mut toasts {
        set_display(&mut node, display);
        for &child in children {
            if let Ok(mut text) = labels.get_mut(child) {
                set_text(&mut text, message);
            }
        }
    }
}
