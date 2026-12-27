pub mod balkan_synth;
pub mod foley;

use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver, Sender};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::audio::balkan_synth::{soft_limit, BalkanBrassSynth, SAMPLE_RATE};
use crate::audio::foley::{FoleyMixer, SfxKind};
use crate::state::{AppState, GameSession, MusicMode, RunStats};

#[derive(Clone, Debug)]
pub enum AudioCmd {
    Sfx(SfxKind),
    Fanfare { grand: bool },
}

#[derive(Clone)]
struct SharedAudioParams {
    music_vol: Arc<AtomicU32>,
    sfx_vol: Arc<AtomicU32>,
    intensity: Arc<AtomicU32>,
    roll_speed: Arc<AtomicU32>,
    roll_radius: Arc<AtomicU32>,
    grounded: Arc<AtomicBool>,
    braking: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    synth_music_enabled: Arc<AtomicBool>,
}

impl SharedAudioParams {
    fn new() -> Self {
        Self {
            music_vol: Arc::new(AtomicU32::new(0.65_f32.to_bits())),
            sfx_vol: Arc::new(AtomicU32::new(0.85_f32.to_bits())),
            intensity: Arc::new(AtomicU32::new(0.20_f32.to_bits())),
            roll_speed: Arc::new(AtomicU32::new(0.0_f32.to_bits())),
            roll_radius: Arc::new(AtomicU32::new(1.0_f32.to_bits())),
            grounded: Arc::new(AtomicBool::new(false)),
            braking: Arc::new(AtomicBool::new(false)),
            paused: Arc::new(AtomicBool::new(false)),
            synth_music_enabled: Arc::new(AtomicBool::new(true)),
        }
    }
}

struct CombinedSource {
    synth: BalkanBrassSynth,
    foley: FoleyMixer,
    rx: Receiver<AudioCmd>,
    params: SharedAudioParams,
    channel_idx: usize,
    cached_r: f32,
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

        let (ml, mr) = if synth_on && !paused {
            self.synth.next_frame()
        } else {
            (0.0, 0.0)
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
    params: SharedAudioParams,
    _stream: Option<OutputStream>,
    _mixer_sink: Option<Sink>,
    custom_sink: Option<Sink>,
    pub custom_tracks: Vec<PathBuf>,
    pub current_track_index: usize,
    pub available: bool,
}

impl AudioEngine {
    pub fn init() -> Self {
        let (tx, rx) = unbounded();
        let params = SharedAudioParams::new();
        let custom_tracks = scan_custom_tracks("assets/music");

        let stream_res = OutputStream::try_default();
        match stream_res {
            Ok((stream, handle)) => {
                let mixer_sink = Sink::try_new(&handle).ok();
                if let Some(ref sink) = mixer_sink {
                    sink.append(CombinedSource {
                        synth: BalkanBrassSynth::new(),
                        foley: FoleyMixer::new(),
                        rx,
                        params: params.clone(),
                        channel_idx: 0,
                        cached_r: 0.0,
                    });
                }
                let custom_sink = Sink::try_new(&handle).ok();
                if let Some(ref cs) = custom_sink {
                    cs.set_volume(0.0);
                }
                Self {
                    tx,
                    params,
                    _stream: Some(stream),
                    _mixer_sink: mixer_sink,
                    custom_sink,
                    custom_tracks,
                    current_track_index: 0,
                    available: true,
                }
            }
            Err(_) => Self {
                tx,
                params,
                _stream: None,
                _mixer_sink: None,
                custom_sink: None,
                custom_tracks,
                current_track_index: 0,
                available: false,
            },
        }
    }

    pub fn play_sfx(&self, kind: SfxKind) {
        let _ = self.tx.send(AudioCmd::Sfx(kind));
    }

    pub fn play_fanfare(&self, grand: bool) {
        let _ = self.tx.send(AudioCmd::Fanfare { grand });
    }

    pub fn set_roll_state(&self, speed: f32, radius: f32, grounded: bool, braking: bool) {
        self.params.roll_speed.store(speed.to_bits(), Ordering::Relaxed);
        self.params.roll_radius.store(radius.to_bits(), Ordering::Relaxed);
        self.params.grounded.store(grounded, Ordering::Relaxed);
        self.params.braking.store(braking, Ordering::Relaxed);
    }

    pub fn current_music_label(&self, mode: MusicMode) -> String {
        match mode {
            MusicMode::BalkanBrass => "Balkan Brass Band".to_string(),
            MusicMode::CustomPlaylist => {
                if let Some(path) = self.custom_tracks.get(self.current_track_index) {
                    path.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Custom Track")
                        .to_string()
                } else {
                    "Balkan Brass Band".to_string()
                }
            }
        }
    }

    pub fn toggle_music_mode(&mut self, session: &mut GameSession) {
        self.custom_tracks = scan_custom_tracks("assets/music");
        match session.music_mode {
            MusicMode::BalkanBrass => {
                if self.custom_tracks.is_empty() {
                    session.status_toast = Some(("No files in assets/music/".to_string(), 2.8));
                    return;
                }
                session.music_mode = MusicMode::CustomPlaylist;
                self.current_track_index = 0;
                self.start_current_custom_track();
                session.status_toast = Some((
                    format!("Music: {}", self.current_music_label(MusicMode::CustomPlaylist)),
                    2.6,
                ));
            }
            MusicMode::CustomPlaylist => {
                session.music_mode = MusicMode::BalkanBrass;
                if let Some(ref cs) = self.custom_sink {
                    cs.stop();
                }
                session.status_toast = Some(("Music: Balkan Brass Band".to_string(), 2.4));
            }
        }
    }

    fn start_current_custom_track(&self) {
        let Some(ref sink) = self.custom_sink else {
            return;
        };
        sink.stop();
        let Some(path) = self.custom_tracks.get(self.current_track_index) else {
            return;
        };
        if let Ok(file) = File::open(path) {
            if let Ok(dec) = Decoder::new(BufReader::new(file)) {
                sink.append(dec.repeat_infinite());
                sink.play();
            }
        }
    }
}

fn scan_custom_tracks(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            if matches!(lower.as_str(), "mp3" | "ogg" | "wav" | "flac") {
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
    let mut writer = hound::WavWriter::create(path, spec)?;
    let mut synth = BalkanBrassSynth::new();
    let mut foley = FoleyMixer::new();
    foley.grounded = true;
    foley.roll_radius = 2.6;
    foley.roll_speed = 16.0;

    let total_secs = 12.0_f32;
    let total_samples = (total_secs * SAMPLE_RATE) as usize;

    let events: &[(f32, &str)] = &[
        (1.6, "bonk"),
        (3.2, "car"),
        (4.8, "glass"),
        (6.4, "wood"),
        (8.0, "concrete"),
        (9.2, "fanfare"),
    ];
    let mut next_ev = 0;

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE;
        // Ramp intensity smoothly from calm cruise (0.15) to wild combo peak (0.95).
        synth.intensity = 0.15 + 0.80 * (t / total_secs).clamp(0.0, 1.0);

        while next_ev < events.len() && t >= events[next_ev].0 {
            match events[next_ev].1 {
                "bonk" => foley.trigger(SfxKind::BystanderBonk),
                "car" => foley.trigger(SfxKind::CarCrush),
                "glass" => foley.trigger(SfxKind::GlassShatter),
                "wood" => foley.trigger(SfxKind::WoodShatter),
                "concrete" => foley.trigger(SfxKind::ConcreteCrumble),
                "fanfare" => synth.trigger_fanfare(true),
                _ => {}
            }
            next_ev += 1;
        }

        let (ml, mr) = synth.next_frame();
        let (sl, sr) = foley.next_frame();
        let l = soft_limit(ml * 0.72 + sl * 0.82);
        let r = soft_limit(mr * 0.72 + sr * 0.82);
        writer.write_sample((l * 32767.0) as i16)?;
        writer.write_sample((r * 32767.0) as i16)?;
    }

    writer.finalize()?;
    Ok(())
}

fn sync_audio_params(
    state: Res<State<AppState>>,
    session: Res<GameSession>,
    stats: Res<RunStats>,
    engine: Res<AudioEngine>,
) {
    let paused = matches!(*state.get(), AppState::Paused);
    let in_menu = matches!(*state.get(), AppState::Menu | AppState::Report);
    let intensity = if in_menu { 0.18 } else { stats.intensity() };

    engine
        .params
        .music_vol
        .store(session.music_volume.to_bits(), Ordering::Relaxed);
    engine
        .params
        .sfx_vol
        .store(session.sfx_volume.to_bits(), Ordering::Relaxed);
    engine
        .params
        .intensity
        .store(intensity.to_bits(), Ordering::Relaxed);
    engine.params.paused.store(paused, Ordering::Relaxed);

    let use_synth = session.music_mode == MusicMode::BalkanBrass || engine.custom_tracks.is_empty();
    engine
        .params
        .synth_music_enabled
        .store(use_synth, Ordering::Relaxed);

    if let Some(ref cs) = engine.custom_sink {
        if !use_synth && !paused {
            cs.set_volume(session.music_volume * 0.75);
        } else {
            cs.set_volume(0.0);
        }
    }
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AudioEngine::init())
            .add_systems(Update, sync_audio_params);
    }
}
