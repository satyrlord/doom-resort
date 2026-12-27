//! Main menu, high scores, Pause, and music shortcuts.

use bevy::{app::AppExit, ecs::system::SystemParam, prelude::*};

use super::{
    ButtonStyle, COL_CREAM, COL_CRIMSON, COL_CRIMSON_HOVER, COL_GOLD, COL_MUTED, COL_NAVY,
    COL_NAVY_SOLID, COL_SNOW, COL_TEAL, MouseChanges, button_action, move_focus,
};
use crate::audio::{AudioEngine, foley::SfxKind};
use crate::input::PlayerInput;
use crate::state::{
    AppState, FinishRunEvent, GameMode, GameSession, HighScoreStore, StartRunEvent, fmt_commas,
    fmt_time,
};

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct HighScoresPanel;

#[derive(Component)]
pub struct PauseRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    StartTour,
    StartEndless,
    ToggleScores,
    Quit,
}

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
pub struct MenuToastLabel;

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

pub fn spawn_menu_ui(mut commands: Commands, session: Res<GameSession>) {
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

            root.spawn((
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    width: Val::Px(700.0),
                    max_width: Val::Percent(100.0),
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
                        display: Display::Grid,
                        grid_template_columns: RepeatedGridTrack::auto(6),
                        column_gap: Val::Px(14.0),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    ScoresListContainer,
                ));
            });

            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|bottom| {
                bottom.spawn((
                    Node {
                        display: Display::None,
                        ..default()
                    },
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(COL_TEAL),
                    MenuToastLabel,
                ));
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
                            MenuAction::StartTour,
                        );
                        spawn_styled_button(
                            row,
                            "ENDLESS CARNIVAL",
                            200.0,
                            MenuAction::StartEndless,
                        );
                        spawn_styled_button(row, "HIGH SCORES", 155.0, MenuAction::ToggleScores);
                        spawn_styled_button(row, "QUIT", 100.0, MenuAction::Quit);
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
                            Text::new(
                                "LS / A-D Steer  |  LT / S Brake & Carve  |  \
                                RT / W Ram (+1 Tier)  |  A / Space Hop & Slam  |  \
                                B / Shift Scoop-Drift  |  M Music",
                            ),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(COL_CREAM),
                        ));
                    });
            });
        });

    spawn_pause_overlay(&mut commands, &session);
}

fn spawn_pause_overlay(commands: &mut Commands, session: &GameSession) {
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
                        Text::new("Source: Resort Soundtrack"),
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
                        let label = toggle.volume_label(session).unwrap_or_default();
                        card.spawn(Node {
                            width: Val::Px(340.0),
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_styled_button(row, "-", 60.0, down);
                            spawn_styled_button(row, &label, 204.0, toggle);
                            spawn_styled_button(row, "+", 60.0, up);
                        });
                    }

                    spawn_styled_button(card, "FINISH & PRINT REPORT", 340.0, FinishReport);
                    spawn_styled_button(card, "RESTART RUN", 340.0, Restart);
                    spawn_styled_button(card, "MAIN MENU", 340.0, MainMenu);
                });
        });
}

type PausePanel = (With<PauseRoot>, Without<MenuRoot>, Without<HighScoresPanel>);

pub fn update_menu_visibility(
    state: Res<State<AppState>>,
    nav: Res<MenuNav>,
    mut menu_q: Query<&mut Node, With<MenuRoot>>,
    mut scores_q: Query<&mut Node, (With<HighScoresPanel>, Without<MenuRoot>)>,
    mut pause_q: Query<&mut Node, PausePanel>,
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
) {
    if !store.is_changed() {
        return;
    }
    let Ok(container) = container_q.get_single() else {
        return;
    };
    commands.entity(container).despawn_descendants();
    commands.entity(container).with_children(|p| {
        if store.entries.is_empty() {
            p.spawn((
                Node {
                    grid_column: GridPlacement::span(6),
                    ..default()
                },
                Text::new("No damage protocols filed yet. Go flatten something!"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(COL_MUTED),
            ));
            return;
        }
        spawn_score_row(
            p,
            ["#", "MODE", "SCORE (PTS)", "DAMAGE (LEI)", "GUESTS", "TIME"],
            COL_MUTED,
        );
        for (i, entry) in store.entries.iter().enumerate() {
            spawn_score_row(
                p,
                [
                    &(i + 1).to_string(),
                    entry.mode.label(),
                    &fmt_commas(entry.score),
                    &fmt_commas(entry.total_lei),
                    &entry.bystanders.to_string(),
                    &fmt_time(entry.elapsed_secs as f32),
                ],
                if i == 0 { COL_GOLD } else { COL_CREAM },
            );
        }
    });
}

fn spawn_score_row(parent: &mut ChildBuilder, cells: [&str; 6], color: Color) {
    for (column, text) in cells.into_iter().enumerate() {
        parent.spawn((
            Node {
                justify_self: if column < 2 {
                    JustifySelf::Start
                } else {
                    JustifySelf::End
                },
                ..default()
            },
            Text::new(text),
            TextFont {
                font_size: 15.0,
                ..default()
            },
            TextColor(color),
        ));
    }
}

#[derive(SystemParam)]
pub struct MainMenu<'w, 's> {
    buttons: Query<'w, 's, ButtonStyle<MenuAction>>,
    mouse: MouseChanges<'w, 's, MenuAction>,
    nav: ResMut<'w, MenuNav>,
}

pub fn handle_menu_input(
    state: Res<State<AppState>>,
    next_state: Res<NextState<AppState>>,
    input: Res<PlayerInput>,
    menu: MainMenu,
    audio: Res<AudioEngine>,
    mut start_w: EventWriter<StartRunEvent>,
    mut exit_w: EventWriter<AppExit>,
) {
    if *state.get() != AppState::Menu || matches!(*next_state, NextState::Pending(_)) {
        return;
    }
    let MainMenu {
        mut buttons,
        mouse,
        mut nav,
    } = menu;
    move_focus(
        &input,
        &mut nav.main_index,
        MenuAction::Quit as usize + 1,
        &audio,
    );
    if input.menu_back && nav.showing_scores {
        nav.showing_scores = false;
        audio.play_sfx(SfxKind::UiClick);
        highlight_main_button(&mut buttons, nav.main_index);
        return;
    }

    let triggered = button_action(
        &mut nav.main_index,
        input.menu_confirm,
        buttons.iter().map(|(btn, _, _)| btn),
        &mouse,
        |action| action as usize,
    );
    highlight_main_button(&mut buttons, nav.main_index);
    if let Some(action) = triggered {
        execute_menu_action(action, &mut nav, &audio, &mut start_w, &mut exit_w);
    }
}

fn highlight_main_button(buttons: &mut Query<ButtonStyle<MenuAction>>, index: usize) {
    for (b, mut bg, mut border) in buttons {
        if *b as usize == index {
            bg.0 = if *b == MenuAction::StartTour {
                COL_CRIMSON_HOVER
            } else {
                COL_CRIMSON
            };
            border.0 = COL_GOLD;
        } else {
            bg.0 = if *b == MenuAction::StartTour {
                COL_CRIMSON.with_alpha(0.92)
            } else {
                COL_NAVY_SOLID
            };
            border.0 = COL_CREAM.with_alpha(0.32);
        }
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

type PauseButton = (
    &'static Children,
    &'static PauseAction,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

#[derive(SystemParam)]
pub struct PauseMenu<'w, 's> {
    buttons: Query<'w, 's, PauseButton>,
    mouse: MouseChanges<'w, 's, PauseAction>,
    label: Query<'w, 's, &'static mut Text, (With<PauseMusicLabel>, Without<MenuToastLabel>)>,
    button_labels:
        Query<'w, 's, &'static mut Text, (Without<PauseMusicLabel>, Without<MenuToastLabel>)>,
    menu_toast: Query<'w, 's, (&'static mut Node, &'static mut Text), With<MenuToastLabel>>,
    nav: ResMut<'w, MenuNav>,
}

#[derive(SystemParam)]
pub struct PauseControls<'w> {
    next_state: ResMut<'w, NextState<AppState>>,
    session: ResMut<'w, GameSession>,
    audio: ResMut<'w, AudioEngine>,
    start: EventWriter<'w, StartRunEvent>,
    finish: EventWriter<'w, FinishRunEvent>,
}

pub fn handle_pause_and_music_hotkeys(
    time: Res<Time>,
    state: Res<State<AppState>>,
    input: Res<PlayerInput>,
    mut controls: PauseControls,
    mut menu: PauseMenu,
) {
    if input.music_toggle_pressed {
        controls.audio.toggle_music_mode(&mut controls.session);
    }
    let current = *state.get();
    if !matches!(current, AppState::Playing | AppState::FinaleClimax) {
        super::tick_toast(&mut controls.session, time.delta_secs());
    }
    controls.handle_pause_input(current, &input, &mut menu);
    menu.refresh_toast(&controls.session);
    if current == AppState::Paused {
        menu.refresh(&controls.session, &controls.audio);
    }
}

impl PauseControls<'_> {
    fn handle_pause_input(&mut self, state: AppState, input: &PlayerInput, menu: &mut PauseMenu) {
        if matches!(*self.next_state, NextState::Pending(_)) {
            return;
        }
        if input.pause_pressed && self.toggle_pause(state, &mut menu.nav) {
            return;
        }
        if state == AppState::Paused {
            menu.handle_input(input, self);
        }
    }

    fn toggle_pause(&mut self, state: AppState, nav: &mut MenuNav) -> bool {
        match state {
            AppState::Playing => {
                nav.pause_index = 0;
                self.next_state.set(AppState::Paused);
            }
            AppState::Paused => self.next_state.set(AppState::Playing),
            _ => return false,
        }
        self.audio.play_sfx(SfxKind::UiClick);
        true
    }

    fn execute(&mut self, action: PauseAction) {
        if action != PauseAction::ToggleSound {
            self.audio.play_sfx(SfxKind::UiClick);
        }
        match action {
            PauseAction::Resume => self.next_state.set(AppState::Playing),
            PauseAction::FinishReport => {
                self.finish.send(FinishRunEvent);
            }
            PauseAction::Restart => {
                self.start.send(StartRunEvent {
                    mode: self.session.mode,
                });
            }
            PauseAction::MainMenu => self.next_state.set(AppState::Menu),
            _ => self.adjust_audio(action),
        }
    }

    fn adjust_audio(&mut self, action: PauseAction) {
        let session = &mut *self.session;
        match action {
            PauseAction::SwitchSource => self.audio.toggle_music_mode(session),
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
            _ => {}
        }
    }
}

impl PauseMenu<'_, '_> {
    fn handle_input(&mut self, input: &PlayerInput, controls: &mut PauseControls) {
        let count = PauseAction::MainMenu as usize + 1;
        move_focus(input, &mut self.nav.pause_index, count, &controls.audio);
        if input.menu_back {
            controls.execute(PauseAction::Resume);
            return;
        }
        let triggered = button_action(
            &mut self.nav.pause_index,
            input.menu_confirm,
            self.buttons.iter().map(|(_, btn, _, _)| btn),
            &self.mouse,
            |action| action as usize,
        );
        if let Some(action) = triggered {
            controls.execute(action);
        }
    }

    fn refresh_toast(&mut self, session: &GameSession) {
        if let Ok((mut node, mut text)) = self.menu_toast.get_single_mut() {
            if let Some((msg, _)) = &session.status_toast {
                node.display = Display::Flex;
                text.0 = msg.clone();
            } else {
                node.display = Display::None;
                text.0.clear();
            }
        }
    }

    fn refresh(&mut self, session: &GameSession, audio: &AudioEngine) {
        if let Ok(mut label) = self.label.get_single_mut() {
            label.0 = if let Some((msg, _)) = &session.status_toast {
                msg.clone()
            } else {
                format!("Source: {}", audio.current_music_label(session.music_mode))
            };
        }
        for (children, action, mut bg, mut border) in &mut self.buttons {
            let focused = *action as usize == self.nav.pause_index;
            bg.0 = if focused { COL_CRIMSON } else { COL_NAVY };
            border.0 = if focused {
                COL_GOLD
            } else {
                COL_CREAM.with_alpha(0.32)
            };
            let Some(text) = action.volume_label(session) else {
                continue;
            };
            if let Ok(mut label) = self.button_labels.get_mut(children[0]) {
                label.0 = text;
            }
        }
    }
}

impl PauseAction {
    fn volume_label(self, session: &GameSession) -> Option<String> {
        let (name, enabled, volume) = match self {
            PauseAction::ToggleMusic => ("MUSIC", session.music_enabled, session.music_volume),
            PauseAction::ToggleSound => ("SOUND", session.sound_enabled, session.sfx_volume),
            _ => return None,
        };
        let status = if enabled { "ON" } else { "OFF" };
        Some(format!("{name} {status}  {:.0}%", volume * 100.0))
    }
}
