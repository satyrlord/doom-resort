//! Video panel, drop-down lists and frame-rate readout.

use super::{Editor, Feedback, Field, Fields, PAGE_SIZE, Popup, Target};
use crate::display::{Adapters, RenderScale, VideoOptions, VideoSettings};
use crate::ui::{
    COL_INK, COL_PAPER, COL_RED, COL_SCRIM, COL_YELLOW,
    menu::MenuNav,
    set_display, set_text,
    type_face::{self, BODY, SMALL, slogan},
    widgets::{band, notice, spawn_row_button},
};
use bevy::{ecs::system::SystemParam, prelude::*};

const ROW_HEIGHT: f32 = 36.0;
const ROW_GAP: f32 = 2.0;
const VALUE_WIDTH: f32 = 520.0;

#[derive(Component)]
pub(super) enum Part {
    Root,
    List(usize),
    Switch(usize),
}

#[derive(Component)]
pub(super) enum Caption {
    Value(usize),
    Choice(usize, usize),
    Status,
}

#[derive(Component)]
pub(super) struct Fps;

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        type_face::text(size),
        TextColor(color),
        TextLayout::new_with_no_wrap(),
    )
}

fn line(height: f32) -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Px(height),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    }
}

pub(super) fn spawn_panel(mut commands: Commands, adapters: Res<Adapters>) {
    let fields = Fields::new(&adapters, adapters.startup);
    commands
        .spawn((
            Part::Root,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(35),
            BackgroundColor(COL_SCRIM),
        ))
        .with_children(|root| {
            root.spawn(notice(Node {
                width: Val::Px(880.0),
                ..default()
            }))
            .with_children(|card| {
                header(card, &adapters);
                card.spawn(Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(ROW_GAP),
                    ..default()
                })
                .with_children(|rows| {
                    for i in 0..fields.0.len() {
                        row(rows, i, &fields);
                    }
                });
                footer(card);
            });
        });
    commands.insert_resource(fields);
    commands.spawn((
        Fps,
        GlobalZIndex(60),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(14.0),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(COL_INK),
        text("", SMALL, COL_PAPER),
    ));
}

fn header(card: &mut ChildBuilder, adapters: &Adapters) {
    card.spawn(band(
        COL_RED,
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    ))
    .with_children(|header| {
        header.spawn((
            Text::new("OPTIONS"),
            slogan(48.0),
            TextColor(COL_PAPER),
            TextLayout::new_with_no_wrap(),
        ));
        let name = type_face::fit_label(&adapters.active, 48);
        header.spawn(text(&format!("In use: {name}"), SMALL, COL_PAPER));
    });
}

fn row(card: &mut ChildBuilder, index: usize, fields: &Fields) {
    let field = &fields.0[index];
    card.spawn((
        Button,
        Target::Row(index),
        Node {
            padding: UiRect::axes(Val::Px(14.0), Val::Px(3.0)),
            ..line(ROW_HEIGHT)
        },
        BorderColor(Color::NONE),
        BackgroundColor(COL_PAPER),
    ))
    .with_children(|row| {
        row.spawn(text(field.label, BODY, COL_INK));
        row.spawn((
            Node {
                width: Val::Px(VALUE_WIDTH),
                padding: UiRect::horizontal(Val::Px(12.0)),
                border: UiRect::bottom(Val::Px(2.0)),
                ..line(ROW_HEIGHT - 6.0)
            },
            BorderColor(COL_INK),
            BackgroundColor(COL_PAPER),
        ))
        .with_children(|value| {
            value.spawn((Caption::Value(index), text("", BODY, COL_INK)));
            if field.toggle {
                switch(value, index);
            } else {
                dropdown(value, index, fields);
            }
        });
    });
}

/// A square check slide. The value text beside it also gives the state.
fn switch(value: &mut ChildBuilder, index: usize) {
    value
        .spawn((
            Part::Switch(index),
            Node {
                width: Val::Px(42.0),
                height: Val::Px(22.0),
                padding: UiRect::all(Val::Px(2.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor(COL_INK),
            BackgroundColor(COL_PAPER),
        ))
        .with_child((
            Node {
                width: Val::Px(16.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(COL_INK),
        ));
}

fn dropdown(value: &mut ChildBuilder, index: usize, fields: &Fields) {
    value.spawn((
        Node {
            width: Val::Px(11.0),
            height: Val::Px(11.0),
            border: UiRect {
                right: Val::Px(2.0),
                bottom: Val::Px(2.0),
                ..default()
            },
            margin: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        BorderColor(COL_INK),
    ));
    let field = &fields.0[index];
    let below = index < fields.0.len() / 2;
    // Cover whole rows so the edge of a list never cuts through a value.
    let room = if below {
        fields.0.len() - index - 1
    } else {
        index
    };
    let count = field.choices.len().min(PAGE_SIZE + 1);
    let height = ((ROW_HEIGHT + ROW_GAP) * room.min(count) as f32 - 10.0) / count as f32;
    value
        .spawn((
            Part::List(index),
            GlobalZIndex(45),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                top: if below {
                    Val::Px(ROW_HEIGHT - 2.0)
                } else {
                    Val::Auto
                },
                bottom: if below {
                    Val::Auto
                } else {
                    Val::Px(ROW_HEIGHT - 2.0)
                },
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(2.0)),
                padding: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(COL_PAPER),
            BorderColor(COL_INK),
        ))
        .with_children(|popup| {
            for (i, choice) in field.choices.iter().enumerate() {
                item(popup, Target::Item(index, i), &choice.label, height);
            }
            if field.choices.len() > PAGE_SIZE {
                item(popup, Target::NextPage, "More adapters", height);
            }
        });
}

fn item(popup: &mut ChildBuilder, target: Target, label: &str, height: f32) {
    popup
        .spawn((
            Button,
            target,
            Node {
                border: UiRect::left(Val::Px(8.0)),
                padding: UiRect::left(Val::Px(10.0)),
                ..line(height)
            },
            BorderColor(Color::NONE),
            BackgroundColor(COL_PAPER),
        ))
        .with_children(|entry| {
            let mut label = entry.spawn(text(label, SMALL, COL_INK));
            if let Target::Item(row, index) = target {
                label.insert(Caption::Choice(row, index));
            }
        });
}

fn footer(card: &mut ChildBuilder) {
    card.spawn(Node {
        padding: UiRect::axes(Val::Px(28.0), Val::Px(14.0)),
        border: UiRect::top(Val::Px(2.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(12.0),
        ..default()
    })
    .insert(BorderColor(COL_INK))
    .with_children(|area| {
        area.spawn((Caption::Status, text("", SMALL, COL_INK)));
        area.spawn(Node {
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|buttons| {
            spawn_row_button(buttons, "APPLY", 24.0, Target::Apply);
            spawn_row_button(buttons, "RESTORE DEFAULTS", 24.0, Target::Defaults);
            spawn_row_button(buttons, "BACK", 24.0, Target::Back);
        });
    });
}

type ControlStyle = (
    &'static Target,
    &'static mut Node,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

#[derive(SystemParam)]
pub(super) struct Panel<'w, 's> {
    parts: Query<
        'w,
        's,
        (
            &'static Part,
            &'static mut Node,
            &'static mut BackgroundColor,
        ),
        Without<Target>,
    >,
    buttons: Query<'w, 's, ControlStyle>,
    labels: Query<'w, 's, (&'static Caption, &'static mut Text)>,
}

pub(super) fn refresh(
    nav: Res<MenuNav>,
    editor: Option<Res<Editor>>,
    settings: Res<VideoOptions>,
    adapters: Res<Adapters>,
    mut fields: ResMut<Fields>,
    mut panel: Panel,
) {
    if !nav.is_changed() && !editor.as_ref().is_some_and(|e| e.is_changed()) {
        return;
    }
    if let Some(editor) = &editor
        && fields.1 != editor.draft.adapter
    {
        *fields = Fields::new(&adapters, editor.draft.adapter);
    }
    panel.update_parts(editor.as_deref(), &fields);
    let Some(editor) = editor else { return };
    for (&target, mut node, mut bg, mut border) in &mut panel.buttons {
        let (fill, stroke) = editor.style(target, &fields, &mut node);
        bg.set_if_neq(BackgroundColor(fill));
        border.set_if_neq(BorderColor(stroke));
    }
    panel.update_labels(&editor, &fields, &settings, &adapters);
}

impl Panel<'_, '_> {
    fn update_labels(
        &mut self,
        editor: &Editor,
        fields: &Fields,
        settings: &VideoOptions,
        adapters: &Adapters,
    ) {
        for (caption, mut label) in &mut self.labels {
            let value = match *caption {
                Caption::Value(i) => {
                    let row = &fields.0[i];
                    &row.choices[row.selected(&editor.draft)].label
                }
                Caption::Choice(row, i) => &fields.0[row].choices[i].label,
                Caption::Status => editor.status(settings, adapters),
            };
            set_text(&mut label, value);
        }
    }

    fn update_parts(&mut self, editor: Option<&Editor>, fields: &Fields) {
        for (part, mut node, mut color) in &mut self.parts {
            match *part {
                Part::Root => set_display(&mut node, display(editor.is_some())),
                Part::List(i) => {
                    set_display(&mut node, display(editor.is_some_and(|e| e.list_open(i))));
                }
                Part::Switch(i) => {
                    let on = editor.is_some_and(|e| fields.0[i].selected(&e.draft) == 1);
                    paint_switch(&mut node, &mut color, on);
                }
            }
        }
    }
}

fn paint_switch(node: &mut Mut<Node>, color: &mut Mut<BackgroundColor>, on: bool) {
    color.set_if_neq(BackgroundColor(if on { COL_YELLOW } else { COL_PAPER }));
    let justify = if on {
        JustifyContent::End
    } else {
        JustifyContent::Start
    };
    if node.justify_content != justify {
        node.justify_content = justify;
    }
}

fn display(show: bool) -> Display {
    if show { Display::Flex } else { Display::None }
}

impl Editor {
    fn list_open(&self, index: usize) -> bool {
        self.focus == Target::Row(index) && self.popup.is_some()
    }

    fn style(&self, target: Target, fields: &Fields, node: &mut Mut<Node>) -> (Color, Color) {
        match target {
            Target::Item(i, index) => self.item_style(&fields.0[i], index, node),
            Target::NextPage => (
                focus_fill(matches!(self.popup, Some(Popup::NextPage(_)))),
                Color::NONE,
            ),
            Target::Row(_) => (focus_fill(self.focus == target), Color::NONE),
            _ => (focus_fill(self.focus == target), COL_INK),
        }
    }

    fn item_style(&self, field: &Field, index: usize, node: &mut Mut<Node>) -> (Color, Color) {
        let page = self.popup.map_or(0, Popup::page);
        set_display(node, display(index / PAGE_SIZE == page));
        let selected = field.selected(&self.draft) == index;
        let mark = if selected { COL_INK } else { Color::NONE };
        (focus_fill(self.popup == Some(Popup::Item(index))), mark)
    }

    fn status(&self, settings: &VideoOptions, adapters: &Adapters) -> &'static str {
        if self.popup.is_some() {
            return "Enter / A: Select     Esc / B: Cancel";
        }
        if self.feedback == Feedback::SaveFailed {
            return "Cannot save options. Only this session changed. Adapter unchanged.";
        }
        if self.draft.adapter != settings.adapter {
            return "Adapter change pending. Select Apply, then restart the game.";
        }
        if self.draft != *settings {
            return "Unsaved changes. Back discards them.";
        }
        if settings.adapter != adapters.startup {
            return "Options saved. Restart the game to use the selected adapter.";
        }
        match self.feedback {
            Feedback::Fallback => {
                "Saved adapter unavailable. The game selected an adapter automatically."
            }
            Feedback::Saved => "Options saved.",
            _ => "Enter / A: Select     Esc / B: Back",
        }
    }
}

fn focus_fill(focused: bool) -> Color {
    if focused { COL_RED } else { COL_PAPER }
}

pub(super) fn update_fps(
    time: Option<Res<Time<Real>>>,
    settings: Res<VideoSettings>,
    cameras: Query<&Camera, With<Camera3d>>,
    mut sample: Local<(u32, f32)>,
    mut counter: Single<(&mut Node, &mut Text), With<Fps>>,
) {
    let Some(time) = time else { return };
    let (node, label) = &mut *counter;
    if settings.is_changed() {
        if !settings.show_fps {
            set_text(label, "");
        }
        set_display(node, display(settings.show_fps && !label.0.is_empty()));
        *sample = (0, 0.0);
    }
    let dt = time.delta_secs();
    if !settings.show_fps || dt <= 0.0 {
        return;
    }
    sample.0 += 1;
    sample.1 += dt;
    if sample.1 >= 0.5 {
        let fps = sample.0 as f32 / sample.1;
        let size = cameras
            .get_single()
            .ok()
            .and_then(Camera::physical_target_size);
        set_text(label, &fps_label(fps, settings.scale, size));
        set_display(node, Display::Flex);
        *sample = (0, 0.0);
    }
}

fn fps_label(fps: f32, scale: RenderScale, size: Option<UVec2>) -> String {
    if let (RenderScale::Automatic, Some(size)) = (scale, size) {
        return format!("{fps:.0} FPS  {}×{}", size.x, size.y);
    }
    format!("{fps:.0} FPS")
}

#[cfg(test)]
#[test]
fn frame_rate_shows_the_actual_scene_size_only_in_automatic_mode() {
    let size = Some(UVec2::new(720, 405));
    assert_eq!(
        fps_label(29.9, RenderScale::Automatic, size),
        "30 FPS  720×405"
    );
    assert_eq!(fps_label(29.9, RenderScale::Automatic, None), "30 FPS");
    assert_eq!(fps_label(29.9, RenderScale::ThreeQuarters, size), "30 FPS");
}

#[cfg(test)]
#[test]
fn fps_badge_waits_for_a_measurement_and_clears_stale_text_when_hidden() {
    use std::time::Duration;

    let mut app = App::new();
    app.init_resource::<Adapters>()
        .insert_resource(Time::<Real>::default())
        .insert_resource(VideoSettings {
            show_fps: true,
            ..default()
        })
        .add_systems(Startup, spawn_panel)
        .add_systems(Update, update_fps);
    app.update();
    let badge = |app: &mut App| {
        let world = app.world_mut();
        let (node, label) = world
            .query_filtered::<(&Node, &Text), With<Fps>>()
            .single(world);
        (node.display, label.0.clone())
    };
    assert_eq!(badge(&mut app), (Display::None, String::new()));

    for _ in 0..32 {
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_micros(15_625));
        app.update();
    }
    assert_eq!(badge(&mut app), (Display::Flex, "64 FPS".into()));

    app.world_mut().resource_mut::<VideoSettings>().shadows = false;
    app.update();
    assert_eq!(badge(&mut app), (Display::Flex, "64 FPS".into()));

    app.world_mut().resource_mut::<VideoSettings>().show_fps = false;
    app.update();
    assert_eq!(badge(&mut app), (Display::None, String::new()));

    app.world_mut().resource_mut::<VideoSettings>().show_fps = true;
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(Duration::from_micros(31_250));
    app.update();
    assert_eq!(badge(&mut app), (Display::None, String::new()));

    for _ in 0..15 {
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_micros(31_250));
        app.update();
    }
    assert_eq!(badge(&mut app), (Display::Flex, "32 FPS".into()));
}
