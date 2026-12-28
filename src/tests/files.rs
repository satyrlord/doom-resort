use super::*;

#[test]
fn output_flags_need_a_path() {
    let parse = |list: &[&str]| Launch::parse(list.iter().map(|s| s.to_string()));
    let flag = "--export-audio-preview";
    assert!(matches!(parse(&[]), Ok(Launch::Play { silent: false })));
    assert!(matches!(
        parse(&["--silent"]),
        Ok(Launch::Play { silent: true })
    ));
    assert!(
        matches!(parse(&[flag,"a.wav"]), Ok(Launch::Export(path)) if path == std::path::Path::new("a.wav"))
    );
    for args in [
        vec![flag],
        vec![flag, ""],
        vec![flag, "--silent"],
        vec![flag, "out.wav", "--capture-preview", "dir"],
        vec![flag, "a.wav", flag],
    ] {
        assert!(parse(&args).is_err());
    }
}

#[test]
fn preview_rejects_an_existing_file_as_the_output_directory() {
    with_test_dir(|dir| {
        let path = dir.join("not-a-dir");
        std::fs::write(&path, b"file").unwrap();
        assert!(PreviewCapture::create(path.clone()).is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"file");
    });
}

#[test]
fn report_shows_a_write_failure_and_keeps_the_run_in_memory() {
    with_test_dir(|dir| {
        let mut app = state_app(AppState::Paused);
        let blocked = dir.join("scores.json");
        std::fs::create_dir(&blocked).unwrap();
        app.add_plugins((
            SimulationPlugin::default(),
            ScorePlugin {
                path: Some(blocked),
            },
            InterfacePlugin,
        ));
        app.world_mut().resource_mut::<RunStats>().score = 345;
        app.world_mut().send_event(RunCommand::Finish);
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Report);
        let world = app.world_mut();
        let store = world.resource::<HighScoreStore>();
        assert_eq!(store.entries[0].score, 345);
        assert!(store.save_failed);
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|label| label.0.contains("Cannot save the score file."))
        );
    });
}

#[test]
fn preview_ignores_start_and_quit_clicks_while_the_menu_loads() {
    use ui::menu::MenuAction;
    with_test_dir(|dir| {
        // An empty asset list isolates input from missing GPU loaders in this fixture.
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            game_assets(),
            SimulationPlugin::default(),
            InterfacePlugin,
        ))
        .init_resource::<preview::RequiredAssets>()
        .init_resource::<TerrainVisuals>()
        .init_resource::<CameraRig>();
        install_preview(&mut app, PreviewCapture::create(dir.to_path_buf()).unwrap());
        app.update();
        for target in [MenuAction::StartTour, MenuAction::Quit] {
            let world = app.world_mut();
            let button = world
                .query::<(Entity, &MenuAction)>()
                .iter(world)
                .find(|(_, action)| **action == target)
                .unwrap()
                .0;
            *world.get_mut::<Interaction>(button).unwrap() = Interaction::Pressed;
            app.update();
            app.update();
            assert_eq!(state(&app), AppState::Menu);
            assert!(app.world().resource::<Events<AppExit>>().is_empty());
        }
    });
}
