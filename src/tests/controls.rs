use super::*;

fn pause_app() -> App {
    let mut app = state_app(AppState::Paused);
    app.add_plugins((
        SimulationPlugin { seed: Some(1984) },
        GameAudioPlugin { silent: true },
        ScorePlugin { path: None },
        InterfacePlugin,
    ))
    .init_resource::<MenuInput>();
    app
}

#[test]
fn pause_toggles_preserve_levels_and_source_across_resume() {
    use ui::menu::{MenuNav, PauseAction};

    let mut app = pause_app();
    app.world_mut().resource_mut::<AudioSettings>().music_mode = audio::MusicMode::CustomPlaylist;
    app.update();

    let confirm = |app: &mut App, action: PauseAction| {
        app.world_mut().resource_mut::<MenuNav>().pause_index = action as usize;
        app.world_mut().resource_mut::<MenuInput>().menu_confirm = true;
        app.update();
        app.world_mut().resource_mut::<MenuInput>().menu_confirm = false;
    };
    confirm(&mut app, PauseAction::ToggleMusic);
    let session = app.world().resource::<AudioSettings>();
    assert!(!session.music_enabled && session.sound_enabled);

    let world = app.world_mut();
    let sound = world
        .query::<(Entity, &PauseAction)>()
        .iter(world)
        .find(|(_, action)| **action == PauseAction::ToggleSound)
        .unwrap()
        .0;
    *world.get_mut::<Interaction>(sound).unwrap() = Interaction::Pressed;
    app.update();
    let session = app.world().resource::<AudioSettings>();
    assert!(!session.music_enabled && !session.sound_enabled);
    assert_eq!(session.music_volume, 0.65);
    assert_eq!(session.sfx_volume, 0.85);

    confirm(&mut app, PauseAction::ToggleMusic);
    confirm(&mut app, PauseAction::Resume);
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );
    let session = app.world().resource::<AudioSettings>();
    assert!(session.music_enabled && !session.sound_enabled);
    assert_eq!(session.music_mode, audio::MusicMode::CustomPlaylist);
    assert_eq!(session.music_volume, 0.65);
}

#[test]
fn diagonal_stick_moves_focus_once_on_the_dominant_axis() {
    use ui::menu::MenuNav;

    let mut app = headless_menu(60.0);
    let mut gp = Gamepad::default();
    gp.analog_mut().set(GamepadAxis::LeftStickX, 0.70);
    gp.analog_mut().set(GamepadAxis::LeftStickY, 0.74);
    let gamepad = app.world_mut().spawn(gp).id();
    app.world_mut().resource_mut::<MenuNav>().main_index = 2;
    for _ in 0..3 {
        app.update();
        assert_eq!(app.world().resource::<MenuNav>().main_index, 1);
    }
    app.world_mut()
        .get_mut::<Gamepad>(gamepad)
        .unwrap()
        .analog_mut()
        .set(GamepadAxis::LeftStickY, 0.0);
    app.update();
    assert_eq!(app.world().resource::<MenuNav>().main_index, 2);
}

#[test]
fn keyboard_and_controller_combine_held_controls_without_repeating_presses() {
    let mut app = App::new();
    app.init_resource::<MenuInput>()
        .init_resource::<DriveInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, read_player_input);
    let mut gp = Gamepad::default();
    gp.digital_mut().press(GamepadButton::East);
    gp.digital_mut().press(GamepadButton::Start);
    gp.digital_mut().press(GamepadButton::West);
    gp.analog_mut().set(GamepadButton::LeftTrigger2, 0.4);
    gp.analog_mut().set(GamepadAxis::LeftStickX, 0.57);
    let gamepad = app.world_mut().spawn(gp).id();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Space);
    keys.press(KeyCode::KeyW);
    keys.press(KeyCode::ArrowLeft);
    app.update();
    let input = app.world().resource::<MenuInput>();
    let drive = app.world().resource::<DriveInput>();
    assert!(input.menu_up && input.menu_left && input.menu_back && input.menu_confirm);
    assert!(drive.hop_pressed && drive.scoop_held && input.pause_pressed);
    assert!(drive.avalanche_pressed);

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.world_mut()
        .get_mut::<Gamepad>(gamepad)
        .unwrap()
        .digital_mut()
        .clear();
    app.update();
    let input = app.world().resource::<MenuInput>();
    let drive = app.world().resource::<DriveInput>();
    assert!(!input.menu_up && !input.menu_left && !input.menu_back && !input.menu_confirm);
    assert!(!drive.hop_pressed && drive.scoop_held && !input.pause_pressed);
    assert!(!drive.avalanche_pressed);
    assert!((drive.steer + 0.5).abs() < 1e-6);
    assert_eq!((drive.ram, drive.brake), (1.0, 0.4));
}

#[test]
fn a_click_and_confirm_open_the_score_drawer_once() {
    use ui::menu::{HighScoresPanel, MenuAction, MenuNav};

    for focus in [MenuAction::ToggleScores, MenuAction::Direct] {
        let mut app = headless_menu(60.0);
        app.world_mut().resource_mut::<MenuNav>().main_index = focus as usize;
        let world = app.world_mut();
        let scores_btn = world
            .query::<(Entity, &MenuAction)>()
            .iter(world)
            .find(|(_, action)| **action == MenuAction::ToggleScores)
            .unwrap()
            .0;
        *world.get_mut::<Interaction>(scores_btn).unwrap() = Interaction::Pressed;
        tap(&mut app, KeyCode::Enter);

        assert!(app.world().resource::<MenuNav>().showing_scores);
        let world = app.world_mut();
        let panel_node = world
            .query_filtered::<&Node, With<HighScoresPanel>>()
            .single(world);
        assert_eq!(panel_node.display, Display::Flex);
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<MenuNav>().showing_scores);
        assert_eq!(state(&app), AppState::Menu);
        assert!(app.world().resource::<Events<RunCommand>>().is_empty());
    }
}

#[test]
fn pause_displays_and_expires_music_toast() {
    use ui::menu::PauseMusicLabel;

    let mut app = pause_app();
    app.world_mut().resource_mut::<AudioSettings>().status_toast =
        Some(("No files in assets/music/".to_string(), 0.03));
    app.update();

    let read_label = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<PauseMusicLabel>>()
            .single(world)
            .0
            .clone()
    };
    assert_eq!(read_label(&mut app), "No files in assets/music/");

    app.world_mut()
        .resource_mut::<Time<()>>()
        .advance_by(Duration::from_millis(40));
    app.update();
    assert_eq!(read_label(&mut app), "Source: Resort Soundtrack");
    assert!(
        app.world()
            .resource::<AudioSettings>()
            .status_toast
            .is_none()
    );
}

#[test]
fn dismissing_pause_on_its_first_frame_keeps_pause_labels_populated() {
    use ui::menu::{PauseAction, PauseMusicLabel, PauseRoot};

    let mut app = headless_game(GameMode::Standard, 60.0);
    tap(&mut app, KeyCode::Escape);

    // Dismiss Pause on its first visible frame while toggling music at the same time.
    let mut gp = Gamepad::default();
    gp.digital_mut().press(GamepadButton::East);
    app.world_mut().spawn(gp);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyM);
    app.update();
    assert_eq!(state(&app), AppState::Paused);

    let world = app.world_mut();
    let pause_display = world
        .query_filtered::<&Node, With<PauseRoot>>()
        .single(world)
        .display;
    assert_eq!(pause_display, Display::Flex);

    let source_text = world
        .query_filtered::<&Text, With<PauseMusicLabel>>()
        .single(world)
        .0
        .clone();
    let session = world.resource::<AudioSettings>();
    assert!(
        session
            .status_toast
            .as_ref()
            .is_some_and(|(message, _)| message == &source_text),
        "Pause must show the message from the music shortcut"
    );

    let toggle_texts: Vec<String> = world
        .query::<(&Children, &PauseAction)>()
        .iter(world)
        .filter(|(_, action)| matches!(action, PauseAction::ToggleMusic | PauseAction::ToggleSound))
        .map(|(children, _)| world.get::<Text>(children[0]).unwrap().0.clone())
        .collect();
    assert_eq!(toggle_texts.len(), 2);
    assert!(toggle_texts.iter().any(|t| t.starts_with("MUSIC ")));
    assert!(toggle_texts.iter().any(|t| t.starts_with("SOUND ")));

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(KeyCode::KeyM);
    app.update();
    assert_eq!(state(&app), AppState::Playing);
}

#[test]
fn stick_hysteresis_ignores_threshold_jitter_and_menu_shows_music_toast() {
    use ui::menu::{MenuAction, MenuNav};
    use ui::widgets::MusicToast;

    let mut app = headless_menu(60.0);
    let gamepad = app.world_mut().spawn(Gamepad::default()).id();
    for (x, expected) in [
        (0.63, 1),
        (0.50, 1),
        (0.64, 1),
        (0.35, 1),
        (0.65, 2),
        (0.0, 2),
    ] {
        app.world_mut()
            .get_mut::<Gamepad>(gamepad)
            .unwrap()
            .analog_mut()
            .set(GamepadAxis::LeftStickX, x);
        app.update();
        assert_eq!(
            app.world().resource::<MenuNav>().main_index,
            expected,
            "x={x}"
        );
    }

    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    // Open High Scores, then press Escape and Enter together: Escape closes without re-opening.
    assert_eq!(
        app.world().resource::<MenuNav>().main_index,
        MenuAction::ToggleScores as usize
    );
    tap(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<MenuNav>().showing_scores);
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Escape);
        keys.press(KeyCode::Enter);
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    assert!(!app.world().resource::<MenuNav>().showing_scores);

    tap(&mut app, KeyCode::KeyM);
    let world = app.world_mut();
    let mut messages = world.query_filtered::<(&Node, &Children), With<MusicToast>>();
    let mut check = |world: &World, display: Display| {
        assert_eq!(messages.iter(world).count(), 2);
        for (node, children) in messages.iter(world) {
            assert_eq!(node.display, display);
            let text = world.get::<Text>(children[0]).unwrap();
            assert_eq!(text.is_empty(), display == Display::None);
        }
    };
    check(world, Display::Flex);
    for _ in 0..180 {
        app.update();
    }
    check(app.world(), Display::None);
}

#[test]
fn muted_rumbles_do_not_leak_into_the_first_frame_after_resume() {
    use bevy::input::gamepad::GamepadRumbleRequest;

    let mut app = state_app(AppState::Paused);
    app.add_event::<RumbleEvent>()
        .add_event::<GamepadRumbleRequest>()
        .add_systems(Update, dispatch_rumble);
    app.world_mut().spawn(Gamepad::default());
    for _ in 0..3 {
        app.world_mut().send_event(RumbleEvent {
            strong: 1.0,
            weak: 0.1,
            duration_secs: 0.2,
        });
    }
    app.update();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    let requests = app.world().resource::<Events<GamepadRumbleRequest>>();
    assert!(
        !requests
            .get_cursor()
            .read(requests)
            .any(|event| matches!(event, GamepadRumbleRequest::Add { .. }))
    );
}

#[test]
fn report_mode_change_starts_the_selected_game_without_carrying_over_stats() {
    use ui::report::ReportNav;
    for (current, other) in [
        (GameMode::Direct, GameMode::Standard),
        (GameMode::Standard, GameMode::Scenic),
        (GameMode::Scenic, GameMode::Extended),
        (GameMode::Extended, GameMode::Direct),
    ] {
        let mut app = headless_game(current, 30.0);
        app.world_mut()
            .resource_mut::<RunStats>()
            .record_property("Fence", 123, 75);
        tap(&mut app, KeyCode::Escape);
        app.update();
        app.world_mut().send_event(RunCommand::Finish);
        for _ in 0..22 {
            app.update();
        }
        assert_eq!(state(&app), AppState::Report);
        tap(&mut app, KeyCode::ArrowRight);
        assert_eq!(app.world().resource::<ReportNav>().index, 1);
        tap(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(app.world().resource::<GameSession>().mode, other);
        assert_eq!(app.world().resource::<RunStats>().score, 0);
        let scores = &app.world().resource::<HighScoreStore>().entries;
        assert_eq!(scores.len(), 1);
        assert_eq!(
            (scores[0].mode, scores[0].total_lei),
            (doom_resort::scores::ScoreMap::Map(current), 123)
        );
    }
}

#[test]
fn every_map_starts_from_the_menu_by_key_gamepad_or_click() {
    use ui::menu::MenuAction;
    for (index, map) in GameMode::ALL.into_iter().enumerate() {
        for device in ["keys", "gamepad", "click"] {
            let mut app = headless_menu(60.0);
            let pad = app.world_mut().spawn(Gamepad::default()).id();
            let press = |app: &mut App, button| {
                app.world_mut()
                    .get_mut::<Gamepad>(pad)
                    .unwrap()
                    .digital_mut()
                    .press(button);
                app.update();
                app.world_mut()
                    .get_mut::<Gamepad>(pad)
                    .unwrap()
                    .digital_mut()
                    .reset(button);
                app.update();
            };
            match device {
                "keys" => {
                    for _ in 0..index {
                        tap(&mut app, KeyCode::ArrowDown);
                    }
                    tap(&mut app, KeyCode::Enter);
                }
                "gamepad" => {
                    for _ in 0..index {
                        press(&mut app, GamepadButton::DPadDown);
                    }
                    press(&mut app, GamepadButton::South);
                }
                _ => {
                    let world = app.world_mut();
                    let mut buttons = world.query::<(&MenuAction, &mut Interaction)>();
                    let (_, mut action) = buttons
                        .iter_mut(world)
                        .find(|(a, _)| **a as usize == index)
                        .unwrap();
                    *action = Interaction::Pressed;
                    app.update();
                }
            }
            app.update();
            assert_eq!(state(&app), AppState::Playing, "{device} {map:?}");
            assert_eq!(app.world().resource::<GameSession>().mode, map);
            assert_eq!(
                app.world()
                    .resource::<doom_resort::terrain::MountainTerrain>()
                    .mode,
                map
            );
        }
    }
}

#[test]
fn menu_preview_changes_the_mountain_without_starting_or_saving_a_run() {
    use ui::menu::{MenuAction, MenuNav};
    use ui::widgets::MusicToast;

    let mut app = headless_menu(60.0);
    tap(&mut app, KeyCode::KeyM);
    assert!(
        app.world()
            .resource::<AudioSettings>()
            .status_toast
            .is_some()
    );
    for mode in GameMode::ALL {
        if mode != GameMode::Direct {
            tap(&mut app, KeyCode::ArrowDown);
        }
        app.update();
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(app.world().resource::<GameSession>().mode, mode);
        assert_eq!(
            app.world()
                .resource::<doom_resort::terrain::MountainTerrain>()
                .mode,
            mode
        );
        assert_eq!(ball(&mut app).d, 0.0);
        assert_eq!(app.world().resource::<RunStats>().score, 0);
        assert!(app.world().resource::<HighScoreStore>().entries.is_empty());
        assert!(
            app.world()
                .resource::<AudioSettings>()
                .status_toast
                .is_some()
        );
    }
    let world = app.world_mut();
    assert!(
        world
            .query_filtered::<&Node, With<MusicToast>>()
            .iter(world)
            .all(|node| node.display == Display::Flex)
    );

    // Back closes High Scores with one click and without moving focus on simultaneous navigation.
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(
        app.world().resource::<MenuNav>().main_index,
        MenuAction::ToggleScores as usize
    );
    tap(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<MenuNav>().showing_scores);
    app.world_mut()
        .resource_mut::<Events<audio::AudioAction>>()
        .clear();
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Escape);
        keys.press(KeyCode::ArrowUp);
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    let nav = app.world().resource::<MenuNav>();
    assert!(!nav.showing_scores);
    assert_eq!(nav.main_index, MenuAction::ToggleScores as usize);
    let clicks = app
        .world()
        .resource::<Events<audio::AudioAction>>()
        .get_cursor()
        .read(app.world().resource::<Events<audio::AudioAction>>())
        .filter(|&&a| a == audio::AudioAction::Click)
        .count();
    assert_eq!(clicks, 1);

    // Starting a run still clears the menu music toast.
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(state(&app), AppState::Playing);
    assert!(
        app.world()
            .resource::<AudioSettings>()
            .status_toast
            .is_none()
    );
}
