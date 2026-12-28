//! Common controls for the menu, report, and HUD.

use super::{COL_CREAM, COL_GOLD, COL_NAVY_SOLID, COL_SNOW, set_display, set_text};
use crate::audio::AudioSettings;
use bevy::prelude::*;

struct ButtonLayout {
    min_width: f32,
    height: f32,
    padding: f32,
    size: f32,
    border: Color,
}

pub(super) fn spawn_menu_button(
    parent: &mut ChildBuilder,
    label: &str,
    min_width: f32,
    marker: impl Component,
) {
    spawn_button(
        parent,
        label,
        marker,
        ButtonLayout {
            min_width,
            height: 46.0,
            padding: 22.0,
            size: 19.0,
            border: COL_CREAM.with_alpha(0.35),
        },
    );
}

pub(super) fn spawn_report_button(parent: &mut ChildBuilder, label: &str, marker: impl Component) {
    spawn_button(
        parent,
        label,
        marker,
        ButtonLayout {
            min_width: 170.0,
            height: 44.0,
            padding: 18.0,
            size: 16.0,
            border: COL_GOLD,
        },
    );
}

fn spawn_button(
    parent: &mut ChildBuilder,
    label: &str,
    marker: impl Component,
    layout: ButtonLayout,
) {
    parent
        .spawn((
            Button,
            Node {
                min_width: Val::Px(layout.min_width),
                height: Val::Px(layout.height),
                padding: UiRect::horizontal(Val::Px(layout.padding)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(4.0)),
            BorderColor(layout.border),
            BackgroundColor(COL_NAVY_SOLID),
            marker,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: layout.size,
                    ..default()
                },
                TextColor(COL_SNOW),
            ));
        });
}

#[derive(Component)]
pub(crate) struct MusicToast;

pub(super) fn spawn_music_toast(parent: &mut ChildBuilder) {
    parent
        .spawn((
            MusicToast,
            Node {
                display: Display::None,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(4.0)),
            BackgroundColor(COL_NAVY_SOLID),
        ))
        .with_child((
            Text::new(""),
            TextFont {
                font_size: 15.0,
                ..default()
            },
            TextColor(COL_CREAM),
        ));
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
