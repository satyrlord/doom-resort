pub mod balkan_synth;
pub mod foley;
mod music;

use bevy::prelude::*;
use crossbeam_channel::{Receiver, Sender, unbounded};
use rodio::{OutputStream, Sink, Source};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use crate::audio::balkan_synth::{BalkanBrassSynth, SAMPLE_RATE, soft_limit};
use crate::audio::foley::{FoleyMixer, SfxKind};
use crate::state::{AppState, GameSession, MusicMode, RunStats};

enum AudioCmd {
    Sfx(SfxKind),
    Fanfare { grand: bool },
    Track(u32, Option<music::Stream>),
}

/// A request for the playback thread. `id` ties later status reports to it.
struct TrackRequest {
    id: u32,
    path: Option<PathBuf>,
    looped: bool,
}

enum TrackStatus {
    Ended(u32),
    Failed(u32),
}

impl TrackStatus {
    fn id(&self) -> u32 {
        match *self {
            Self::Ended(id) | Self::Failed(id) => id,
        }
    }
}

/// Each mixer keeps its own noise sequence, independent of gameplay randomness.
struct NoiseRng {
    state: u32,
}

impl NoiseRng {
    fn new(seed: u32) -> Self {
        Self { state: seed.max(1) }
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    fn unipolar(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }

    fn bipolar(&mut self) -> f32 {
        self.unipolar() * 2.0 - 1.0
    }
}

struct SharedAudioParams {
    music_vol: AtomicU32,
    sfx_vol: AtomicU32,
    intensity: AtomicU32,
    roll_speed: AtomicU32,
    roll_radius: AtomicU32,
    grounded: AtomicBool,
    braking: AtomicBool,
    paused: AtomicBool,
    synth_music_enabled: AtomicBool,
}

impl Default for SharedAudioParams {
    fn default() -> Self {
        let session = GameSession::default();
        Self {
            music_vol: AtomicU32::new(session.music_volume.to_bits()),
            sfx_vol: AtomicU32::new(session.sfx_volume.to_bits()),
            intensity: AtomicU32::new(0.20_f32.to_bits()),
            roll_speed: AtomicU32::new(0.0_f32.to_bits()),
            roll_radius: AtomicU32::new(1.0_f32.to_bits()),
            grounded: AtomicBool::new(false),
            braking: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            synth_music_enabled: AtomicBool::new(false),
        }
    }
}

struct CombinedSource {
    player: music::Player,
    synth: BalkanBrassSynth,
    foley: FoleyMixer,
    rx: Receiver<AudioCmd>,
    status_tx: Sender<TrackStatus>,
    track_id: u32,
    params: Arc<SharedAudioParams>,
    channel_idx: usize,
    cached_r: f32,
}

impl CombinedSource {
    fn new(
        rx: Receiver<AudioCmd>,
        status_tx: Sender<TrackStatus>,
        params: Arc<SharedAudioParams>,
    ) -> Self {
        Self {
            player: music::Player::default(),
            synth: BalkanBrassSynth::new(),
            foley: FoleyMixer::new(),
            rx,
            status_tx,
            track_id: 0,
            params,
            channel_idx: 0,
            cached_r: 0.0,
        }
    }
}

impl Iterator for CombinedSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.channel_idx == 1 {
            self.channel_idx = 0;
            return Some(self.cached_r);
        }

        while let Ok(cmd) = self.rx.try_recv() {
            match cmd {
                AudioCmd::Sfx(kind) => self.foley.trigger(kind),
                AudioCmd::Fanfare { grand } => self.synth.trigger_fanfare(grand),
                AudioCmd::Track(id, stream) => {
                    self.track_id = id;
                    self.player.switch(stream);
                }
            }
        }

        let paused = self.params.paused.load(Ordering::Relaxed);
        let music_vol = f32::from_bits(self.params.music_vol.load(Ordering::Relaxed));
        let sfx_vol = f32::from_bits(self.params.sfx_vol.load(Ordering::Relaxed));
        let inten = f32::from_bits(self.params.intensity.load(Ordering::Relaxed));
        let synth_on = self.params.synth_music_enabled.load(Ordering::Relaxed);

        self.synth.intensity = inten;
        self.foley.sfx_gain = sfx_vol;
        self.foley.roll_speed = if paused {
            0.0
        } else {
            f32::from_bits(self.params.roll_speed.load(Ordering::Relaxed))
        };
        self.foley.roll_radius = f32::from_bits(self.params.roll_radius.load(Ordering::Relaxed));
        self.foley.grounded = !paused && self.params.grounded.load(Ordering::Relaxed);
        self.foley.braking = !paused && self.params.braking.load(Ordering::Relaxed);

        let (ml, mr) = if paused {
            (0.0, 0.0)
        } else if synth_on {
            self.synth.next_frame()
        } else {
            let (l, r) = self.player.next_frame();
            if self.player.take_ended() {
                let _ = self.status_tx.send(TrackStatus::Ended(self.track_id));
            }
            let cue = self.synth.next_fanfare_sample();
            (l + cue, r + cue)
        };
        let (sl, sr) = self.foley.next_frame();

        let l = soft_limit(ml * music_vol * 0.72 + sl * 0.85);
        let r = soft_limit(mr * music_vol * 0.72 + sr * 0.85);
        self.cached_r = r;
        self.channel_idx = 1;
        Some(l)
    }
}

impl Source for CombinedSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        2
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE as u32
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Resource)]
pub struct AudioEngine {
    tx: Sender<AudioCmd>,
    load_tx: Sender<TrackRequest>,
    status_rx: Receiver<TrackStatus>,
    track_id: u32,
    soundtrack: [Option<PathBuf>; 5],
    playing: Option<PathBuf>,
    params: Arc<SharedAudioParams>,
    pub custom_tracks: Vec<PathBuf>,
    pub current_track_index: usize,
}

impl AudioEngine {
    fn init(silent: bool) -> Self {
        let (tx, rx) = unbounded();
        let (load_tx, load_rx) = unbounded::<TrackRequest>();
        let (status_tx, status_rx) = unbounded();
        let engine = Self {
            tx,
            load_tx,
            status_rx,
            track_id: 0,
            soundtrack: music::soundtrack(),
            playing: None,
            params: Arc::default(),
            custom_tracks: Vec::new(),
            current_track_index: 0,
        };
        // Drop both receivers before any device or playback thread can start.
        // Mixer tests render samples directly in memory.
        if silent || cfg!(test) {
            return engine;
        }
        let thread_params = engine.params.clone();
        let mixer_tx = engine.tx.clone();

        std::thread::Builder::new()
            .name("doom-resort-audio".into())
            .spawn(move || {
                let Ok((_stream, handle)) = OutputStream::try_default() else {
                    return;
                };
                let Ok(sink) = Sink::try_new(&handle) else {
                    return;
                };
                sink.append(CombinedSource::new(rx, status_tx.clone(), thread_params));
                while let Ok(TrackRequest { id, path, looped }) = load_rx.recv() {
                    let stream = path.and_then(|path| match music::open(&path, looped) {
                        Ok(stream) => Some(stream),
                        Err(error) => {
                            eprintln!("Cannot play {}. {error}", path.display());
                            let _ = status_tx.send(TrackStatus::Failed(id));
                            None
                        }
                    });
                    if mixer_tx.send(AudioCmd::Track(id, stream)).is_err() {
                        break;
                    }
                }
            })
            .ok();

        engine
    }

    pub fn play_sfx(&self, kind: SfxKind) {
        let _ = self.tx.send(AudioCmd::Sfx(kind));
    }

    pub fn play_fanfare(&self, grand: bool) {
        let _ = self.tx.send(AudioCmd::Fanfare { grand });
    }

    pub fn set_roll_state(&self, speed: f32, radius: f32, grounded: bool, braking: bool) {
        self.params
            .roll_speed
            .store(speed.to_bits(), Ordering::Relaxed);
        self.params
            .roll_radius
            .store(radius.to_bits(), Ordering::Relaxed);
        self.params.grounded.store(grounded, Ordering::Relaxed);
        self.params.braking.store(braking, Ordering::Relaxed);
    }

    pub fn current_music_label(&self, mode: MusicMode) -> &str {
        if mode == MusicMode::CustomPlaylist
            && let Some(path) = self.custom_tracks.get(self.current_track_index)
        {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Custom Track")
        } else {
            "Resort Soundtrack"
        }
    }

    pub fn toggle_music_mode(&mut self, session: &mut GameSession) {
        self.custom_tracks = scan_tracks(CUSTOM_MUSIC_DIR);
        match session.music_mode {
            MusicMode::Soundtrack => {
                if self.custom_tracks.is_empty() {
                    session.status_toast = Some(("No files in assets/music/".to_string(), 2.8));
                    return;
                }
                session.music_mode = MusicMode::CustomPlaylist;
                self.current_track_index = 0;
                session.status_toast = Some((
                    format!(
                        "Music: {}",
                        self.current_music_label(MusicMode::CustomPlaylist)
                    ),
                    2.6,
                ));
            }
            MusicMode::CustomPlaylist => {
                session.music_mode = MusicMode::Soundtrack;
                session.status_toast = Some(("Music: Resort Soundtrack".to_string(), 2.4));
            }
        }
    }

    /// Advance the playlist after each track and remove files that fail to load.
    fn advance_playlist(&mut self, session: &mut GameSession) {
        while let Ok(status) = self.status_rx.try_recv() {
            // Ignore late reports about a track that was already replaced.
            if status.id() != self.track_id || session.music_mode != MusicMode::CustomPlaylist {
                continue;
            }
            self.apply_track_status(status, session);
        }
    }

    fn apply_track_status(&mut self, status: TrackStatus, session: &mut GameSession) {
        let failed = matches!(status, TrackStatus::Failed(_));
        if failed {
            if self.remove_current_track(session) {
                return;
            }
        } else {
            self.current_track_index += 1;
        }
        self.current_track_index %= self.custom_tracks.len().max(1);
        self.playing = None;
        if failed {
            session.status_toast = Some((
                format!(
                    "Music: {}",
                    self.current_music_label(MusicMode::CustomPlaylist)
                ),
                2.6,
            ));
        }
    }

    fn remove_current_track(&mut self, session: &mut GameSession) -> bool {
        if self.current_track_index < self.custom_tracks.len() {
            self.custom_tracks.remove(self.current_track_index);
        }
        if !self.custom_tracks.is_empty() {
            return false;
        }
        session.music_mode = MusicMode::Soundtrack;
        session.status_toast = Some(("No playable files in assets/music/".to_string(), 2.8));
        self.playing = None;
        true
    }

    fn sync_track(&mut self, state: AppState, session: &GameSession, distance: f32) {
        let path = match session.music_mode {
            MusicMode::Soundtrack => {
                self.soundtrack[music::slot(state, session.mode, distance)].as_ref()
            }
            MusicMode::CustomPlaylist => self.custom_tracks.get(self.current_track_index),
        };
        // Retain the procedural band for installations without a soundtrack.
        let synth = session.music_mode == MusicMode::Soundtrack
            && self.soundtrack.iter().all(Option::is_none);
        self.params
            .synth_music_enabled
            .store(synth, Ordering::Relaxed);
        if path != self.playing.as_ref() {
            self.playing = path.cloned();
            self.track_id = self.track_id.wrapping_add(1);
            let _ = self.load_tx.send(TrackRequest {
                id: self.track_id,
                path: self.playing.clone(),
                looped: session.music_mode == MusicMode::Soundtrack
                    || self.custom_tracks.len() == 1,
            });
        }
    }
}

/// Personal music uses the working directory, like the score file.
const CUSTOM_MUSIC_DIR: &str = "assets/music";

fn scan_tracks(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            if p.is_file() && matches!(lower.as_str(), "mp3" | "ogg" | "wav" | "flac") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Offline preview export for direct listening checks (`--export-audio-preview <path.wav>`).
pub fn export_audio_preview(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: SAMPLE_RATE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let tracks = music::soundtrack();
    let finale = tracks[4].as_ref().ok_or("Cannot find the finale track.")?;
    let (tx, rx) = unbounded();
    let mut source = CombinedSource::new(rx, unbounded().0, Arc::default());
    source.player.switch(Some(music::open(finale, true)?));
    let mut writer = hound::WavWriter::create(path, spec)?;
    render_preview(&mut writer, source, tx)?;
    writer.finalize()?;
    Ok(())
}

fn render_preview<W: std::io::Write + std::io::Seek>(
    writer: &mut hound::WavWriter<W>,
    mut source: CombinedSource,
    tx: Sender<AudioCmd>,
) -> Result<(), Box<dyn std::error::Error>> {
    source.params.grounded.store(true, Ordering::Relaxed);
    source
        .params
        .roll_radius
        .store(2.6_f32.to_bits(), Ordering::Relaxed);
    source
        .params
        .roll_speed
        .store(16.0_f32.to_bits(), Ordering::Relaxed);

    let total_secs = 12.0_f32;
    let total_samples = (total_secs * SAMPLE_RATE) as usize;

    let mut events = [
        (1.6, AudioCmd::Sfx(SfxKind::BystanderBonk)),
        (3.2, AudioCmd::Sfx(SfxKind::CarCrush)),
        (4.8, AudioCmd::Sfx(SfxKind::GlassShatter)),
        (6.4, AudioCmd::Sfx(SfxKind::WoodShatter)),
        (8.0, AudioCmd::Sfx(SfxKind::ConcreteCrumble)),
        (9.2, AudioCmd::Fanfare { grand: true }),
    ]
    .into_iter()
    .peekable();

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE;
        while let Some((_, cmd)) = events.next_if(|(at, _)| t >= *at) {
            let _ = tx.send(cmd);
        }

        for _ in 0..2 {
            let sample = source.next().ok_or("The preview audio ended early.")?;
            writer.write_sample((sample * 32767.0) as i16)?;
        }
    }

    Ok(())
}

fn sync_audio_params(
    state: Res<State<AppState>>,
    mut session: ResMut<GameSession>,
    stats: Res<RunStats>,
    mut engine: ResMut<AudioEngine>,
) {
    let paused = matches!(*state.get(), AppState::Paused);
    let in_menu = matches!(*state.get(), AppState::Menu | AppState::Report);
    let intensity = if in_menu { 0.18 } else { stats.intensity() };
    let music = if session.music_enabled {
        session.music_volume
    } else {
        0.0
    };
    let sound = if session.sound_enabled {
        session.sfx_volume
    } else {
        0.0
    };

    engine
        .params
        .music_vol
        .store(music.to_bits(), Ordering::Relaxed);
    engine
        .params
        .sfx_vol
        .store(sound.to_bits(), Ordering::Relaxed);
    engine
        .params
        .intensity
        .store(intensity.to_bits(), Ordering::Relaxed);
    engine.params.paused.store(paused, Ordering::Relaxed);

    if !engine.status_rx.is_empty() {
        engine.advance_playlist(&mut session);
    }
    engine.sync_track(*state.get(), &session, stats.distance_m);
}

pub struct GameAudioPlugin {
    pub silent: bool,
}

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AudioEngine::init(self.silent))
            .add_systems(PostUpdate, sync_audio_params);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ZONE_1_END, ZONE_3_END};

    #[test]
    fn pause_and_custom_music_do_not_restart_at_zone_boundaries() {
        let mut engine = AudioEngine::init(true);
        let (tx, rx) = unbounded();
        engine.load_tx = tx;
        engine.soundtrack = std::array::from_fn(|i| Some(PathBuf::from(format!("{i}.mp3"))));
        engine.custom_tracks.push("custom.wav".into());
        let mut session = GameSession::default();
        engine.sync_track(AppState::Menu, &session, 0.0);
        engine.sync_track(AppState::Playing, &session, 0.0);
        engine.sync_track(AppState::Paused, &session, 0.0);
        engine.sync_track(AppState::Playing, &session, 0.0);
        session.music_mode = MusicMode::CustomPlaylist;
        engine.sync_track(AppState::Playing, &session, ZONE_1_END);
        engine.sync_track(AppState::Playing, &session, ZONE_3_END);
        session.music_mode = MusicMode::Soundtrack;
        engine.sync_track(AppState::Playing, &session, ZONE_3_END);
        engine.sync_track(AppState::FinaleClimax, &session, ZONE_3_END);
        engine.sync_track(AppState::Report, &session, ZONE_3_END);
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
        let mut session = GameSession {
            music_mode: MusicMode::CustomPlaylist,
            ..default()
        };
        let step = |engine: &mut AudioEngine, session: &mut GameSession| {
            engine.advance_playlist(session);
            engine.sync_track(AppState::Playing, session, 0.0);
            load_rx.try_iter().last()
        };
        let first = step(&mut engine, &mut session).unwrap();
        assert_eq!(first.path, Some("a.wav".into()));
        assert!(!first.looped);
        status_tx.send(TrackStatus::Ended(first.id)).unwrap();
        // A repeated report for the replaced track must not skip a file.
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
        let stream = music::open(tracks[4].as_ref().unwrap(), true).unwrap();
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
}
