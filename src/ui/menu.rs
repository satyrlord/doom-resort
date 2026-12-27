//! Main Menu, High Scores Panel, and Pause Menu with full Xbox Controller,
//! Keyboard, and Mouse navigation.

use bevy::app::AppExit;
use bevy::prelude::*;

use crate::audio::foley::SfxKind;
use crate::audio::AudioEngine;
use crate::input::PlayerInput;
use crate::state::{
    fmt_commas, fmt_lei, fmt_time, AppState, FinishRunEvent, GameMode, GameSession, HighScoreStore,
    StartRunEvent,
};
use crate::ui::{
    COL_CREAM, COL_CRIMSON, COL_CRIMSON_HOVER, COL_GOLD, COL_MUTED, COL_NAVY, COL_NAVY_SOLID,
    COL_SNOW, COL_TEAL,
};

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct HighScoresPanel;

#[derive(Component)]
pub struct PauseRoot;

#[derive(Component)]
pub struct MenuBtn {
    pub index: usize,
    pub action: MenuAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    StartTour,
    StartEndless,
    ToggleScores,
    Quit,
}

// Declaration order is the keyboard and controller focus order.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAction {
    Resume,
    SwitchSource,
    MusicVolDown,
    ToggleMusic,
    MusicVolUp,
    SfxVolDown,
    ToggleSound,
    SfxVolUp,
    FinishReport,
    Restart,
    MainMenu,
}

#[derive(Component)]
pub struct PauseMusicLabel;

#[derive(Component)]
pub struct ScoresListContainer;

#[derive(Resource, Default)]
pub struct MenuNav {
    pub main_index: usize,
    pub pause_index: usize,
    pub showing_scores: bool,
}

fn spawn_styled_button(parent: &mut ChildBuilder, label: &str, min_w: f32, marker: impl Component) {
    parent
        .spawn((
            Button,
            Node {
                min_width: Val::Px(min_w),
                height: Val::Px(46.0),
                padding: UiRect::horizontal(Val::Px(22.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(4.0)),
            BorderColor(COL_CREAM.with_alpha(0.35)),
            BackgroundColor(COL_NAVY_SOLID),
            marker,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(COL_SNOW),
            ));
        });
}

pub fn spawn_menu_ui(mut commands: Commands) {
    commands.insert_resource(MenuNav::default());

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(28.0)),
                ..default()
            },
            GlobalZIndex(10),
            MenuRoot,
        ))
        .with_children(|root| {
            // Top Retro Poster Title Banner
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(44.0), Val::Px(22.0)),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor(COL_GOLD),
                BorderRadius::all(Val::Px(6.0)),
                BackgroundColor(COL_NAVY),
            ))
            .with_children(|banner| {
                banner.spawn((
                    Node {
                        width: Val::Px(380.0),
                        height: Val::Px(6.0),
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(COL_CRIMSON),
                ));
                banner.spawn((
                    Text::new("DOOM RESORT"),
                    TextFont {
                        font_size: 62.0,
                        ..default()
                    },
                    TextColor(COL_CREAM),
                ));
                banner.spawn((
                    Text::new("STATIUNEA PISCU ROSU '84"),
                    TextFont {
                        font_size: 23.0,
                        ..default()
                    },
                    TextColor(COL_GOLD),
                ));
                banner.spawn((
                    Text::new("Flatten the resort. Zero traps. Maximum Balkan brass."),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(COL_MUTED),
                    Node {
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                ));
            });

            // Center High Scores toggleable drawer
            root.spawn((
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    width: Val::Px(620.0),
                    padding: UiRect::all(Val::Px(20.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                BorderColor(COL_GOLD),
                BorderRadius::all(Val::Px(6.0)),
                BackgroundColor(COL_NAVY),
                HighScoresPanel,
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("TOP 10 -- PROCESE-VERBALE DE DAUNE"),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(COL_GOLD),
                ));
                panel.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    ScoresListContainer,
                ));
            });

            // Bottom Action Stack + Controller Hint Strip
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|bottom| {
                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(14.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_styled_button(
                            row,
                            "START RESORT TOUR (5 MIN)",
                            260.0,
                            MenuBtn {
                                index: 0,
                                action: MenuAction::StartTour,
                            },
                        );
                        spawn_styled_button(
                            row,
                            "ENDLESS CARNIVAL",
                            200.0,
                            MenuBtn {
                                index: 1,
                                action: MenuAction::StartEndless,
                            },
                        );
                        spawn_styled_button(
                            row,
                            "HIGH SCORES",
                            155.0,
                            MenuBtn {
                                index: 2,
                                action: MenuAction::ToggleScores,
                            },
                        );
                        spawn_styled_button(
                            row,
                            "QUIT",
                            100.0,
                            MenuBtn {
                                index: 3,
                                action: MenuAction::Quit,
                            },
                        );
                    });

                bottom
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor(COL_CREAM.with_alpha(0.25)),
                        BorderRadius::all(Val::Px(4.0)),
                        BackgroundColor(COL_NAVY),
                    ))
                    .with_children(|hint| {
                        hint.spawn((
                            Text::new("LS / A-D Steer  |  LT / S Brake & Carve  |  RT / W Ram (+1 Tier)  |  A / Space Hop & Slam  |  B / Shift Scoop-Drift  |  M Music"),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(COL_CREAM),
                        ));
                    });
            });
        });

    // Pause Overlay
    commands
        .spawn((
            Node {
                display: Display::None,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.68)),
            GlobalZIndex(25),
            PauseRoot,
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(460.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        padding: UiRect::all(Val::Px(26.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BorderColor(COL_GOLD),
                    BorderRadius::all(Val::Px(6.0)),
                    BackgroundColor(COL_NAVY_SOLID),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new("PAUSED"),
                        TextFont {
                            font_size: 38.0,
                            ..default()
                        },
                        TextColor(COL_GOLD),
                    ));
                    card.spawn((
                        Text::new("Music: Resort Soundtrack"),
                        TextFont {
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(COL_TEAL),
                        PauseMusicLabel,
                    ));
                    use PauseAction::*;
                    spawn_styled_button(card, "RESUME", 340.0, Resume);
                    spawn_styled_button(card, "SWITCH MUSIC SOURCE", 340.0, SwitchSource);

                    for (down, toggle, up) in [
                        (MusicVolDown, ToggleMusic, MusicVolUp),
                        (SfxVolDown, ToggleSound, SfxVolUp),
                    ] {
                        card.spawn(Node {
                            width: Val::Px(340.0),
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_styled_button(row, "-", 60.0, down);
                            spawn_styled_button(row, "", 204.0, toggle);
                            spawn_styled_button(row, "+", 60.0, up);
                        });
                    }

                    spawn_styled_button(card, "FINISH & PRINT REPORT", 340.0, FinishReport);
                    spawn_styled_button(card, "RESTART RUN", 340.0, Restart);
                    spawn_styled_button(card, "MAIN MENU", 340.0, MainMenu);
                });
        });
}

pub fn update_menu_visibility(
    state: Res<State<AppState>>,
    nav: Res<MenuNav>,
    mut menu_q: Query<&mut Node, With<MenuRoot>>,
    mut scores_q: Query<&mut Node, (With<HighScoresPanel>, Without<MenuRoot>)>,
    mut pause_q: Query<&mut Node, (With<PauseRoot>, Without<MenuRoot>, Without<HighScoresPanel>)>,
) {
    if let Ok(mut n) = menu_q.get_single_mut() {
        n.display = if *state.get() == AppState::Menu {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = scores_q.get_single_mut() {
        n.display = if *state.get() == AppState::Menu && nav.showing_scores {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = pause_q.get_single_mut() {
        n.display = if *state.get() == AppState::Paused {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn refresh_highscores_list(
    mut commands: Commands,
    store: Res<HighScoreStore>,
    container_q: Query<Entity, With<ScoresListContainer>>,
    children_q: Query<&Children>,
) {
    if !store.is_changed() {
        return;
    }
    let Ok(container) = container_q.get_single() else {
        return;
    };
    if let Ok(children) = children_q.get(container) {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }
    commands.entity(container).with_children(|p| {
        if store.entries.is_empty() {
            p.spawn((
                Text::new("No damage protocols filed yet. Go flatten something!"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(COL_MUTED),
            ));
            return;
        }
        for (i, e) in store.entries.iter().enumerate() {
            let line = format!(
                "#{:<2}  {}  |  {} pts  |  {}  |  {} guests  |  {}",
                i + 1,
                e.mode.label(),
                fmt_commas(e.score),
                fmt_lei(e.total_lei),
                e.bystanders,
                fmt_time(e.elapsed_secs as f32),
            );
            p.spawn((
                Text::new(line),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(if i == 0 { COL_GOLD } else { COL_CREAM }),
            ));
        }
    });
}

pub fn handle_menu_input(
    state: Res<State<AppState>>,
    next_state: Res<NextState<AppState>>,
    input: Res<PlayerInput>,
    mut nav: ResMut<MenuNav>,
    audio: Res<AudioEngine>,
    mut start_w: EventWriter<StartRunEvent>,
    mut exit_w: EventWriter<AppExit>,
    mut all_btns: Query<(&MenuBtn, &mut BackgroundColor, &mut BorderColor)>,
    mouse_q: Query<(&Interaction, &MenuBtn), Changed<Interaction>>,
) {
    if *state.get() != AppState::Menu || matches!(*next_state, NextState::Pending(_)) {
        return;
    }

    let prev = input.menu_left || input.menu_up;
    let next = input.menu_right || input.menu_down;
    if prev && !next {
        nav.main_index = if nav.main_index == 0 {
            3
        } else {
            nav.main_index - 1
        };
        audio.play_sfx(SfxKind::UiClick);
    } else if next && !prev {
        nav.main_index = (nav.main_index + 1) % 4;
        audio.play_sfx(SfxKind::UiClick);
    }
    if input.menu_back && nav.showing_scores {
        nav.showing_scores = false;
        audio.play_sfx(SfxKind::UiClick);
    }

    let mut triggered: Option<MenuAction> = None;
    if input.menu_confirm {
        triggered = Some(match nav.main_index {
            0 => MenuAction::StartTour,
            1 => MenuAction::StartEndless,
            2 => MenuAction::ToggleScores,
            _ => MenuAction::Quit,
        });
    }
    for (inter, btn) in &mouse_q {
        match *inter {
            Interaction::Hovered => nav.main_index = btn.index,
            Interaction::Pressed => {
                nav.main_index = btn.index;
                triggered = Some(btn.action);
            }
            Interaction::None => {}
        }
    }

    for (b, mut bg, mut border) in &mut all_btns {
        if b.index == nav.main_index {
            bg.0 = if b.index == 0 {
                COL_CRIMSON_HOVER
            } else {
                COL_CRIMSON
            };
            border.0 = COL_GOLD;
        } else {
            bg.0 = if b.index == 0 {
                COL_CRIMSON.with_alpha(0.92)
            } else {
                COL_NAVY_SOLID
            };
            border.0 = COL_CREAM.with_alpha(0.32);
        }
    }

    if let Some(action) = triggered {
        execute_menu_action(action, &mut nav, &audio, &mut start_w, &mut exit_w);
    }
}

fn execute_menu_action(
    action: MenuAction,
    nav: &mut MenuNav,
    audio: &AudioEngine,
    start_w: &mut EventWriter<StartRunEvent>,
    exit_w: &mut EventWriter<AppExit>,
) {
    audio.play_sfx(SfxKind::UiClick);
    match action {
        MenuAction::StartTour => {
            nav.showing_scores = false;
            start_w.send(StartRunEvent {
                mode: GameMode::ResortTour,
            });
        }
        MenuAction::StartEndless => {
            nav.showing_scores = false;
            start_w.send(StartRunEvent {
                mode: GameMode::EndlessCarnival,
            });
        }
        MenuAction::ToggleScores => {
            nav.showing_scores = !nav.showing_scores;
        }
        MenuAction::Quit => {
            exit_w.send(AppExit::Success);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_pause_and_music_hotkeys(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    input: Res<PlayerInput>,
    mut session: ResMut<GameSession>,
    mut audio: ResMut<AudioEngine>,
    mut nav: ResMut<MenuNav>,
    mut start_w: EventWriter<StartRunEvent>,
    mut finish_w: EventWriter<FinishRunEvent>,
    mut pause_btns: Query<(
        &Children,
        &PauseAction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mouse_q: Query<(&Interaction, &PauseAction), Changed<Interaction>>,
    mut label_q: Query<&mut Text, With<PauseMusicLabel>>,
    mut button_labels: Query<&mut Text, Without<PauseMusicLabel>>,
) {
    if input.music_toggle_pressed {
        audio.toggle_music_mode(&mut session);
    }

    if matches!(*state.get(), AppState::Menu | AppState::Paused) {
        let mut clear_toast = false;
        if let Some((_, ref mut rem)) = session.status_toast {
            *rem -= time.delta_secs();
            if *rem <= 0.0 {
                clear_toast = true;
            }
        }
        if clear_toast {
            session.status_toast = None;
        }
    }

    if matches!(*next_state, NextState::Pending(_)) {
        return;
    }

    if input.pause_pressed {
        match *state.get() {
            AppState::Playing => {
                nav.pause_index = 0;
                next_state.set(AppState::Paused);
                audio.play_sfx(SfxKind::UiClick);
                return;
            }
            AppState::Paused => {
                next_state.set(AppState::Playing);
                audio.play_sfx(SfxKind::UiClick);
                return;
            }
            _ => {}
        }
    }

    if *state.get() != AppState::Paused {
        return;
    }

    let count = PauseAction::MainMenu as usize + 1;
    let prev = input.menu_up || input.menu_left;
    let next = input.menu_down || input.menu_right;
    if prev && !next {
        nav.pause_index = (nav.pause_index + count - 1) % count;
        audio.play_sfx(SfxKind::UiClick);
    } else if next && !prev {
        nav.pause_index = (nav.pause_index + 1) % count;
        audio.play_sfx(SfxKind::UiClick);
    }
    if input.menu_back {
        next_state.set(AppState::Playing);
        audio.play_sfx(SfxKind::UiClick);
        return;
    }

    let mut triggered: Option<PauseAction> = None;
    if input.menu_confirm {
        triggered = pause_btns
            .iter()
            .find(|(_, b, _, _)| **b as usize == nav.pause_index)
            .map(|(_, b, _, _)| *b);
    }
    for (inter, btn) in &mouse_q {
        match *inter {
            Interaction::Hovered => nav.pause_index = *btn as usize,
            Interaction::Pressed => {
                nav.pause_index = *btn as usize;
                triggered = Some(*btn);
            }
            Interaction::None => {}
        }
    }

    if let Some(action) = triggered {
        if action != PauseAction::ToggleSound {
            audio.play_sfx(SfxKind::UiClick);
        }
        match action {
            PauseAction::Resume => next_state.set(AppState::Playing),
            PauseAction::SwitchSource => audio.toggle_music_mode(&mut session),
            PauseAction::ToggleMusic => session.music_enabled = !session.music_enabled,
            PauseAction::ToggleSound => session.sound_enabled = !session.sound_enabled,
            PauseAction::MusicVolDown => {
                session.music_volume = (session.music_volume - 0.1).clamp(0.0, 1.0)
            }
            PauseAction::MusicVolUp => {
                session.music_volume = (session.music_volume + 0.1).clamp(0.0, 1.0)
            }
            PauseAction::SfxVolDown => {
                session.sfx_volume = (session.sfx_volume - 0.1).clamp(0.0, 1.0)
            }
            PauseAction::SfxVolUp => {
                session.sfx_volume = (session.sfx_volume + 0.1).clamp(0.0, 1.0)
            }
            PauseAction::FinishReport => {
                finish_w.send(FinishRunEvent);
            }
            PauseAction::Restart => {
                start_w.send(StartRunEvent { mode: session.mode });
            }
            PauseAction::MainMenu => {
                next_state.set(AppState::Menu);
            }
        }
    }

    if let Ok(mut label) = label_q.get_single_mut() {
        label.0 = if let Some((ref msg, _)) = session.status_toast {
            msg.clone()
        } else {
            format!("Source: {}", audio.current_music_label(session.music_mode))
        };
    }
    for (children, action, mut bg, mut border) in &mut pause_btns {
        let focused = *action as usize == nav.pause_index;
        bg.0 = if focused { COL_CRIMSON } else { COL_NAVY };
        border.0 = if focused {
            COL_GOLD
        } else {
            COL_CREAM.with_alpha(0.32)
        };
        let (name, enabled, volume) = match action {
            PauseAction::ToggleMusic => ("MUSIC", session.music_enabled, session.music_volume),
            PauseAction::ToggleSound => ("SOUND", session.sound_enabled, session.sfx_volume),
            _ => continue,
        };
        if let Ok(mut label) = button_labels.get_mut(children[0]) {
            let status = if enabled { "ON" } else { "OFF" };
            label.0 = format!("{name} {status}  {:.0}%", volume * 100.0);
        }
    }
}
