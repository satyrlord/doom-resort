//! End-of-run damage report and local records.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::format::{fmt_commas, fmt_lei, fmt_time, mode_label, stamp_label};
use super::{
    ButtonStyle, COL_CREAM, COL_CRIMSON, COL_GOLD, COL_INK, COL_NAVY_SOLID, MouseChanges,
    button_action, move_focus,
};
use super::{set_display, widgets::spawn_report_button};
use crate::audio::AudioAction;
use crate::input::MenuInput;
use doom_resort::scores::HighScoreStore;
use doom_resort::state::{AppState, RunCommand, RunStats};

#[derive(Component)]
pub struct ReportRoot;

#[derive(Component)]
pub struct ReportContentBox;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportAction {
    RollAgain,
    SwitchMode,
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
            BackgroundColor(Color::srgba(0.05, 0.08, 0.16, 0.72)),
            GlobalZIndex(20),
            ReportRoot,
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(680.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        padding: UiRect::all(Val::Px(26.0)),
                        border: UiRect::all(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor(COL_CRIMSON),
                    BorderRadius::all(Val::Px(4.0)),
                    BackgroundColor(COL_CREAM),
                ))
                .with_children(|paper| {
                    paper
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(COL_CRIMSON),
                        ))
                        .with_children(|h| {
                            h.spawn((
                                Text::new("COMITETUL DE STAT PENTRU TURISM -- DAUNE #1984"),
                                TextFont {
                                    font_size: 20.0,
                                    ..default()
                                },
                                TextColor(COL_CREAM),
                            ));
                        });

                    paper.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },
                        ReportContentBox,
                    ));

                    paper
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(12.0),
                            margin: UiRect::top(Val::Px(8.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_report_button(row, "ROLL AGAIN", ReportAction::RollAgain);
                            spawn_report_button(row, "SWITCH MODE", ReportAction::SwitchMode);
                            spawn_report_button(row, "MAIN MENU", ReportAction::MainMenu);
                        });
                });
        });
}

pub fn populate_report_on_enter(
    mut commands: Commands,
    stats: Res<RunStats>,
    store: Res<HighScoreStore>,
    box_q: Query<Entity, With<ReportContentBox>>,
) {
    let Ok(container) = box_q.get_single() else {
        return;
    };
    commands.entity(container).despawn_descendants();

    let items = report_items(&stats);

    commands.entity(container).with_children(|p| {
        p.spawn((
            Node {
                padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(3.0)),
                margin: UiRect::vertical(Val::Px(4.0)),
                align_self: AlignSelf::Center,
                ..default()
            },
            BorderColor(COL_CRIMSON),
            BorderRadius::all(Val::Px(4.0)),
        ))
        .with_children(|s| {
            s.spawn((
                Text::new(stamp_label(stats.total_lei)),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(COL_CRIMSON),
            ));
        });

        for line in [
            format!(
                "SCORE: {}   |   GUESTS: {}   |   HATS: {}",
                fmt_commas(stats.score),
                stats.bystanders_tumbled,
                stats.hats_knocked_off,
            ),
            format!(
                "MAX DIAM: {:.1}m   |   BEST COMBO: {} HITS   |   TIME: {}",
                stats.max_diameter_m,
                stats.max_combo,
                fmt_time(stats.elapsed_secs),
            ),
        ] {
            p.spawn((
                Text::new(line),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(COL_INK),
            ));
        }

        spawn_divider(p, 4.0, COL_INK.with_alpha(0.35));

        for &(name, count, lei) in &items {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{count}x  {name}")),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(COL_INK),
                ));
                row.spawn((
                    Text::new(fmt_lei(lei)),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(COL_CRIMSON),
                ));
            });
        }

        if items.is_empty() {
            p.spawn((
                Text::new("No municipal property harmed... somehow."),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(COL_INK),
            ));
        }

        spawn_divider(p, 5.0, COL_INK);

        p.spawn((
            Text::new(format!("GRAND TOTAL: {}", fmt_lei(stats.total_lei))),
            TextFont {
                font_size: 26.0,
                ..default()
            },
            TextColor(COL_CRIMSON),
        ));

        spawn_local_records(p, &store);
    });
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

fn spawn_divider(parent: &mut ChildBuilder, margin: f32, color: Color) {
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(2.0),
            margin: UiRect::vertical(Val::Px(margin)),
            ..default()
        },
        BackgroundColor(color),
    ));
}

fn spawn_local_records(p: &mut ChildBuilder, store: &HighScoreStore) {
    if !store.entries.is_empty() {
        p.spawn((
            Text::new(if store.save_failed {
                "SCORES IN MEMORY ONLY. CANNOT SAVE THE SCORE FILE."
            } else {
                "TOP 5 LOCAL RECORDS:"
            }),
            TextFont {
                font_size: 13.0,
                ..default()
            },
            TextColor(COL_INK.with_alpha(0.75)),
            Node {
                margin: UiRect::top(Val::Px(6.0)),
                ..default()
            },
        ));
        for (i, e) in store.entries.iter().take(5).enumerate() {
            let current = store.last_inserted_index == Some(i);
            let mark = if current { " <-- THIS RUN" } else { "" };
            p.spawn((
                Text::new(format!(
                    "#{}  {} pts  |  {}  |  {}{}",
                    i + 1,
                    fmt_commas(e.score),
                    fmt_lei(e.total_lei),
                    mode_label(e.mode),
                    mark,
                )),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(if current { COL_CRIMSON } else { COL_INK }),
            ));
        }
    }
}

#[derive(SystemParam)]
pub struct ReportUi<'w, 's> {
    root: Query<'w, 's, &'static mut Node, With<ReportRoot>>,
    buttons: Query<'w, 's, ButtonStyle<ReportAction>>,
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
            ReportAction::SwitchMode => RunCommand::SwitchMode,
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
            self.buttons.iter().map(|(btn, _, _)| btn),
            &self.mouse,
            |action| action as usize,
        );
        for (b, mut bg, mut border) in &mut self.buttons {
            if *b as usize == self.nav.index {
                bg.0 = COL_CRIMSON;
                border.0 = COL_GOLD;
            } else {
                bg.0 = COL_NAVY_SOLID;
                border.0 = COL_INK.with_alpha(0.35);
            }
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
