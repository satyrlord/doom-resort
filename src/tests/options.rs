//! Drive the same modal input path as the desktop without a GPU or a user's files.

use super::*;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};
use display::{
    AdapterChoice, Adapters, Anisotropy, Antialiasing, FrameCap, OptionsFile, RenderScale,
    VideoProfiles, VideoSettings,
};
use ui::menu::{MenuAction, MenuNav, MenuRoot, PauseAction};
use ui::options::Target;

fn open_options(app: &mut App) {
    for _ in 0..MenuAction::Options as usize {
        tap(app, KeyCode::ArrowRight);
    }
    tap(app, KeyCode::Enter);
    assert!(app.world().resource::<MenuNav>().showing_options);
    let world = app.world_mut();
    let main = world
        .query_filtered::<&Node, With<MenuRoot>>()
        .single(world);
    assert_eq!(main.display, Display::None);
}

fn button(app: &mut App, target: Target) -> Entity {
    let world = app.world_mut();
    world
        .query::<(Entity, &Target)>()
        .iter(world)
        .find(|(_, value)| **value == target)
        .unwrap()
        .0
}

fn click(app: &mut App, target: Target) {
    let button = button(app, target);
    *app.world_mut().get_mut::<Interaction>(button).unwrap() = Interaction::Pressed;
    app.update();
    *app.world_mut().get_mut::<Interaction>(button).unwrap() = Interaction::None;
    app.update();
}

fn has_text(app: &mut App, part: &str) -> bool {
    let world = app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .any(|label| label.contains(part))
}

#[test]
fn a_list_under_a_stationary_mouse_does_not_override_keyboard_focus() {
    let mut app = headless_menu(60.0);
    open_options(&mut app);
    click(&mut app, Target::Row(7));
    let first = button(&mut app, Target::Item(7, 0));
    *app.world_mut().get_mut::<Interaction>(first).unwrap() = Interaction::Hovered;
    app.update();
    tap(&mut app, KeyCode::Enter);
    click(&mut app, Target::Apply);
    assert_eq!(
        app.world().resource::<VideoSettings>().frame_cap,
        FrameCap::Fps120
    );
}

#[test]
fn keyboard_stages_changes_then_apply_updates_the_view_and_saves() {
    use KeyCode::*;
    with_test_dir(|dir| {
        let path = dir.join("video.json");
        let mut app = headless_menu(60.0);
        app.insert_resource(OptionsFile(Some(path.clone())));
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        open_options(&mut app);
        for key in [
            ArrowDown, ArrowRight, // fullscreen
            ArrowDown, ArrowLeft, // 75% 3D resolution
            ArrowDown, ArrowLeft, // 2x MSAA
            ArrowDown, ArrowLeft, // 16x filtering
            ArrowDown, Enter, // shadows
            ArrowDown, Space, // V-sync
            ArrowDown, Enter, ArrowDown, Enter, // uncapped from the list
            ArrowDown, ArrowRight, // FPS
            ArrowDown,  // Apply
        ] {
            tap(&mut app, key);
        }
        assert!(!path.exists());
        assert_eq!(
            *app.world().resource::<VideoSettings>(),
            VideoSettings::default()
        );
        assert!(has_text(&mut app, "Unsaved changes"));
        tap(&mut app, Enter);
        let expected = VideoSettings {
            fullscreen: true,
            scale: RenderScale::ThreeQuarters,
            antialiasing: Antialiasing::X2,
            anisotropy: Anisotropy::X16,
            vsync: false,
            shadows: false,
            frame_cap: FrameCap::Uncapped,
            show_fps: true,
        };
        let world = app.world_mut();
        assert_eq!(*world.resource::<VideoSettings>(), expected);
        assert_eq!(world.resource::<OptionsFile>().load().hardware, expected);
        let window = world.get::<Window>(window).unwrap();
        assert_eq!(
            window.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert_eq!(window.present_mode, PresentMode::AutoNoVsync);
        assert_eq!(
            *world
                .query_filtered::<&Msaa, With<Camera3d>>()
                .single(world),
            Msaa::Sample2
        );
        assert!(
            !world
                .query::<&DirectionalLight>()
                .single(world)
                .shadows_enabled
        );
        click(&mut app, Target::Defaults);
        click(&mut app, Target::Back);
        assert_eq!(*app.world().resource::<VideoSettings>(), expected);
        tap(&mut app, Enter);
        click(&mut app, Target::Defaults);
        click(&mut app, Target::Apply);
        assert_eq!(
            app.world().resource::<OptionsFile>().load().hardware,
            VideoSettings::default()
        );
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 1);
    });
}

#[test]
fn click_away_and_escape_close_only_the_list_then_back_discards() {
    let mut app = headless_menu(60.0);
    open_options(&mut app);
    click(&mut app, Target::Row(7));
    tap(&mut app, KeyCode::ArrowUp);
    click(&mut app, Target::Apply);
    assert_eq!(
        app.world().resource::<VideoSettings>().frame_cap,
        FrameCap::Fps120
    );
    click(&mut app, Target::Row(7));
    click(&mut app, Target::Item(7, 0));
    click(&mut app, Target::Apply);
    assert_eq!(
        app.world().resource::<VideoSettings>().frame_cap,
        FrameCap::Fps30
    );
    click(&mut app, Target::Row(7));
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Escape);
    assert!(app.world().resource::<MenuNav>().showing_options);
    click(&mut app, Target::Row(6));
    tap(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<MenuNav>().showing_options);
    assert!(app.world().resource::<VideoSettings>().vsync);
    assert_eq!(state(&app), AppState::Menu);
    assert!(app.world().resource::<Events<RunCommand>>().is_empty());
}

#[test]
fn controller_back_keeps_both_modes_paused_and_preserves_focus() {
    use GamepadButton::*;
    for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
        let mut app = headless_game(mode, 60.0);
        let gamepad = app.world_mut().spawn(Gamepad::default()).id();
        let press = |app: &mut App, button| {
            app.world_mut()
                .get_mut::<Gamepad>(gamepad)
                .unwrap()
                .digital_mut()
                .press(button);
            app.update();
            app.world_mut()
                .get_mut::<Gamepad>(gamepad)
                .unwrap()
                .digital_mut()
                .reset(button);
            app.update();
        };
        press(&mut app, Start);
        let position = ball(&mut app).pos();
        press(&mut app, DPadDown);
        press(&mut app, South);
        assert!(app.world().resource::<MenuNav>().showing_options);
        press(&mut app, South);
        press(&mut app, East);
        assert!(app.world().resource::<MenuNav>().showing_options);
        press(&mut app, East);
        let world = app.world_mut();
        let restart = world
            .query::<(Entity, &PauseAction)>()
            .iter(world)
            .find(|(_, action)| **action == PauseAction::Restart)
            .unwrap()
            .0;
        *world.get_mut::<Interaction>(restart).unwrap() = Interaction::Hovered;
        app.update();
        let nav = app.world().resource::<MenuNav>();
        assert!(!nav.showing_options);
        assert_eq!(nav.pause_index, PauseAction::Options as usize);
        assert_eq!(state(&app), AppState::Paused);
        assert_eq!(ball(&mut app).pos(), position);
        press(&mut app, Start);
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(app.world().resource::<GameSession>().mode, mode);
    }
}

#[test]
fn unavailable_devices_and_sample_counts_are_skipped_and_save_errors_are_visible() {
    with_test_dir(|dir| {
        let mut app = state_app(AppState::Menu);
        app.add_plugins((SimulationPlugin::default(), InterfacePlugin))
            .insert_resource(Adapters {
                hardware: vec![(
                    AdapterChoice::Hardware {
                        vendor: 22,
                        device: 12,
                        unit: 0,
                    },
                    "Test card".into(),
                )],
                sampling: std::collections::HashMap::from([(
                    AdapterChoice::Automatic,
                    display::Sampling {
                        msaa2: false,
                        ..default()
                    },
                )]),
                ..default()
            })
            .insert_resource(OptionsFile(Some(dir.to_owned())));
        app.update();
        app.world_mut().resource_mut::<MenuNav>().showing_options = true;
        app.update();
        assert!(has_text(&mut app, "Software rendering (unavailable)"));
        click(&mut app, Target::Row(0));
        click(&mut app, Target::Item(0, 1));
        assert!(has_text(&mut app, "Cancel"));
        click(&mut app, Target::Item(0, 2));
        click(&mut app, Target::Row(3));
        app.world_mut().resource_mut::<MenuInput>().menu_up = true;
        app.update();
        app.world_mut().resource_mut::<MenuInput>().menu_up = false;
        app.world_mut().resource_mut::<MenuInput>().menu_confirm = true;
        app.update();
        app.world_mut().resource_mut::<MenuInput>().menu_confirm = false;
        click(&mut app, Target::Apply);
        assert!(has_text(&mut app, "Cannot save options"));
        let live = app.world().resource::<VideoSettings>();
        assert_eq!(
            app.world().resource::<VideoProfiles>().adapter,
            AdapterChoice::Automatic
        );
        assert_eq!(live.antialiasing, Antialiasing::Off);
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
        let path = dir.join("video.json");
        app.insert_resource(OptionsFile(Some(path)));
        click(&mut app, Target::Apply);
        assert!(has_text(
            &mut app,
            "Restart the game to use the selected adapter"
        ));
        let saved = app.world().resource::<OptionsFile>().load();
        assert!(matches!(
            saved.adapter,
            AdapterChoice::Hardware { device: 12, .. }
        ));
        app.insert_resource(OptionsFile(Some(dir.to_owned())));
        click(&mut app, Target::Row(6));
        click(&mut app, Target::Apply);
        assert!(has_text(&mut app, "Cannot save options"));
        assert!(!has_text(&mut app, "Options saved."));
    });
}

#[test]
fn the_adapter_list_pages_through_detected_cards_and_keeps_the_device_identity() {
    let mut app = state_app(AppState::Menu);
    let cards = (0..8)
        .map(|unit| {
            let id = AdapterChoice::Hardware {
                vendor: 55,
                device: 23,
                unit,
            };
            (id, format!("Test card {unit}"))
        })
        .collect();
    app.insert_resource(Adapters {
        hardware: cards,
        software: true,
        ..default()
    })
    .add_plugins((SimulationPlugin::default(), InterfacePlugin));
    app.update();
    app.world_mut().resource_mut::<MenuNav>().showing_options = true;
    app.update();
    click(&mut app, Target::Row(0));
    let last = button(&mut app, Target::Item(0, 9));
    assert_eq!(
        app.world().get::<Node>(last).unwrap().display,
        Display::None
    );

    // Hovering "More adapters" moves focus onto it and Enter advances the page.
    let more = button(&mut app, Target::NextPage);
    let first = button(&mut app, Target::Item(0, 0));
    app.world_mut().send_event(CursorMoved {
        window: Entity::PLACEHOLDER,
        position: Vec2::ONE,
        delta: None,
    });
    *app.world_mut().get_mut::<Interaction>(more).unwrap() = Interaction::Hovered;
    app.update();
    assert_eq!(
        app.world().get::<BackgroundColor>(more).unwrap().0,
        ui::COL_RED
    );
    assert_eq!(
        app.world().get::<BackgroundColor>(first).unwrap().0,
        ui::COL_PAPER
    );
    let more_text = app.world().get::<Children>(more).unwrap()[0];
    assert_eq!(
        app.world().get::<TextColor>(more_text).unwrap().0,
        ui::COL_PAPER
    );
    *app.world_mut().get_mut::<Interaction>(more).unwrap() = Interaction::None;
    app.world_mut().resource_mut::<MenuInput>().menu_confirm = true;
    app.update();
    app.world_mut().resource_mut::<MenuInput>().menu_confirm = false;
    assert_eq!(
        app.world().get::<Node>(last).unwrap().display,
        Display::Flex
    );
    assert_eq!(
        app.world().get::<BackgroundColor>(more).unwrap().0,
        ui::COL_PAPER
    );
    click(&mut app, Target::Item(0, 9));
    click(&mut app, Target::Apply);
    assert!(matches!(
        app.world().resource::<VideoProfiles>().adapter,
        AdapterChoice::Hardware {
            vendor: 55,
            device: 23,
            unit: 7
        }
    ));
    click(&mut app, Target::Row(0));
    click(&mut app, Target::NextPage);
    click(&mut app, Target::Item(0, 1));
    click(&mut app, Target::Apply);
    assert_eq!(
        app.world().resource::<VideoProfiles>().adapter,
        AdapterChoice::Software
    );
}

#[test]
fn software_defaults_and_edits_do_not_overwrite_hardware_or_change_the_running_device() {
    with_test_dir(|dir| {
        let mut app = state_app(AppState::Menu);
        app.add_plugins((SimulationPlugin::default(), InterfacePlugin))
            .insert_resource(Adapters {
                software: true,
                ..default()
            })
            .insert_resource(OptionsFile(Some(dir.join("options.json"))));
        app.update();
        app.world_mut().resource_mut::<MenuNav>().showing_options = true;
        app.update();
        click(&mut app, Target::Row(6));
        click(&mut app, Target::Row(0));
        click(&mut app, Target::Item(0, 1));
        click(&mut app, Target::Apply);
        let hardware = VideoSettings {
            vsync: false,
            ..default()
        };
        let profiles = app.world().resource::<OptionsFile>().load();
        assert_eq!(profiles.adapter, AdapterChoice::Software);
        assert_eq!(profiles.hardware, hardware);
        assert_eq!(*app.world().resource::<VideoSettings>(), hardware);
        assert_eq!(
            profiles.software,
            VideoSettings {
                fullscreen: false,
                vsync: true,
                scale: RenderScale::Full,
                shadows: false,
                antialiasing: Antialiasing::Off,
                anisotropy: Anisotropy::Off,
                frame_cap: FrameCap::Fps30,
                show_fps: false,
            }
        );

        click(&mut app, Target::Row(5));
        click(&mut app, Target::Row(7));
        click(&mut app, Target::Item(7, 1));
        click(&mut app, Target::Apply);
        click(&mut app, Target::Back);
        let saved = app.world().resource::<OptionsFile>().load();
        assert!(saved.software.shadows);
        assert_eq!(saved.software.frame_cap, FrameCap::Fps60);
        assert_eq!(saved.hardware, hardware);

        app.world_mut().resource_mut::<MenuNav>().showing_options = true;
        app.update();
        click(&mut app, Target::Defaults);
        click(&mut app, Target::Apply);
        assert_eq!(app.world().resource::<OptionsFile>().load(), profiles);
    });
}

#[test]
fn the_draft_uses_the_selected_devices_limits_and_apply_protects_the_current_camera() {
    let mut app = desktop_fixture(60.0, true);
    let software = AdapterChoice::Software;
    app.world_mut().resource_mut::<Adapters>().sampling.extend([
        (
            software,
            display::Sampling {
                msaa4: false,
                ..default()
            },
        ),
        (AdapterChoice::Automatic, display::Sampling::default()),
    ]);
    open_options(&mut app);
    click(&mut app, Target::Row(0));
    click(&mut app, Target::Item(0, 0));
    click(&mut app, Target::Defaults);
    assert!(!has_text(&mut app, "4× (unavailable)"));
    click(&mut app, Target::Apply);
    assert_eq!(
        app.world()
            .resource::<VideoProfiles>()
            .hardware
            .antialiasing,
        Antialiasing::X4
    );
    assert_eq!(
        app.world().resource::<VideoSettings>().antialiasing,
        Antialiasing::Off
    );
    click(&mut app, Target::Row(0));
    click(&mut app, Target::Item(0, 1));
    assert!(has_text(&mut app, "4× (unavailable)"));
}

#[test]
fn selecting_a_limited_adapter_clamps_unsupported_draft_choices_immediately() {
    let card = AdapterChoice::Hardware {
        vendor: 22,
        device: 12,
        unit: 0,
    };
    let mut app = state_app(AppState::Menu);
    app.insert_resource(VideoProfiles {
        adapter: AdapterChoice::Software,
        hardware: VideoSettings {
            antialiasing: Antialiasing::X4,
            anisotropy: Anisotropy::X16,
            ..default()
        },
        ..default()
    })
    .insert_resource(Adapters {
        startup: AdapterChoice::Software,
        software: true,
        hardware: vec![(card, "Limited card".into())],
        sampling: std::collections::HashMap::from([
            (AdapterChoice::Software, display::Sampling::default()),
            (
                card,
                display::Sampling {
                    msaa2: true,
                    msaa4: false,
                    anisotropic: false,
                },
            ),
        ]),
        ..default()
    })
    .add_plugins((SimulationPlugin::default(), InterfacePlugin));
    app.update();
    app.world_mut().resource_mut::<MenuNav>().showing_options = true;
    app.update();

    click(&mut app, Target::Row(0));
    click(&mut app, Target::Item(0, 2));
    for row in [3, 4] {
        let entity = button(&mut app, Target::Row(row));
        let value_box = app.world().get::<Children>(entity).unwrap()[1];
        let caption = app.world().get::<Children>(value_box).unwrap()[0];
        assert_eq!(app.world().get::<Text>(caption).unwrap().0, "Off");
    }

    click(&mut app, Target::Row(3));
    assert!(has_text(&mut app, "Cancel"));
    app.world_mut().resource_mut::<MenuInput>().menu_confirm = true;
    app.update();
    app.world_mut().resource_mut::<MenuInput>().menu_confirm = false;
    assert!(!has_text(&mut app, "Cancel"));
}
