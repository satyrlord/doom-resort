mod balkan_synth;
mod foley;
mod music;
mod playlist;
mod settings;

pub use settings::{AudioAction, AudioSettings, MusicMode};

use bevy::prelude::*;
use crossbeam_channel::{Receiver, Sender, unbounded};
use rodio::{OutputStream, Sink, Source};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use crate::audio::balkan_synth::{BalkanBrassSynth, SAMPLE_RATE, soft_limit};
use crate::audio::foley::{FoleyMixer, SfxKind, YellKind};
use crate::view::caught::{CaughtGuest, RIDE_SECS, exposure};
use doom_resort::{
    GameSet,
    snowball::Snowball,
    state::{AppState, GameSession, RunStats, SmashSfxKind, SoundCue, WorldReset},
};

enum AudioCmd {
    Sfx(SfxKind),
    StartYell(YellKind),
    Fanfare { grand: bool },
    Track(u32, Option<music::Stream>),
}

/// A request for the playback thread. `id` ties later status reports to it.
struct TrackRequest {
    id: u32,
    path: Option<PathBuf>,
    looped: bool,
    mode: MusicMode,
}

impl TrackRequest {
    fn load(self, status: &Sender<TrackStatus>) -> Option<AudioCmd> {
        let decoded = self
            .path
            .map(|path| music::open(&path, self.looped))
            .transpose();
        let stream = match decoded {
            Ok(stream) => stream,
            Err(error) => {
                eprintln!("Cannot play the selected track. {error}");
                if self.mode == MusicMode::CustomPlaylist {
                    // Leave the outgoing track in the mixer while the playlist selects a replacement.
                    let _ = status.send(TrackStatus::Failed(self.id));
                    return None;
                }
                None
            }
        };
        Some(AudioCmd::Track(self.id, stream))
    }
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
    yell_exposure: AtomicU32,
    grounded: AtomicBool,
    braking: AtomicBool,
    paused: AtomicBool,
    synth_music_enabled: AtomicBool,
}

impl Default for SharedAudioParams {
    fn default() -> Self {
        let session = AudioSettings::default();
        Self {
            music_vol: AtomicU32::new(session.music_volume.to_bits()),
            sfx_vol: AtomicU32::new(session.sfx_volume.to_bits()),
            intensity: AtomicU32::new(0.20_f32.to_bits()),
            roll_speed: AtomicU32::new(0.0_f32.to_bits()),
            roll_radius: AtomicU32::new(1.0_f32.to_bits()),
            yell_exposure: AtomicU32::new(0),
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
    fn receive_commands(&mut self) {
        while let Ok(cmd) = self.rx.try_recv() {
            match cmd {
                AudioCmd::Sfx(kind) => self.foley.trigger(kind),
                AudioCmd::StartYell(kind) => self.foley.start_yell(kind),
                AudioCmd::Fanfare { grand } => self.synth.trigger_fanfare(grand),
                AudioCmd::Track(id, stream) => {
                    self.track_id = id;
                    self.player.switch(stream);
                }
            }
        }
    }

    fn music_frame(&mut self, paused: bool, synth_on: bool) -> (f32, f32) {
        if paused {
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
        }
    }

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

        self.receive_commands();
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

        let (ml, mr) = self.music_frame(paused, synth_on);
        let yell = f32::from_bits(self.params.yell_exposure.load(Ordering::Relaxed));
        let (sl, sr) = self.foley.next_frame(yell, paused);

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
struct AudioEngine {
    tx: Sender<AudioCmd>,
    load_tx: Sender<TrackRequest>,
    status_rx: Receiver<TrackStatus>,
    track_id: u32,
    soundtrack: [Option<PathBuf>; 5],
    playing: Option<PathBuf>,
    params: Arc<SharedAudioParams>,
    custom_folder: Option<PathBuf>,
    custom_tracks: Vec<PathBuf>,
    current_track_index: usize,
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
            custom_folder: (!cfg!(test)).then(|| PathBuf::from("assets/music")),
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

        let worker = std::thread::Builder::new()
            .name("doom-resort-audio".into())
            .spawn(move || {
                if let Err(error) = run_output(rx, mixer_tx, load_rx, status_tx, thread_params) {
                    eprintln!("Cannot start audio playback. {error}");
                }
            });
        if let Err(error) = worker {
            eprintln!("Cannot start the audio thread. {error}");
        }

        engine
    }

    fn play_sfx(&self, kind: SfxKind) {
        let _ = self.tx.send(AudioCmd::Sfx(kind));
    }

    fn play_fanfare(&self, grand: bool) {
        let _ = self.tx.send(AudioCmd::Fanfare { grand });
    }

    fn set_roll_state(&self, speed: f32, radius: f32, grounded: bool, braking: bool) {
        self.params
            .roll_speed
            .store(speed.to_bits(), Ordering::Relaxed);
        self.params
            .roll_radius
            .store(radius.to_bits(), Ordering::Relaxed);
        self.params.grounded.store(grounded, Ordering::Relaxed);
        self.params.braking.store(braking, Ordering::Relaxed);
    }
}

fn run_output(
    commands: Receiver<AudioCmd>,
    mixer: Sender<AudioCmd>,
    requests: Receiver<TrackRequest>,
    status: Sender<TrackStatus>,
    params: Arc<SharedAudioParams>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    sink.append(CombinedSource::new(commands, status.clone(), params));
    while let Ok(request) = requests.recv() {
        let request = requests.try_iter().last().unwrap_or(request);
        if let Some(command) = request.load(&status)
            && requests.is_empty()
            && mixer.send(command).is_err()
        {
            break;
        }
    }
    Ok(())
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
    let congress = tracks[4]
        .as_ref()
        .ok_or("Cannot find the Congress Square track.")?;
    let town = tracks[0].as_ref().ok_or("Cannot find the town track.")?;
    let (tx, rx) = unbounded();
    let mut source = CombinedSource::new(rx, unbounded().0, Arc::default());
    source.player.switch(Some(music::open(congress, true)?));
    let mut writer = hound::WavWriter::create(path, spec)?;
    render_preview(&mut writer, source, tx, music::open(town, true)?)?;
    writer.finalize()?;
    Ok(())
}

fn render_preview<W: std::io::Write + std::io::Seek>(
    writer: &mut hound::WavWriter<W>,
    mut source: CombinedSource,
    tx: Sender<AudioCmd>,
    town: music::Stream,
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

    let bonk = 0.8;
    let wee = 5.1;
    let wilhelm = 9.8;
    let mut events = [
        (bonk, AudioCmd::Sfx(SfxKind::BystanderBonk)),
        (bonk, AudioCmd::StartYell(YellKind::Regular)),
        (3.2, AudioCmd::Sfx(SfxKind::Smash(SmashSfxKind::Car))),
        (4.0, AudioCmd::Track(1, Some(town))),
        (4.8, AudioCmd::Sfx(SfxKind::Smash(SmashSfxKind::Glass))),
        (wee, AudioCmd::Sfx(SfxKind::BystanderBonk)),
        (wee, AudioCmd::StartYell(YellKind::Wee)),
        (6.4, AudioCmd::Sfx(SfxKind::Smash(SmashSfxKind::Wood))),
        (8.0, AudioCmd::Sfx(SfxKind::Smash(SmashSfxKind::Concrete))),
        (9.2, AudioCmd::Fanfare { grand: true }),
        (wilhelm, AudioCmd::Sfx(SfxKind::BystanderBonk)),
        (wilhelm, AudioCmd::StartYell(YellKind::Wilhelm)),
    ]
    .into_iter()
    .peekable();

    let mut caught_at = -RIDE_SECS;
    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE;
        while let Some((at, cmd)) = events.next_if(|(at, _)| t >= *at) {
            if matches!(cmd, AudioCmd::StartYell(_)) {
                caught_at = at;
            }
            let _ = tx.send(cmd);
        }
        // Roll the guest from the underside toward the chase camera at 16 m/s.
        let age = t - caught_at;
        let yell = if (0.0..RIDE_SECS).contains(&age) {
            exposure((age * 16.0 / 2.6 - 1.15).sin(), age / RIDE_SECS, false)
        } else {
            0.0
        };
        source
            .params
            .yell_exposure
            .store(yell.to_bits(), Ordering::Relaxed);
        for _ in 0..2 {
            let sample = source.next().ok_or("The preview audio ended early.")?;
            writer.write_sample((sample * 32767.0) as i16)?;
        }
    }

    Ok(())
}

fn reset_clears_toast(state: &Res<State<AppState>>, next: &NextState<AppState>) -> bool {
    *state.get() != AppState::Menu || state.is_changed() || !matches!(next, NextState::Unchanged)
}

fn tick_status_toast(settings: &mut ResMut<AudioSettings>, dt: f32, clear: bool) {
    if clear {
        if settings.status_toast.is_some() {
            settings.status_toast = None;
        }
    } else if settings.status_toast.is_some() {
        // Countdown ticks do not change the text or invalidate the HUD.
        let current = settings.bypass_change_detection();
        current.tick_toast(dt);
        if current.status_toast.is_none() {
            settings.set_changed();
        }
    }
}

fn update_audio_controls(
    (time, state, next): (Res<Time>, Res<State<AppState>>, Res<NextState<AppState>>),
    mut settings: ResMut<AudioSettings>,
    mut engine: ResMut<AudioEngine>,
    mut actions: EventReader<AudioAction>,
    mut resets: EventReader<WorldReset>,
) {
    let clear = resets.read().last().is_some() && reset_clears_toast(&state, &next);
    tick_status_toast(&mut settings, time.delta_secs(), clear);
    if !engine.status_rx.is_empty() {
        engine.advance_playlist(&mut settings);
    }
    let mut switched = false;
    for &action in actions.read() {
        if action == AudioAction::SwitchSource {
            if !switched {
                engine.toggle_music_mode(&mut settings);
                switched = true;
            }
        } else if action == AudioAction::Click {
            engine.play_sfx(SfxKind::UiClick);
        } else {
            settings.adjust(action);
        }
    }
}

fn sync_audio_params(
    state: Res<State<AppState>>,
    session: Res<GameSession>,
    settings: Res<AudioSettings>,
    stats: Res<RunStats>,
    ball: Query<&Snowball>,
    mut engine: ResMut<AudioEngine>,
) {
    let current = *state.get();
    let in_menu = matches!(current, AppState::Menu | AppState::Report);
    let intensity = if in_menu { 0.18 } else { stats.intensity() };
    let music = if settings.music_enabled {
        settings.music_volume
    } else {
        0.0
    };
    let sound = if settings.sound_enabled {
        settings.sfx_volume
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
    engine
        .params
        .paused
        .store(current == AppState::Paused, Ordering::Relaxed);
    if let Ok(ball) = ball.get_single() {
        engine.set_roll_state(
            ball.speed,
            ball.radius,
            current.in_run() && ball.grounded,
            ball.braking,
        );
    }
    engine.sync_track(current, session.mode, &settings, stats.distance_m);
}

// Alternate surprise and delight between the occasional Wilhelm screams.
struct YellRotation {
    until_wilhelm: u8,
    enjoying_ride: bool,
}

impl Default for YellRotation {
    fn default() -> Self {
        use rand::Rng;
        Self {
            until_wilhelm: rand::thread_rng().gen_range(0..=2),
            enjoying_ride: rand::random(),
        }
    }
}

impl YellRotation {
    fn next(&mut self) -> YellKind {
        use rand::Rng;
        if self.until_wilhelm == 0 {
            self.until_wilhelm = rand::thread_rng().gen_range(1..=3);
            return YellKind::Wilhelm;
        }
        self.until_wilhelm -= 1;
        self.enjoying_ride = !self.enjoying_ride;
        if self.enjoying_ride {
            YellKind::Wee
        } else {
            YellKind::Regular
        }
    }
}

fn sync_yell(
    state: Res<State<AppState>>,
    guest: Query<Ref<CaughtGuest>>,
    engine: Res<AudioEngine>,
    mut rotation: Local<YellRotation>,
) {
    let guest = guest.get_single().ok().filter(|_| state.get().in_run());
    let level = guest.as_ref().map_or(0.0, |guest| guest.exposure);
    engine
        .params
        .yell_exposure
        .store(level.to_bits(), Ordering::Relaxed);
    // The gap between two rides can be shorter than one audio buffer.
    if guest.is_some_and(|guest| guest.is_added()) {
        let _ = engine.tx.send(AudioCmd::StartYell(rotation.next()));
    }
}

fn play_cues(mut cues: EventReader<SoundCue>, engine: Res<AudioEngine>) {
    for &cue in cues.read() {
        let effect = match cue {
            SoundCue::Smash(kind) => SfxKind::Smash(kind),
            SoundCue::BystanderBonk => SfxKind::BystanderBonk,
            SoundCue::Hop => SfxKind::Hop,
            SoundCue::GroundSlam => SfxKind::GroundSlam,
            SoundCue::RamBurst => SfxKind::RamBurst,
            SoundCue::OversizeBounce => SfxKind::OversizeBounce,
            SoundCue::Fanfare { grand } => {
                engine.play_fanfare(grand);
                continue;
            }
        };
        engine.play_sfx(effect);
    }
}

pub struct GameAudioPlugin {
    pub silent: bool,
}

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AudioEngine::init(self.silent))
            .init_resource::<AudioSettings>()
            .add_event::<AudioAction>()
            .add_systems(
                Update,
                update_audio_controls
                    .after(GameSet::Reset)
                    .before(GameSet::Present),
            )
            .add_systems(OnEnter(AppState::Report), |engine: Res<AudioEngine>| {
                engine.play_sfx(SfxKind::ReceiptPrint)
            })
            .add_systems(
                PostUpdate,
                (sync_audio_params, sync_yell, play_cues).chain(),
            );
    }
}

#[cfg(test)]
mod tests;
