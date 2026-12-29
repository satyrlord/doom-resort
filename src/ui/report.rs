//! End-of-run damage report and local records.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::format::{fmt_commas, fmt_lei, fmt_time, mode_label, stamp_label};
use super::{
    COL_GREY, COL_INK, COL_PAPER, COL_RED, COL_SCRIM, MouseChanges, button_action, move_focus,
    set_display,
    type_face::{BODY, SMALL, slab, slogan, text},
    widgets::{band, notice, paint_focus, spawn_row_button},
};
use crate::audio::AudioAction;
use crate::input::MenuInput;
use doom_resort::scores::{HighScoreEntry, HighScoreStore};
use doom_resort::state::{AppState, GameSession, RunCommand, RunStats};

#[derive(Component)]
pub struct ReportRoot;

#[derive(Component)]
pub struct ReportContentBox;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportAction {
    RollAgain,
    NextMap,
    MainMenu,
}

#[derive(Resource, Default)]
pub struct ReportNav {
    pub index: usize,
    /// Seconds since the report opened.
    pub open_secs: f32,
}

/// Ignore a late hop or slam press, which shares its button with confirm.
const CONFIRM_DELAY_SECS: f32 = 0.6;

pub fn spawn_report_ui(mut commands: Commands) {
    commands.insert_resource(ReportNav::default());

    commands
        .spawn((
            Node {
                display: Display::None,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(COL_SCRIM),
            GlobalZIndex(20),
            ReportRoot,
        ))
        .with_children(|overlay| {
            overlay
                .spawn(notice(Node {
                    width: Val::Px(940.0),
                    ..default()
                }))
                .with_children(|paper| {
                    paper
                        .spawn(band(
                            COL_RED,
                            Node {
                                justify_content: JustifyContent::SpaceBetween,
                                padding: UiRect::axes(Val::Px(24.0), Val::Px(8.0)),
                                ..default()
                            },
                        ))
                        .with_children(|head| {
                            head.spawn((
                                Text::new("PROCES-VERBAL DE DAUNE"),
                                slab(34.0),
                                TextColor(COL_PAPER),
                            ));
                            head.spawn((
                                Text::new("NR. 113-1984"),
                                slogan(30.0),
                                TextColor(COL_PAPER),
                            ));
                        });

                    paper.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(14.0)),
                            row_gap: Val::Px(12.0),
                            ..default()
                        },
                        ReportContentBox,
                    ));

                    paper
                        .spawn(Node {
                            column_gap: Val::Px(12.0),
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(0.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_row_button(row, "ROLL AGAIN", 24.0, ReportAction::RollAgain);
                            spawn_row_button(row, "NEXT MAP", 24.0, ReportAction::NextMap);
                            spawn_row_button(row, "MAIN MENU", 24.0, ReportAction::MainMenu);
                        });
                    // The issuer line at the foot of each official print.
                    paper.spawn((
                        Text::new("Comitetul de Stat pentru Turism, Stațiunea Piscu Roșu"),
                        text(SMALL),
                        TextColor(COL_GREY),
                        Node {
                            margin: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                            ..default()
                        },
                    ));
                });
        });
}

pub fn populate_report_on_enter(
    mut commands: Commands,
    stats: Res<RunStats>,
    session: Res<GameSession>,
    store: Res<HighScoreStore>,
    box_q: Query<Entity, With<ReportContentBox>>,
) {
    let Ok(container) = box_q.get_single() else {
        return;
    };
    commands.entity(container).despawn_descendants();

    commands.entity(container).with_children(|p| {
        p.spawn(Node {
            column_gap: Val::Px(36.0),
            ..default()
        })
        .with_children(|body| {
            body.spawn(column(Val::Px(330.0)))
                .with_children(|left| spawn_run_figures(left, &stats, session.mode.route().name));
            body.spawn(column(Val::Auto))
                .with_children(|right| spawn_damage(right, &stats));
        });
        spawn_local_records(p, &store);
    });
}

fn column(width: Val) -> Node {
    Node {
        width,
        flex_grow: if width == Val::Auto { 1.0 } else { 0.0 },
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(4.0),
        ..default()
    }
}

/// A label at the left edge and its value at the right edge.
fn spawn_entry(
    parent: &mut ChildBuilder,
    label: impl Into<String>,
    value: String,
    font: TextFont,
    ink: Color,
) {
    parent
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((Text::new(label), text(BODY), TextColor(COL_INK)));
            row.spawn((Text::new(value), font, TextColor(ink)));
        });
}

fn spawn_run_figures(p: &mut ChildBuilder, stats: &RunStats, map: &str) {
    let hits = if stats.max_combo == 1 { "hit" } else { "hits" };
    for (label, value) in [
        ("Map", format!("{}  /  {:.0} m", map, stats.distance_m)),
        ("Score", fmt_commas(stats.score)),
        ("Guests tumbled", stats.bystanders_tumbled.to_string()),
        ("Hats knocked off", stats.hats_knocked_off.to_string()),
        ("Best combo", format!("{} {hits}", stats.max_combo)),
        ("Largest diameter", format!("{:.1} m", stats.max_diameter_m)),
        ("Time", fmt_time(stats.elapsed_secs)),
    ] {
        spawn_entry(p, label, value, slogan(24.0), COL_INK);
    }
    p.spawn((
        Node {
            align_self: AlignSelf::Center,
            padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(3.0)),
            margin: UiRect::top(Val::Px(14.0)),
            ..default()
        },
        BorderColor(COL_RED),
        // A clerk applies the stamp by hand.
        Transform::from_rotation(Quat::from_rotation_z(0.05)),
    ))
    .with_child((
        Text::new(stamp_label(stats.total_lei)),
        slab(22.0),
        TextColor(COL_RED),
    ));
}

fn spawn_damage(p: &mut ChildBuilder, stats: &RunStats) {
    let items = report_items(stats);
    for &(name, count, lei) in &items {
        spawn_entry(
            p,
            format!("{count} × {name}"),
            fmt_lei(lei),
            text(BODY),
            COL_INK,
        );
    }
    if items.is_empty() {
        p.spawn((
            Text::new("No property damaged."),
            text(BODY),
            TextColor(COL_INK),
        ));
    }
    spawn_rule(p);
    spawn_entry(
        p,
        "Total damage",
        fmt_lei(stats.total_lei),
        slogan(42.0),
        COL_RED,
    );
}

fn spawn_rule(parent: &mut ChildBuilder) {
    parent.spawn((
        Node {
            height: Val::Px(2.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(COL_INK),
    ));
}

/// Keep the report to eight lines without dropping damage from the breakdown.
fn report_items(stats: &RunStats) -> Vec<(&'static str, u32, u64)> {
    let mut items: Vec<_> = stats
        .itemized
        .iter()
        .map(|(&name, &(count, lei))| (name, count, lei))
        .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.2));
    if items.len() > 8 {
        let (count, lei) = items
            .drain(7..)
            .fold((0, 0), |(count, lei), (_, c, l)| (count + c, lei + l));
        items.push(("Other damage", count, lei));
    }
    items
}

fn spawn_local_records(p: &mut ChildBuilder, store: &HighScoreStore) {
    if store.entries.is_empty() {
        return;
    }
    p.spawn(column(Val::Percent(100.0))).with_children(|table| {
        spawn_rule(table);
        table.spawn((
            Text::new(if store.save_failed {
                "Cannot save the score file. These records end with the game."
            } else {
                "Records"
            }),
            slogan(22.0),
            TextColor(COL_INK),
        ));
        for (i, entry) in store.entries.iter().take(5).enumerate() {
            let current = store.last_inserted_index == Some(i);
            spawn_record_row(table, i + 1, entry, current);
        }
    });
}

fn spawn_record_row(table: &mut ChildBuilder, place: usize, entry: &HighScoreEntry, current: bool) {
    let (ink, fill, note) = if current {
        (COL_PAPER, COL_RED, "This run")
    } else {
        (COL_INK, COL_PAPER, "")
    };
    table
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(fill),
        ))
        .with_children(|row| {
            for (value, width) in [
                (format!("{place}."), 5.0),
                (format!("{} pts", fmt_commas(entry.score)), 25.0),
                (fmt_lei(entry.total_lei), 30.0),
                (mode_label(entry.mode).into(), 25.0),
                (note.into(), 15.0),
            ] {
                row.spawn((
                    Text::new(value),
                    text(SMALL),
                    TextColor(ink),
                    Node {
                        width: Val::Percent(width),
                        ..default()
                    },
                ));
            }
        });
}

#[derive(SystemParam)]
pub struct ReportUi<'w, 's> {
    root: Query<'w, 's, &'static mut Node, With<ReportRoot>>,
    buttons: Query<'w, 's, (&'static ReportAction, &'static mut BackgroundColor)>,
    mouse: MouseChanges<'w, 's, ReportAction>,
    nav: ResMut<'w, ReportNav>,
    audio: EventWriter<'w, AudioAction>,
}

pub fn update_report_ui(
    time: Res<Time>,
    state: Res<State<AppState>>,
    input: Res<MenuInput>,
    mut commands: EventWriter<RunCommand>,
    mut ui: ReportUi,
) {
    let show = *state.get() == AppState::Report;
    if let Ok(mut n) = ui.root.get_single_mut() {
        set_display(&mut n, if show { Display::Flex } else { Display::None });
    }
    if !show {
        if state.is_changed() {
            *ui.nav = ReportNav::default();
        }
        return;
    }
    ui.nav.open_secs += time.delta_secs();
    if let Some(action) = ui.handle_input(&input) {
        ui.audio.send(AudioAction::Click);
        commands.send(match action {
            ReportAction::RollAgain => RunCommand::Restart,
            ReportAction::NextMap => RunCommand::NextMap,
            ReportAction::MainMenu => RunCommand::MainMenu,
        });
    }
}

impl ReportUi<'_, '_> {
    fn handle_input(&mut self, input: &MenuInput) -> Option<ReportAction> {
        move_focus(
            input,
            &mut self.nav.index,
            ReportAction::MainMenu as usize + 1,
            &mut self.audio,
        );
        let confirm = input.menu_confirm && self.nav.open_secs > CONFIRM_DELAY_SECS;
        let triggered = button_action(
            &mut self.nav.index,
            confirm,
            self.buttons.iter().map(|(btn, _)| btn),
            &self.mouse,
            |action| action as usize,
        );
        for (action, mut background) in &mut self.buttons {
            paint_focus(&mut background, *action as usize == self.nav.index);
        }
        triggered
    }
}

#[cfg(test)]
#[test]
fn report_rows_reconcile_to_the_total_for_long_runs() {
    let mut stats = RunStats::default();
    for (i, label) in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
        .into_iter()
        .enumerate()
    {
        stats.record_property(label, i as u64 + 1, 1);
    }
    let items = report_items(&stats);
    assert_eq!(items.len(), 8);
    assert_eq!(items[0], ("j", 1, 10));
    assert_eq!(items[7], ("Other damage", 3, 6));
    assert_eq!(items.iter().map(|row| row.2).sum::<u64>(), stats.total_lei);
}
