//! Video panel, drop-down lists and frame-rate readout.

use super::{Editor, Feedback, Field, Fields, PAGE_SIZE, Target, fields::device_label};
use crate::display::{Adapters, VideoProfiles, VideoSettings};
use crate::ui::{
    COL_CREAM, COL_CRIMSON, COL_GOLD, COL_MUTED, COL_NAVY, COL_NAVY_SOLID, COL_SNOW, COL_TEAL,
    menu::MenuNav, set_display, set_text, widgets::spawn_menu_button,
};
use bevy::{ecs::system::SystemParam, prelude::*};

const INSET: Color = Color::srgb(0.055, 0.09, 0.16);
const SHELF: Color = Color::srgb(0.15, 0.21, 0.32);
const ROW_HEIGHT: f32 = 42.0;
const ROW_GAP: f32 = 4.0;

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
    Help,
    Status,
}

#[derive(Component)]
pub(super) struct Fps;

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: size,
            ..default()
        },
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
            BackgroundColor(Color::srgba(0.025, 0.045, 0.10, 0.62)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(852.0),
                    padding: UiRect::axes(Val::Px(28.0), Val::Px(20.0)),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(2.0)),
                    row_gap: Val::Px(ROW_GAP),
                    ..default()
                },
                BorderRadius::all(Val::Px(6.0)),
                BackgroundColor(COL_NAVY_SOLID),
                BorderColor(COL_GOLD),
            ))
            .with_children(|card| {
                header(card, &adapters);
                for i in 0..fields.0.len() {
                    row(card, i, &fields);
                }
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
        BackgroundColor(COL_NAVY),
        BorderRadius::all(Val::Px(4.0)),
        text("", 15.0, COL_CREAM),
    ));
}

fn header(card: &mut ChildBuilder, adapters: &Adapters) {
    card.spawn((
        Node {
            margin: UiRect::bottom(Val::Px(10.0)),
            border: UiRect::bottom(Val::Px(2.0)),
            padding: UiRect::bottom(Val::Px(12.0)),
            ..line(64.0)
        },
        BorderColor(COL_GOLD),
    ))
    .with_children(|header| {
        header
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|title| {
                for color in [COL_CRIMSON, COL_GOLD, COL_TEAL] {
                    title.spawn((
                        Node {
                            width: Val::Px(7.0),
                            height: Val::Px(29.0),
                            ..default()
                        },
                        Transform::from_rotation(Quat::from_rotation_z(0.26)),
                        BackgroundColor(color),
                    ));
                }
                title.spawn((
                    text("OPTIONS", 36.0, COL_CREAM),
                    Node {
                        margin: UiRect::left(Val::Px(12.0)),
                        ..default()
                    },
                ));
            });
        header
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(2.0),
                ..default()
            })
            .with_children(|info| {
                info.spawn(text("ACTIVE ADAPTER", 13.0, COL_GOLD));
                info.spawn(text(&device_label(&adapters.active, 58), 15.0, COL_SNOW));
            });
    });
}

fn row(card: &mut ChildBuilder, index: usize, fields: &Fields) {
    let field = &fields.0[index];
    card.spawn((
        Button,
        Target::Row(index),
        Node {
            padding: UiRect::axes(Val::Px(14.0), Val::Px(3.0)),
            border: UiRect::left(Val::Px(4.0)),
            ..line(ROW_HEIGHT)
        },
        BorderColor(Color::NONE),
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(3.0)),
    ))
    .with_children(|row| {
        row.spawn(text(field.label, 18.0, COL_CREAM));
        row.spawn((
            Node {
                width: Val::Px(506.0),
                padding: UiRect::horizontal(Val::Px(14.0)),
                ..line(38.0)
            },
            BackgroundColor(INSET),
            BorderRadius::all(Val::Px(3.0)),
        ))
        .with_children(|value| {
            value.spawn((Caption::Value(index), text("", 16.0, COL_SNOW)));
            if field.toggle {
                switch(value, index);
            } else {
                dropdown(value, index, fields);
            }
        });
    });
}

fn switch(value: &mut ChildBuilder, index: usize) {
    value
        .spawn((
            Part::Switch(index),
            Node {
                width: Val::Px(42.0),
                height: Val::Px(22.0),
                padding: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(SHELF),
            BorderRadius::MAX,
        ))
        .with_child((
            Node {
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(COL_SNOW),
            BorderRadius::MAX,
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
        BorderColor(COL_GOLD),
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
                top: if below { Val::Px(40.0) } else { Val::Auto },
                bottom: if below { Val::Auto } else { Val::Px(40.0) },
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(2.0)),
                padding: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(INSET),
            BorderRadius::all(Val::Px(4.0)),
            BorderColor(COL_GOLD),
        ))
        .with_children(|popup| {
            for (i, choice) in field.choices.iter().enumerate() {
                let color = if choice.enabled {
                    COL_SNOW
                } else {
                    COL_MUTED.with_alpha(0.65)
                };
                item(popup, Target::Item(index, i), &choice.label, color, height);
            }
            if field.choices.len() > PAGE_SIZE {
                item(
                    popup,
                    Target::NextPage,
                    "More adapters  >",
                    COL_GOLD,
                    height,
                );
            }
        });
}

fn item(popup: &mut ChildBuilder, target: Target, label: &str, color: Color, height: f32) {
    popup
        .spawn((
            Button,
            target,
            Node {
                border: UiRect::left(Val::Px(4.0)),
                padding: UiRect::left(Val::Px(10.0)),
                ..line(height)
            },
            BorderColor(Color::NONE),
            BackgroundColor(INSET),
        ))
        .with_children(|entry| {
            let mut label = entry.spawn(text(label, 16.0, color));
            if let Target::Item(row, index) = target {
                label.insert(Caption::Choice(row, index));
            }
        });
}

fn footer(card: &mut ChildBuilder) {
    card.spawn((
        Node {
            height: Val::Px(70.0),
            margin: UiRect::top(Val::Px(10.0)),
            border: UiRect::top(Val::Px(1.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(5.0),
            ..default()
        },
        BorderColor(COL_MUTED.with_alpha(0.3)),
    ))
    .with_children(|area| {
        area.spawn((Caption::Help, text("", 16.0, COL_CREAM)));
        area.spawn((Caption::Status, text("", 14.0, COL_GOLD)));
    });
    card.spawn(line(46.0)).with_children(|buttons| {
        spawn_menu_button(buttons, "APPLY", 250.0, Target::Apply);
        spawn_menu_button(buttons, "RESTORE DEFAULTS", 250.0, Target::Defaults);
        spawn_menu_button(buttons, "BACK", 250.0, Target::Back);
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
    labels: Query<'w, 's, (&'static Caption, &'static mut Text, &'static mut TextColor)>,
}

pub(super) fn refresh(
    nav: Res<MenuNav>,
    editor: Option<Res<Editor>>,
    settings: Res<VideoProfiles>,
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
        bg.0 = fill;
        border.0 = stroke;
    }
    panel.update_labels(&editor, &fields, &settings, &adapters);
}

impl Panel<'_, '_> {
    fn update_labels(
        &mut self,
        editor: &Editor,
        fields: &Fields,
        settings: &VideoProfiles,
        adapters: &Adapters,
    ) {
        for (caption, mut label, mut color) in &mut self.labels {
            let value = match *caption {
                Caption::Value(i) => {
                    let row = &fields.0[i];
                    &row.choices[row.selected(&editor.draft)].label
                }
                Caption::Choice(row, i) => {
                    let item = &fields.0[row].choices[i];
                    color.0 = if item.enabled {
                        COL_SNOW
                    } else {
                        COL_MUTED.with_alpha(0.65)
                    };
                    &item.label
                }
                Caption::Help => editor.help(fields),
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
                    color.0 = if on { COL_TEAL } else { SHELF };
                    node.justify_content = if on {
                        JustifyContent::End
                    } else {
                        JustifyContent::Start
                    };
                }
            }
        }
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
        let focus = self.focus == target;
        match target {
            Target::Row(_) if focus => (SHELF, COL_GOLD),
            Target::Row(_) => (Color::NONE, Color::NONE),
            Target::Item(i, index) => self.item_style(&fields.0[i], index, node),
            Target::NextPage => (SHELF, Color::NONE),
            _ => footer_style(target, focus),
        }
    }

    fn item_style(&self, field: &Field, index: usize, node: &mut Mut<Node>) -> (Color, Color) {
        let cursor = self.popup.unwrap_or_default();
        set_display(node, display(index / PAGE_SIZE == cursor / PAGE_SIZE));
        let selected = field.selected(&self.draft) == index;
        let bg = if index == cursor { COL_CRIMSON } else { INSET };
        (bg, if selected { COL_GOLD } else { Color::NONE })
    }

    fn help(&self, fields: &Fields) -> &'static str {
        match self.focus {
            Target::Row(i) => fields.0[i].help,
            Target::Defaults => "Reset settings for the selected renderer. Select Apply to save.",
            Target::Apply => "Save your choices and apply video settings to the game.",
            _ => "Return to the previous menu and discard any unsaved changes.",
        }
    }

    fn status(&self, settings: &VideoProfiles, adapters: &Adapters) -> &'static str {
        if self.popup.is_some() {
            return "Up / Down  Move       Enter / A  Select       Esc / B  Cancel";
        }
        if self.feedback == Feedback::SaveFailed {
            return "Cannot save options. Only this session changed. Adapter unchanged.";
        }
        if self.draft.adapter != settings.adapter {
            return "Adapter change pending. Select Apply, then restart the game.";
        }
        if self.draft != *settings {
            return "Unsaved changes. Select Apply to save or Back to discard.";
        }
        if settings.adapter != adapters.startup {
            return "Options saved. Restart the game to use the selected adapter.";
        }
        match self.feedback {
            Feedback::Fallback => {
                "Saved adapter unavailable. The game selected an adapter automatically."
            }
            Feedback::Saved => "Options saved.",
            _ => "Up / Down  Move     Left / Right  Change     Enter / A  Select     Esc / B  Back",
        }
    }
}

fn footer_style(target: Target, focused: bool) -> (Color, Color) {
    let fill = if focused || target == Target::Apply {
        COL_CRIMSON
    } else {
        COL_NAVY_SOLID
    };
    let border = if focused {
        COL_GOLD
    } else {
        COL_CREAM.with_alpha(0.35)
    };
    (fill, border)
}

pub(super) fn update_fps(
    time: Option<Res<Time<Real>>>,
    settings: Res<VideoSettings>,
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
        set_text(label, &format!("{fps:.0} FPS"));
        set_display(node, Display::Flex);
        *sample = (0, 0.0);
    }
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
