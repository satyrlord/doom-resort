//! Main menu, high scores, Pause, and music shortcuts.

use bevy::{app::AppExit, ecs::system::SystemParam, prelude::*};

use super::format::{fmt_commas, fmt_time, mode_label};
use super::{
    ButtonStyle, COL_CREAM, COL_CRIMSON, COL_CRIMSON_HOVER, COL_GOLD, COL_MUTED, COL_NAVY,
    COL_NAVY_SOLID, COL_TEAL, MouseChanges, button_action, move_focus,
};
use super::{
    set_display, set_text,
    widgets::{spawn_menu_button, spawn_music_toast},
};
use crate::audio::{AudioAction, AudioSettings};
use crate::input::MenuInput;
use doom_resort::scores::HighScoreStore;
use doom_resort::state::{AppState, GameMode, RunCommand};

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
    Options,
    Quit,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAction {
    Resume,
    Options,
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
    pub showing_options: bool,
}

pub fn spawn_menu_ui(mut commands: Commands, session: Res<AudioSettings>) {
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
                spawn_music_toast(bottom);
                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(14.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_menu_button(
                            row,
                            "START RESORT TOUR (5 MIN)",
                            260.0,
                            MenuAction::StartTour,
                        );
                        spawn_menu_button(row, "ENDLESS CARNIVAL", 200.0, MenuAction::StartEndless);
                        spawn_menu_button(row, "HIGH SCORES", 155.0, MenuAction::ToggleScores);
                        spawn_menu_button(row, "OPTIONS", 138.0, MenuAction::Options);
                        spawn_menu_button(row, "QUIT", 100.0, MenuAction::Quit);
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

fn spawn_pause_overlay(commands: &mut Commands, session: &AudioSettings) {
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
                    spawn_menu_button(card, "RESUME", 340.0, Resume);
                    spawn_menu_button(card, "OPTIONS", 340.0, Options);
                    spawn_menu_button(card, "SWITCH MUSIC SOURCE", 340.0, SwitchSource);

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
                            spawn_menu_button(row, "-", 60.0, down);
                            spawn_menu_button(row, &label, 204.0, toggle);
                            spawn_menu_button(row, "+", 60.0, up);
                        });
                    }

                    spawn_menu_button(card, "FINISH & PRINT REPORT", 340.0, FinishReport);
                    spawn_menu_button(card, "RESTART RUN", 340.0, Restart);
                    spawn_menu_button(card, "MAIN MENU", 340.0, MainMenu);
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
    if !state.is_changed() && !nav.is_changed() {
        return;
    }
    let menu = *state.get() == AppState::Menu && !nav.showing_options;
    set_visible(&mut menu_q, menu);
    set_visible(&mut scores_q, menu && nav.showing_scores);
    set_visible(
        &mut pause_q,
        *state.get() == AppState::Paused && !nav.showing_options,
    );
}

fn set_visible<F: bevy::ecs::query::QueryFilter>(query: &mut Query<&mut Node, F>, show: bool) {
    if let Ok(mut node) = query.get_single_mut() {
        set_display(&mut node, if show { Display::Flex } else { Display::None });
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
                    mode_label(entry.mode),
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
    buttons: Query<'w, 's, &'static MenuAction>,
    mouse: MouseChanges<'w, 's, MenuAction>,
    nav: ResMut<'w, MenuNav>,
}

pub fn handle_menu_input(
    state: Res<State<AppState>>,
    input: Res<MenuInput>,
    menu: MainMenu,
    mut audio: EventWriter<AudioAction>,
    mut start_w: EventWriter<RunCommand>,
    mut exit_w: EventWriter<AppExit>,
) {
    if *state.get() != AppState::Menu {
        return;
    }
    let MainMenu {
        buttons,
        mouse,
        mut nav,
    } = menu;
    let mut focus = nav.main_index;
    move_focus(
        &input,
        &mut focus,
        MenuAction::Quit as usize + 1,
        &mut audio,
    );
    if input.menu_back && nav.showing_scores {
        nav.showing_scores = false;
        audio.send(AudioAction::Click);
        return;
    }

    let triggered = button_action(
        &mut focus,
        input.menu_confirm,
        buttons.iter(),
        &mouse,
        |action| action as usize,
    );
    if nav.main_index != focus {
        nav.main_index = focus;
    }
    if let Some(action) = triggered {
        execute_menu_action(action, &mut nav, &mut audio, &mut start_w, &mut exit_w);
    }
}

pub fn highlight_main_button(
    state: Res<State<AppState>>,
    nav: Res<MenuNav>,
    mut buttons: Query<ButtonStyle<MenuAction>>,
) {
    if *state.get() != AppState::Menu || !(nav.is_changed() || state.is_changed()) {
        return;
    }
    let index = nav.main_index;
    for (b, mut bg, mut border) in &mut buttons {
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
    audio: &mut EventWriter<AudioAction>,
    start_w: &mut EventWriter<RunCommand>,
    exit_w: &mut EventWriter<AppExit>,
) {
    audio.send(AudioAction::Click);
    match action {
        MenuAction::StartTour => {
            nav.showing_scores = false;
            start_w.send(RunCommand::Start(GameMode::ResortTour));
        }
        MenuAction::StartEndless => {
            nav.showing_scores = false;
            start_w.send(RunCommand::Start(GameMode::EndlessCarnival));
        }
        MenuAction::ToggleScores => {
            nav.showing_scores = !nav.showing_scores;
        }
        MenuAction::Options => {
            nav.showing_scores = false;
            nav.showing_options = true;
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
    label: Query<'w, 's, &'static mut Text, With<PauseMusicLabel>>,
    button_labels: Query<'w, 's, &'static mut Text, Without<PauseMusicLabel>>,
    nav: ResMut<'w, MenuNav>,
}

#[derive(SystemParam)]
pub struct PauseControls<'w> {
    run: EventWriter<'w, RunCommand>,
    audio: EventWriter<'w, AudioAction>,
}

pub fn handle_pause_and_music_hotkeys(
    state: Res<State<AppState>>,
    input: Res<MenuInput>,
    mut controls: PauseControls,
    mut menu: PauseMenu,
) {
    if input.music_toggle_pressed {
        controls.audio.send(AudioAction::SwitchSource);
    }
    match state.get() {
        AppState::Playing if input.pause_pressed => {
            menu.nav.pause_index = 0;
            controls.audio.send(AudioAction::Click);
            controls.run.send(RunCommand::Pause);
        }
        AppState::Paused if input.pause_pressed || input.menu_back => {
            controls.execute(PauseAction::Resume)
        }
        AppState::Paused => menu.handle_input(&input, &mut controls),
        _ => {}
    }
}

pub fn refresh_menu_labels(
    state: Res<State<AppState>>,
    settings: Res<AudioSettings>,
    mut menu: PauseMenu,
) {
    if *state.get() == AppState::Paused
        && (state.is_changed() || settings.is_changed() || menu.nav.is_changed())
    {
        menu.refresh(&settings);
    }
}

impl PauseControls<'_> {
    fn execute(&mut self, action: PauseAction) {
        if action != PauseAction::ToggleSound {
            self.audio.send(AudioAction::Click);
        }
        let command = match action {
            PauseAction::Resume => RunCommand::Resume,
            PauseAction::FinishReport => RunCommand::Finish,
            PauseAction::Restart => RunCommand::Restart,
            PauseAction::MainMenu => RunCommand::MainMenu,
            _ => {
                if let Some(adjustment) = action.audio_action() {
                    self.audio.send(adjustment);
                }
                return;
            }
        };
        self.run.send(command);
    }
}

impl PauseAction {
    fn audio_action(self) -> Option<AudioAction> {
        Some(match self {
            Self::SwitchSource => AudioAction::SwitchSource,
            Self::ToggleMusic => AudioAction::ToggleMusic,
            Self::ToggleSound => AudioAction::ToggleSound,
            Self::MusicVolDown => AudioAction::MusicVolume(-1),
            Self::MusicVolUp => AudioAction::MusicVolume(1),
            Self::SfxVolDown => AudioAction::SoundVolume(-1),
            Self::SfxVolUp => AudioAction::SoundVolume(1),
            _ => return None,
        })
    }
}

impl PauseMenu<'_, '_> {
    fn handle_input(&mut self, input: &MenuInput, controls: &mut PauseControls) {
        let count = PauseAction::MainMenu as usize + 1;
        let mut focus = self.nav.pause_index;
        move_focus(input, &mut focus, count, &mut controls.audio);
        let triggered = button_action(
            &mut focus,
            input.menu_confirm,
            self.buttons.iter().map(|(_, btn, _, _)| btn),
            &self.mouse,
            |action| action as usize,
        );
        if focus != self.nav.pause_index {
            self.nav.pause_index = focus;
        }
        if triggered == Some(PauseAction::Options) {
            self.nav.showing_options = true;
            controls.audio.send(AudioAction::Click);
        } else if let Some(action) = triggered {
            controls.execute(action);
        }
    }

    fn refresh(&mut self, session: &AudioSettings) {
        if let Ok(mut label) = self.label.get_single_mut() {
            let message = if let Some((msg, _)) = &session.status_toast {
                msg.clone()
            } else {
                format!("Source: {}", session.source_label)
            };
            set_text(&mut label, &message);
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
                set_text(&mut label, &text);
            }
        }
    }
}

impl PauseAction {
    fn volume_label(self, session: &AudioSettings) -> Option<String> {
        let (name, enabled, volume) = match self {
            PauseAction::ToggleMusic => ("MUSIC", session.music_enabled, session.music_volume),
            PauseAction::ToggleSound => ("SOUND", session.sound_enabled, session.sfx_volume),
            _ => return None,
        };
        let status = if enabled { "ON" } else { "OFF" };
        Some(format!("{name} {status}  {:.0}%", volume * 100.0))
    }
}
