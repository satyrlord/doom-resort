//! Main menu, high scores, Pause, and music shortcuts.

use bevy::{app::AppExit, ecs::system::SystemParam, prelude::*};

use super::format::{fmt_commas, fmt_time, mode_label};
use super::{
    COL_BLUE, COL_GREY, COL_INK, COL_PAPER, COL_RED, COL_SCRIM, COL_YELLOW, MouseChanges,
    button_action,
    key_hints::spawn_key_hints,
    move_focus, set_display, set_text,
    type_face::{BODY, slogan, text},
    widgets::{band, notice, paint_focus, spawn_menu_button, spawn_music_toast, spawn_row_button},
};
use crate::audio::{AudioAction, AudioSettings};
use crate::input::MenuInput;
use doom_resort::scores::HighScoreStore;
use doom_resort::state::{AppState, GameMode, GameSession, RunCommand};

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct HighScoresPanel;

#[derive(Component)]
pub struct PauseRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Direct,
    Standard,
    Scenic,
    Extended,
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

impl MenuNav {
    fn set_focus(&mut self, focus: usize) {
        if self.main_index != focus {
            self.main_index = focus;
        }
    }
}

pub fn spawn_menu_ui(mut commands: Commands, session: Res<AudioSettings>) {
    commands.insert_resource(MenuNav::default());

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            GlobalZIndex(10),
            MenuRoot,
        ))
        .with_children(|root| {
            spawn_poster(root);
            // The resort stays in view beside the poster.
            root.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            })
            .with_children(|side| {
                spawn_scores_panel(side);
                side.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                side.spawn(Node {
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(spawn_music_toast);
                spawn_key_hints(side);
            });
        });

    spawn_pause_overlay(&mut commands, &session);
}

fn menu_list() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::axes(Val::Px(12.0), Val::Px(16.0)),
        row_gap: Val::Px(4.0),
        ..default()
    }
}

fn spawn_poster(root: &mut ChildBuilder) {
    root.spawn((
        Node {
            width: Val::Px(400.0),
            height: Val::Percent(100.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            border: UiRect::right(Val::Px(2.0)),
            ..default()
        },
        BorderColor(COL_INK),
        BackgroundColor(COL_PAPER),
    ))
    .with_children(|poster| {
        poster
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(28.0), Val::Px(15.0)),
                    ..default()
                },
                BackgroundColor(COL_RED),
            ))
            .with_children(|title| {
                // Both words fill the width of the poster.
                for (word, size) in [("DOOM", 152.0), ("RESORT", 116.0)] {
                    title.spawn((
                        Text::new(word),
                        slogan(size),
                        TextColor(COL_YELLOW),
                        // Pull the lines together. A capital needs only 0.7 of the size.
                        Node {
                            margin: UiRect::vertical(Val::Px(size * -0.192)),
                            ..default()
                        },
                    ));
                }
                title.spawn((
                    Text::new("STAȚIUNEA PISCU ROȘU"),
                    slogan(30.0),
                    TextColor(COL_PAPER),
                    Node {
                        margin: UiRect::top(Val::Px(19.0)),
                        ..default()
                    },
                ));
            });
        poster.spawn(menu_list()).with_children(|list| {
            use MenuAction::*;
            for (action, map) in [Direct, Standard, Scenic, Extended]
                .into_iter()
                .zip(GameMode::ALL)
            {
                spawn_map_button(list, action, map);
            }
            list.spawn((
                Node {
                    height: Val::Px(2.0),
                    margin: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                    ..default()
                },
                BackgroundColor(COL_INK),
            ));
            for (label, action) in [
                ("HIGH SCORES", ToggleScores),
                ("OPTIONS", Options),
                ("QUIT", Quit),
            ] {
                spawn_menu_button(list, label, 25.0, action);
            }
        });
    });
}

fn spawn_map_button(list: &mut ChildBuilder, action: MenuAction, mode: GameMode) {
    list.spawn((
        Button,
        Node {
            height: Val::Px(48.0),
            padding: UiRect::horizontal(Val::Px(18.0)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            ..default()
        },
        BackgroundColor(COL_PAPER),
        action,
    ))
    .with_children(|row| {
        let map = mode.route();
        row.spawn((
            Text::new(map.name.to_uppercase()),
            slogan(29.0),
            TextColor(COL_INK),
            Node {
                flex_grow: 1.0,
                ..default()
            },
        ));
        row.spawn((
            Text::new(format!("{:.1} km", mode.distance() / 1000.0)),
            text(BODY),
            TextColor(COL_INK),
        ));
        row.spawn((
            Text::new(fmt_time(f32::from(map.seconds))),
            slogan(23.0),
            TextColor(COL_INK),
        ));
    });
}

fn spawn_scores_panel(side: &mut ChildBuilder) {
    side.spawn((
        notice(Node {
            display: Display::None,
            ..default()
        }),
        HighScoresPanel,
    ))
    .with_children(|panel| {
        panel.spawn(band(COL_BLUE, Node::default())).with_child((
            Text::new("HIGH SCORES"),
            slogan(30.0),
            TextColor(COL_PAPER),
        ));
        panel.spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::auto(6),
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(18.0),
                row_gap: Val::Px(5.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                ..default()
            },
            ScoresListContainer,
        ));
    });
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
            BackgroundColor(COL_SCRIM),
            GlobalZIndex(25),
            PauseRoot,
        ))
        .with_children(|overlay| {
            overlay
                .spawn(notice(Node {
                    width: Val::Px(400.0),
                    ..default()
                }))
                .with_children(|card| spawn_pause_card(card, session));
        });
}

fn spawn_pause_card(card: &mut ChildBuilder, session: &AudioSettings) {
    use PauseAction::*;
    card.spawn(band(
        COL_RED,
        Node {
            padding: UiRect::axes(Val::Px(28.0), Val::Px(6.0)),
            ..default()
        },
    ))
    .with_child((Text::new("PAUSED"), slogan(48.0), TextColor(COL_PAPER)));
    card.spawn(menu_list()).with_children(|list| {
        spawn_menu_button(list, "RESUME", 28.0, Resume);
        spawn_menu_button(list, "OPTIONS", 28.0, Options);
        spawn_menu_button(list, "SWITCH MUSIC SOURCE", 28.0, SwitchSource);
        list.spawn((
            Text::new("Source: Resort Soundtrack"),
            text(BODY),
            TextColor(COL_GREY),
            PauseMusicLabel,
            Node {
                margin: UiRect::new(Val::Px(18.0), Val::ZERO, Val::ZERO, Val::Px(6.0)),
                ..default()
            },
        ));
        for (down, toggle, up) in [
            (MusicVolDown, ToggleMusic, MusicVolUp),
            (SfxVolDown, ToggleSound, SfxVolUp),
        ] {
            let label = toggle.volume_label(session).unwrap_or_default();
            list.spawn(Node {
                display: Display::Grid,
                grid_template_columns: vec![
                    GridTrack::px(52.0),
                    GridTrack::fr(1.0),
                    GridTrack::px(52.0),
                ],
                column_gap: Val::Px(6.0),
                padding: UiRect::horizontal(Val::Px(18.0)),
                ..default()
            })
            .with_children(|row| {
                spawn_row_button(row, "–", 24.0, down);
                spawn_row_button(row, &label, 24.0, toggle);
                spawn_row_button(row, "+", 24.0, up);
            });
        }
        list.spawn(Node {
            height: Val::Px(4.0),
            ..default()
        });
        spawn_menu_button(list, "FINISH RUN", 28.0, FinishReport);
        spawn_menu_button(list, "RESTART RUN", 28.0, Restart);
        spawn_menu_button(list, "MAIN MENU", 28.0, MainMenu);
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
                Text::new("No runs yet."),
                text(BODY),
                TextColor(COL_INK),
            ));
            return;
        }
        spawn_score_row(
            p,
            ["", "Map", "Score", "Damage (lei)", "Guests", "Time"],
            COL_GREY,
        );
        for (i, entry) in store.entries.iter().enumerate() {
            spawn_score_row(
                p,
                [
                    &format!("{}.", i + 1),
                    mode_label(entry.mode),
                    &fmt_commas(entry.score),
                    &fmt_commas(entry.total_lei),
                    &entry.bystanders.to_string(),
                    &fmt_time(entry.elapsed_secs as f32),
                ],
                COL_INK,
            );
        }
    });
}

fn spawn_score_row(parent: &mut ChildBuilder, cells: [&str; 6], color: Color) {
    for (column, cell) in cells.into_iter().enumerate() {
        parent.spawn((
            Node {
                justify_self: if column < 2 {
                    JustifySelf::Start
                } else {
                    JustifySelf::End
                },
                ..default()
            },
            Text::new(cell),
            text(BODY),
            TextColor(color),
        ));
    }
}

#[derive(SystemParam)]
pub struct MainMenu<'w, 's> {
    session: Res<'w, GameSession>,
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
    let MainMenu {
        session,
        buttons,
        mouse,
        mut nav,
    } = menu;
    let mut focus = if state.is_changed() {
        session.mode as usize
    } else {
        nav.main_index
    };
    if input.menu_back && nav.showing_scores {
        nav.set_focus(focus);
        nav.showing_scores = false;
        audio.send(AudioAction::Click);
        return;
    }
    move_focus(
        &input,
        &mut focus,
        MenuAction::Quit as usize + 1,
        &mut audio,
    );

    let triggered = button_action(
        &mut focus,
        input.menu_confirm,
        buttons.iter(),
        &mouse,
        |action| action as usize,
    );
    nav.set_focus(focus);
    if let Some(action) = triggered {
        execute_menu_action(action, &mut nav, &mut audio, &mut start_w, &mut exit_w);
    } else if let Some(&mode) = GameMode::ALL.get(focus).filter(|&&m| m != session.mode) {
        start_w.send(RunCommand::PreviewMap(mode));
    }
}

pub fn highlight_main_button(
    state: Res<State<AppState>>,
    nav: Res<MenuNav>,
    mut buttons: Query<(&MenuAction, &mut BackgroundColor)>,
) {
    if *state.get() != AppState::Menu || !(nav.is_changed() || state.is_changed()) {
        return;
    }
    for (action, mut background) in &mut buttons {
        paint_focus(&mut background, *action as usize == nav.main_index);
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
        MenuAction::Direct | MenuAction::Standard | MenuAction::Scenic | MenuAction::Extended => {
            nav.showing_scores = false;
            start_w.send(RunCommand::Start(GameMode::ALL[action as usize]));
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
            self.buttons.iter().map(|(_, btn, _)| btn),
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
        for (children, action, mut background) in &mut self.buttons {
            paint_focus(&mut background, *action as usize == self.nav.pause_index);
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
