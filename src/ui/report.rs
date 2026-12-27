//! Official 1980s bureaucratic cream-paper State Tourism Damage Protocol
//! ("COMITETUL DE STAT PENTRU TURISM -- PROCES-VERBAL DE DAUNE #1984").

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{
    ButtonStyle, COL_CREAM, COL_CRIMSON, COL_GOLD, COL_INK, COL_NAVY_SOLID, COL_SNOW, MouseChanges,
    button_action, move_focus,
};
use crate::audio::{AudioEngine, foley::SfxKind};
use crate::input::PlayerInput;
use crate::state::{
    AppState, GameMode, GameSession, HighScoreStore, RunStats, StartRunEvent, fmt_commas, fmt_lei,
    fmt_time,
};

#[derive(Component)]
pub struct ReportRoot;

#[derive(Component)]
pub struct ReportContentBox;

#[derive(Component)]
pub struct ReportBtn {
    pub index: usize,
    pub action: ReportAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

fn spawn_report_btn(parent: &mut ChildBuilder, label: &str, marker: ReportBtn) {
    parent
        .spawn((
            Button,
            Node {
                min_width: Val::Px(170.0),
                height: Val::Px(44.0),
                padding: UiRect::horizontal(Val::Px(18.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor(COL_GOLD),
            BorderRadius::all(Val::Px(4.0)),
            BackgroundColor(COL_NAVY_SOLID),
            marker,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(COL_SNOW),
            ));
        });
}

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
                    // Header crimson stripe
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
                            spawn_report_btn(
                                row,
                                "ROLL AGAIN",
                                ReportBtn {
                                    index: 0,
                                    action: ReportAction::RollAgain,
                                },
                            );
                            spawn_report_btn(
                                row,
                                "SWITCH MODE",
                                ReportBtn {
                                    index: 1,
                                    action: ReportAction::SwitchMode,
                                },
                            );
                            spawn_report_btn(
                                row,
                                "MAIN MENU",
                                ReportBtn {
                                    index: 2,
                                    action: ReportAction::MainMenu,
                                },
                            );
                        });
                });
        });
}

pub fn populate_report_on_enter(
    mut commands: Commands,
    stats: Res<RunStats>,
    store: Res<HighScoreStore>,
    box_q: Query<Entity, With<ReportContentBox>>,
    children_q: Query<&Children>,
) {
    let Ok(container) = box_q.get_single() else {
        return;
    };
    if let Ok(children) = children_q.get(container) {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }

    let mut items: Vec<(&String, &(u32, u64))> = stats.itemized.iter().collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.1.1));

    commands.entity(container).with_children(|p| {
        // Bold whimsical official stamp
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
                Text::new(stats.stamp_label()),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(COL_CRIMSON),
            ));
        });

        // Summary metrics line
        p.spawn((
            Text::new(format!(
                "SCORE: {}   |   GUESTS: {}   |   HATS: {}   |   \
                MAX DIAM: {:.1}m   |   PEAK COMBO: x{}   |   TIME: {}",
                fmt_commas(stats.score),
                stats.bystanders_tumbled,
                stats.hats_knocked_off,
                stats.max_diameter_m,
                stats.max_combo,
                fmt_time(stats.elapsed_secs),
            )),
            TextFont {
                font_size: 13.0,
                ..default()
            },
            TextColor(COL_INK),
        ));

        p.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(2.0),
                margin: UiRect::vertical(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(COL_INK.with_alpha(0.35)),
        ));

        // Top 8 itemized destroyed lines
        for &(name, &(count, lei)) in items.iter().take(8) {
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

        p.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(2.0),
                margin: UiRect::vertical(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(COL_INK),
        ));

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

fn spawn_local_records(p: &mut ChildBuilder, store: &HighScoreStore) {
    if !store.entries.is_empty() {
        p.spawn((
            Text::new("TOP 5 LOCAL RECORDS:"),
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
            let mark = if store.last_inserted_index == Some(i) {
                " <-- THIS RUN"
            } else {
                ""
            };
            p.spawn((
                Text::new(format!(
                    "#{}  {} pts  |  {}  |  {}{}",
                    i + 1,
                    fmt_commas(e.score),
                    fmt_lei(e.total_lei),
                    e.mode.label(),
                    mark,
                )),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(if store.last_inserted_index == Some(i) {
                    COL_CRIMSON
                } else {
                    COL_INK
                }),
            ));
        }
    }
}

#[derive(SystemParam)]
pub struct ReportUi<'w, 's> {
    root: Query<'w, 's, &'static mut Node, With<ReportRoot>>,
    buttons: Query<'w, 's, ButtonStyle<ReportBtn>>,
    mouse: MouseChanges<'w, 's, ReportBtn>,
    nav: ResMut<'w, ReportNav>,
    audio: Res<'w, AudioEngine>,
}

pub fn update_report_ui(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    input: Res<PlayerInput>,
    session: Res<GameSession>,
    mut start_w: EventWriter<StartRunEvent>,
    mut ui: ReportUi,
) {
    let show = *state.get() == AppState::Report;
    if let Ok(mut n) = ui.root.get_single_mut() {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        *ui.nav = ReportNav::default();
        return;
    }
    ui.nav.open_secs += time.delta_secs();
    if matches!(*next_state, NextState::Pending(_)) {
        return;
    }

    if let Some(action) = ui.handle_input(&input) {
        ui.audio.play_sfx(SfxKind::UiClick);
        activate(action, session.mode, &mut next_state, &mut start_w);
    }
}

impl ReportUi<'_, '_> {
    fn handle_input(&mut self, input: &PlayerInput) -> Option<ReportAction> {
        move_focus(input, &mut self.nav.index, 3, &self.audio);
        let confirm = input.menu_confirm && self.nav.open_secs > CONFIRM_DELAY_SECS;
        let triggered = button_action(
            &mut self.nav.index,
            confirm,
            self.buttons.iter().map(|(btn, _, _)| btn),
            &self.mouse,
            |btn| (btn.index, btn.action),
        );
        for (b, mut bg, mut border) in &mut self.buttons {
            if b.index == self.nav.index {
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

fn activate(
    action: ReportAction,
    mode: GameMode,
    next_state: &mut NextState<AppState>,
    start_w: &mut EventWriter<StartRunEvent>,
) {
    match action {
        ReportAction::RollAgain => {
            start_w.send(StartRunEvent { mode });
        }
        ReportAction::SwitchMode => {
            let mode = match mode {
                GameMode::ResortTour => GameMode::EndlessCarnival,
                GameMode::EndlessCarnival => GameMode::ResortTour,
            };
            start_w.send(StartRunEvent { mode });
        }
        ReportAction::MainMenu => next_state.set(AppState::Menu),
    }
}
