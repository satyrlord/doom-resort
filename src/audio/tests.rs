use super::*;
use doom_resort::state::GameMode;

#[test]
fn guest_voices_vary_without_repeats_and_keep_wilhelm_occasional() {
    let mut rotation = YellRotation::default();
    let voices = std::array::from_fn::<_, 100, _>(|_| rotation.next());
    assert!(voices.windows(2).all(|pair| pair[0] != pair[1]));
    for four in voices.windows(4) {
        for kind in [YellKind::Regular, YellKind::Wee, YellKind::Wilhelm] {
            assert!(four.contains(&kind));
        }
    }
    assert!(voices[..3].contains(&YellKind::Wilhelm));
}

#[test]
fn pause_and_custom_music_do_not_restart_at_zone_boundaries() {
    let mut engine = AudioEngine::init(true);
    let (tx, rx) = unbounded();
    engine.load_tx = tx;
    engine.soundtrack = std::array::from_fn(|i| Some(PathBuf::from(format!("{i}.mp3"))));
    engine.custom_tracks.push("custom.wav".into());
    let mut session = AudioSettings::default();
    let mode = GameMode::Extended;
    let zones = mode.route().zones;
    engine.sync_track(AppState::Menu, mode, &session, 0.0);
    engine.sync_track(AppState::Playing, mode, &session, 0.0);
    engine.sync_track(AppState::Paused, mode, &session, 0.0);
    engine.sync_track(AppState::Playing, mode, &session, 0.0);
    session.music_mode = MusicMode::CustomPlaylist;
    for &(_, end) in &zones[..3] {
        engine.sync_track(AppState::Playing, mode, &session, f32::from(end));
    }
    session.music_mode = MusicMode::Soundtrack;
    engine.sync_track(AppState::Playing, mode, &session, f32::from(zones[2].1));
    for state in [
        AppState::Playing,
        AppState::Paused,
        AppState::FinaleClimax,
        AppState::Report,
    ] {
        engine.sync_track(state, mode, &session, f32::from(zones[3].1));
    }
    assert_eq!(
        rx.try_iter()
            .map(|request| request.path)
            .collect::<Vec<_>>(),
        ["0.mp3", "1.mp3", "custom.wav", "4.mp3", "0.mp3"].map(|p| Some(PathBuf::from(p)))
    );
}

#[test]
fn custom_playlist_plays_every_file_and_skips_unplayable_ones() {
    let mut engine = AudioEngine::init(true);
    let (load_tx, load_rx) = unbounded();
    let (status_tx, status_rx) = unbounded();
    engine.load_tx = load_tx;
    engine.status_rx = status_rx;
    engine.custom_tracks = ["a.wav", "b.wav", "c.wav"].map(PathBuf::from).to_vec();
    let mut session = AudioSettings {
        music_mode: MusicMode::CustomPlaylist,
        ..default()
    };
    let step = |engine: &mut AudioEngine, session: &mut AudioSettings| {
        engine.advance_playlist(session);
        engine.sync_track(AppState::Playing, GameMode::Extended, session, 0.0);
        load_rx.try_iter().last()
    };
    let first = step(&mut engine, &mut session).unwrap();
    assert_eq!(first.path, Some("a.wav".into()));
    assert!(!first.looped);
    status_tx.send(TrackStatus::Ended(first.id)).unwrap();
    // A repeated report for the replaced track must not skip a file.
    status_tx.send(TrackStatus::Ended(first.id)).unwrap();
    status_tx.send(TrackStatus::Ended(first.id - 1)).unwrap();
    let second = step(&mut engine, &mut session).unwrap();
    assert_eq!(second.path, Some("b.wav".into()));
    status_tx.send(TrackStatus::Failed(second.id)).unwrap();
    let third = step(&mut engine, &mut session).unwrap();
    assert_eq!(third.path, Some("c.wav".into()));
    assert_eq!(
        session.status_toast.as_ref().map(|(msg, _)| msg.as_str()),
        Some("Music: c")
    );
    status_tx.send(TrackStatus::Ended(third.id)).unwrap();
    let wrapped = step(&mut engine, &mut session).unwrap();
    assert_eq!(wrapped.path, Some("a.wav".into()));
    status_tx.send(TrackStatus::Failed(wrapped.id)).unwrap();
    let only = step(&mut engine, &mut session).unwrap();
    assert_eq!(only.path, Some("c.wav".into()));
    assert!(only.looped);
    status_tx.send(TrackStatus::Failed(only.id)).unwrap();
    engine.soundtrack = [const { None }; 5];
    step(&mut engine, &mut session);
    assert_eq!(session.music_mode, MusicMode::Soundtrack);
    assert_eq!(engine.playing, None);
}

#[test]
fn mixer_reports_the_end_of_a_track_once() {
    let (tx, rx) = unbounded();
    let (status_tx, status_rx) = unbounded();
    let mut output = CombinedSource::new(rx, status_tx, Arc::default());
    let stream: music::Stream = Box::new(vec![0.1; 20].into_iter());
    tx.send(AudioCmd::Track(7, Some(stream))).unwrap();
    output.by_ref().take(200).for_each(drop);
    let reports = status_rx.try_iter().collect::<Vec<_>>();
    assert!(matches!(reports[..], [TrackStatus::Ended(7)]));
}

#[test]
fn packaged_tracks_decode_in_menu_and_level_order() {
    let names = ["main-menu", "level-1", "level-2", "level-3", "level-4"];
    for (name, track) in names.into_iter().zip(music::soundtrack()) {
        let path = track.unwrap_or_else(|| panic!("Missing soundtrack file {name}.mp3"));
        assert!(path.ends_with(format!("{name}.mp3")));
        let mut stream = music::open(&path, true).unwrap();
        let mut peaks = [0.0_f32; 2];
        for i in 0..SAMPLE_RATE as usize * 4 {
            let sample = stream.next().unwrap();
            assert!(sample.is_finite());
            peaks[i % 2] = peaks[i % 2].max(sample.abs());
        }
        assert!(peaks.iter().all(|peak| *peak > 0.01), "{name}: {peaks:?}");
    }
}

#[test]
fn finale_decodes_pauses_and_mutes_independently_of_effects() {
    let tracks = music::soundtrack();
    let (tx, rx) = unbounded();
    let params = Arc::<SharedAudioParams>::default();
    let mut output = CombinedSource::new(rx, unbounded().0, params.clone());
    let stream = music::open(tracks[0].as_ref().unwrap(), true).unwrap();
    tx.send(AudioCmd::Track(1, Some(stream))).unwrap();
    let samples = SAMPLE_RATE as usize * 4;
    assert!(output.by_ref().take(samples).any(|s| s.abs() > 0.01));
    // Consume a possible cached right sample before changing the controls.
    if output.channel_idx == 1 {
        output.next();
    }
    params.paused.store(true, Ordering::Relaxed);
    assert!(output.by_ref().take(1000).all(|s| s == 0.0));
    params.paused.store(false, Ordering::Relaxed);
    params.music_vol.store(0, Ordering::Relaxed);
    assert!(output.by_ref().take(1000).all(|s| s == 0.0));
    tx.send(AudioCmd::Sfx(SfxKind::UiClick)).unwrap();
    assert!(output.take(1000).any(|s| s.abs() > 0.01));
}

#[test]
fn a_failed_custom_request_leaves_the_current_track_ready_to_crossfade() {
    crate::tests::with_test_dir(|dir| {
        let (status, reports) = unbounded();
        let missing = dir.join("missing.wav");
        let request = |mode| TrackRequest {
            id: 7,
            path: Some(missing.clone()),
            looped: false,
            mode,
        };
        assert!(request(MusicMode::CustomPlaylist).load(&status).is_none());
        assert!(matches!(reports.try_recv(), Ok(TrackStatus::Failed(7))));
        assert!(matches!(
            request(MusicMode::Soundtrack).load(&status),
            Some(AudioCmd::Track(7, None))
        ));
        assert!(reports.is_empty());
    });
}

#[test]
fn no_playable_custom_file_and_a_missing_zone_stop_the_previous_track() {
    let mut engine = AudioEngine::init(true);
    let mut settings = AudioSettings::default();
    let (tx, rx) = unbounded();
    engine.load_tx = tx;
    engine.soundtrack[1] = None;
    engine.custom_tracks.push("bad.wav".into());
    engine.toggle_music_mode(&mut settings);
    engine.sync_track(AppState::Playing, GameMode::Extended, &settings, 0.0);
    let failed = rx.try_recv().unwrap();
    let (status, reports) = unbounded();
    engine.status_rx = reports;
    status.send(TrackStatus::Failed(failed.id)).unwrap();
    engine.advance_playlist(&mut settings);
    engine.sync_track(AppState::Playing, GameMode::Extended, &settings, 0.0);
    assert_eq!(settings.music_mode, MusicMode::Soundtrack);
    assert_eq!(settings.source_label, "Resort Soundtrack");
    assert_eq!(rx.try_recv().unwrap().path, None);
}
