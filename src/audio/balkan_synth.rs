//! Real-time Balkan Gypsy Brass Band (fanfara / trubaci) synthesizer.
//!
//! Features D Hijaz / Phrygian Dominant and G Harmonic Minor harmonies,
//! 6 synthesized instruments (Helicon/Tuba, Baritone Horns, Lead Trumpet with
//! vibrato & grace-note triluri ornaments, Harmonized 2nd Trumpet, Accordion/Clarinet
//! counter-voice, and Tapan/Snare/Cymbal percussion), 3 rotating 16-bar melodic
//! sections, shared stereo Schroeder reverb, and one-shot brass fanfares.

use std::f32::consts::TAU;

pub const SAMPLE_RATE: f32 = 44_100.0;

#[inline]
fn midi_hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

/// Smooth soft-clipper guaranteeing output remains bounded and finite.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    (x * 0.92).tanh() * 0.94
}

/// Simple one-pole lowpass filter.
#[derive(Clone, Copy, Default)]
struct OnePole {
    z: f32,
}

impl OnePole {
    #[inline]
    fn lp(&mut self, x: f32, alpha: f32) -> f32 {
        self.z += alpha * (x - self.z);
        self.z
    }
}

/// State-variable bandpass filter for brass bell formant coloration.
#[derive(Clone, Copy, Default)]
struct BandPass {
    low: f32,
    band: f32,
}

impl BandPass {
    #[inline]
    fn process(&mut self, x: f32, cutoff_hz: f32, q_damp: f32) -> f32 {
        let f = (2.0 * (std::f32::consts::PI * cutoff_hz / SAMPLE_RATE).sin()).clamp(0.01, 0.95);
        self.low += f * self.band;
        let high = x - self.low - q_damp * self.band;
        self.band += f * high;
        self.band
    }
}

/// Tiny deterministic PRNG for snare/cymbal bursts inside the audio thread.
#[derive(Clone, Copy)]
struct NoiseRng {
    state: u32,
}

impl NoiseRng {
    fn new(seed: u32) -> Self {
        Self { state: seed.max(1) }
    }

    #[inline]
    fn next_bipolar(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

/// Compact Schroeder stereo reverb simulating a lively alpine valley brass hall.
struct StereoReverb {
    comb_l: [Vec<f32>; 4],
    comb_r: [Vec<f32>; 4],
    idx_l: [usize; 4],
    idx_r: [usize; 4],
    damp_l: [f32; 4],
    damp_r: [f32; 4],
    ap_l: [Vec<f32>; 2],
    ap_r: [Vec<f32>; 2],
    ap_idx_l: [usize; 2],
    ap_idx_r: [usize; 2],
}

impl StereoReverb {
    fn new() -> Self {
        let l_lens = [1557, 1617, 1491, 1422];
        let r_lens = [1580, 1640, 1514, 1445];
        let ap_lens_l = [225, 556];
        let ap_lens_r = [248, 579];
        Self {
            comb_l: l_lens.map(|n| vec![0.0; n]),
            comb_r: r_lens.map(|n| vec![0.0; n]),
            idx_l: [0; 4],
            idx_r: [0; 4],
            damp_l: [0.0; 4],
            damp_r: [0.0; 4],
            ap_l: ap_lens_l.map(|n| vec![0.0; n]),
            ap_r: ap_lens_r.map(|n| vec![0.0; n]),
            ap_idx_l: [0; 2],
            ap_idx_r: [0; 2],
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, wet: f32) -> (f32, f32) {
        let inp = (in_l + in_r) * 0.25;
        let mut acc_l = 0.0;
        let mut acc_r = 0.0;
        let fb = 0.72;
        let damp = 0.35;

        for i in 0..4 {
            let bl = &mut self.comb_l[i];
            let yl = bl[self.idx_l[i]];
            self.damp_l[i] = yl * (1.0 - damp) + self.damp_l[i] * damp;
            bl[self.idx_l[i]] = inp + self.damp_l[i] * fb;
            self.idx_l[i] = (self.idx_l[i] + 1) % bl.len();
            acc_l += yl;

            let br = &mut self.comb_r[i];
            let yr = br[self.idx_r[i]];
            self.damp_r[i] = yr * (1.0 - damp) + self.damp_r[i] * damp;
            br[self.idx_r[i]] = inp + self.damp_r[i] * fb;
            self.idx_r[i] = (self.idx_r[i] + 1) % br.len();
            acc_r += yr;
        }

        for i in 0..2 {
            let apl = &mut self.ap_l[i];
            let bl = apl[self.ap_idx_l[i]];
            let out_l = -acc_l + bl;
            apl[self.ap_idx_l[i]] = acc_l + bl * 0.5;
            self.ap_idx_l[i] = (self.ap_idx_l[i] + 1) % apl.len();
            acc_l = out_l;

            let apr = &mut self.ap_r[i];
            let br = apr[self.ap_idx_r[i]];
            let out_r = -acc_r + br;
            apr[self.ap_idx_r[i]] = acc_r + br * 0.5;
            self.ap_idx_r[i] = (self.ap_idx_r[i] + 1) % apr.len();
            acc_r = out_r;
        }

        (in_l + acc_l * wet * 0.36, in_r + acc_r * wet * 0.36)
    }
}

/// Active brass / reed note state.
#[derive(Clone, Copy, Default)]
struct ToneVoice {
    active: bool,
    note: f32,
    phase: f32,
    age: f32,
    dur: f32,
    vel: f32,
    scoop: f32,
    trill_dir: f32,
    lp: OnePole,
    bp: BandPass,
}

impl ToneVoice {
    fn trigger(&mut self, midi: f32, dur: f32, vel: f32, scoop: f32, trill_dir: f32) {
        self.active = true;
        self.note = midi;
        self.age = 0.0;
        self.dur = dur.max(0.03);
        self.vel = vel;
        self.scoop = scoop;
        self.trill_dir = trill_dir;
    }

    #[inline]
    fn env(&self, attack: f32, release: f32) -> f32 {
        if !self.active {
            return 0.0;
        }
        if self.age < attack {
            self.age / attack
        } else if self.age < self.dur {
            let t = (self.age - attack) / (self.dur - attack).max(0.001);
            1.0 - 0.16 * t
        } else {
            let r = (self.age - self.dur) / release.max(0.005);
            if r >= 1.0 {
                0.0
            } else {
                0.84 * (1.0 - r)
            }
        }
    }

    #[inline]
    fn advance(&mut self, dt: f32, release: f32) {
        if !self.active {
            return;
        }
        self.age += dt;
        if self.age > self.dur + release {
            self.active = false;
        }
    }
}

/// One-shot fanfare stab voice (tier up / palace collapse).
#[derive(Clone, Copy)]
struct FanfareState {
    active: bool,
    elapsed: f32,
    grand: bool,
    phases: [f32; 4],
    lp: OnePole,
}

impl Default for FanfareState {
    fn default() -> Self {
        Self {
            active: false,
            elapsed: 0.0,
            grand: false,
            phases: [0.0; 4],
            lp: OnePole::default(),
        }
    }
}

// Note encoding: (midi_note, harm_interval_semitones, duration_16ths, trill_flag)
// 0 = rest. Scale reference: D Hijaz (D, Eb, F#, G, A, Bb, C) + G minor colors.
const D3: u8 = 50;
const EB3: u8 = 51;
const FS3: u8 = 54;
const G3: u8 = 55;
const A3: u8 = 57;
const BB3: u8 = 58;
const C4: u8 = 60;
const D4: u8 = 62;
const EB4: u8 = 63;
const F4: u8 = 65;
const FS4: u8 = 66;
const G4: u8 = 67;
const A4: u8 = 69;
const BB4: u8 = 70;
const C5: u8 = 72;
const D5: u8 = 74;
const EB5: u8 = 75;
const FS5: u8 = 78;
const G5: u8 = 79;
const A5: u8 = 81;

// Tuba bass roots (16 bars per section, 2 steps per bar = 32 steps).
// D Hijaz (D, Eb, F#, G, A, Bb, C) & G Harmonic Minor cadence.
const BASS_A: [u8; 32] = [
    D3, A3, D3, A3, D3, EB3, D3, A3, // 1-4: D Hijaz stomp
    EB3, BB3, EB3, G3, D3, A3, D3, A3, // 5-8: Eb tension -> D home
    G3, D3, G3, D3, C4, G3, C4, G3, // 9-12: Gm -> Cm push
    EB3, BB3, D3, A3, A3, G3, FS3, A3, // 13-16: Balkan turnaround
];
const BASS_B: [u8; 32] = [
    G3, D3, G3, D3, G3, FS3, G3, D3, // 1-4: G minor cocek bounce
    EB3, BB3, EB3, BB3, D3, A3, D3, A3, // 5-8: Eb -> D7
    C4, G3, C4, G3, G3, D3, G3, D3, // 9-12: Cm -> Gm
    EB3, D3, A3, E_LOW, D3, EB3, FS3, A3, // 13-16: spicy cadence
];
const E_LOW: u8 = 52; // E3 passing tone in A7 turnaround

const BASS_C: [u8; 32] = [
    D3, A3, FS3, A3, G3, D3, G3, D3, // 1-4: triumphant brass climb
    EB3, BB3, EB3, BB3, D3, A3, D3, A3, // 5-8
    D3, FS3, A3, D3, G3, BB3, D3, G3, // 9-12
    C4, G3, EB3, BB3, A3, A3, D3, A3, // 13-16
];

// Chord roots for baritone off-beat horn stabs (3rd & 5th built on top).
// Tuples of 3 MIDI notes per bar (16 bars per section).
const CHORDS_A: [[u8; 3]; 16] = [
    [D4, FS4, A4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [EB4, G4, BB4],
    [EB4, G4, BB4],
    [EB4, G4, BB4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [C4, EB4, G4],
    [C4, EB4, G4],
    [EB4, G4, BB4],
    [D4, FS4, A4],
    [A3, CS4, G4],
    [D4, FS4, A4],
];
const CS4: u8 = 61;

const CHORDS_B: [[u8; 3]; 16] = [
    [G4, BB4, D5],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [EB4, G4, BB4],
    [EB4, G4, BB4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [C4, EB4, G4],
    [C4, EB4, G4],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [EB4, G4, BB4],
    [A3, CS4, G4],
    [D4, FS4, A4],
    [A3, CS4, G4],
];

const CHORDS_C: [[u8; 3]; 16] = [
    [D4, FS4, A4],
    [D4, FS4, A4],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [EB4, G4, BB4],
    [EB4, G4, BB4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [D4, FS4, A4],
    [G4, BB4, D5],
    [G4, BB4, D5],
    [C4, EB4, G4],
    [EB4, G4, BB4],
    [A3, CS4, G4],
    [D4, FS4, A4],
];

// Melodic patterns: 8 bars x 8 eighth-notes per half-section (64 eighth-notes = 8 bars, repeated
// with variation for 16 bars!). Each entry: (lead_note, harmony_offset_semitones, trill).
// Use 0 for rest.
const MELODY_A1: [(u8, i8, bool); 32] = [
    // Festive Romanian fanfara resort promenade in D Hijaz
    (A4, -4, false),
    (BB4, -3, false),
    (A4, -4, true),
    (G4, -4, false),
    (FS4, -4, false),
    (G4, -4, false),
    (A4, -4, false),
    (0, 0, false),
    (A4, -4, false),
    (D5, -4, true),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (G4, -4, false),
    (FS4, -4, false),
    (0, 0, false),
    (EB4, -3, false),
    (G4, -4, false),
    (BB4, -3, true),
    (A4, -4, false),
    (G4, -4, false),
    (FS4, -4, false),
    (EB4, -3, false),
    (D4, -4, false),
    (FS4, -4, false),
    (A4, -4, false),
    (G4, -4, true),
    (FS4, -4, false),
    (D4, -4, false),
    (0, 0, false),
    (FS4, -4, false),
    (G4, -4, false),
];
const MELODY_A2: [(u8, i8, bool); 32] = [
    (G4, -4, false),
    (BB4, -3, false),
    (D5, -3, true),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (G4, -4, false),
    (0, 0, false),
    (C5, -3, false),
    (EB5, -3, true),
    (D5, -3, false),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (G4, -4, false),
    (0, 0, false),
    (BB4, -3, false),
    (G4, -4, false),
    (EB4, -3, false),
    (G4, -4, false),
    (FS4, -4, true),
    (A4, -4, false),
    (D5, -4, false),
    (0, 0, false),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, true),
    (G4, -4, false),
    (FS4, -4, false),
    (EB4, -3, false),
    (D4, -4, false),
    (0, 0, false),
];

const MELODY_B1: [(u8, i8, bool); 32] = [
    // Bouncy syncopated cocek romp
    (D5, -3, true),
    (0, 0, false),
    (BB4, -3, false),
    (D5, -3, false),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (G4, -4, false),
    (G4, -4, false),
    (BB4, -3, true),
    (A4, -4, false),
    (G4, -4, false),
    (FS4, -4, false),
    (G4, -4, false),
    (A4, -4, false),
    (0, 0, false),
    (EB5, -3, true),
    (D5, -3, false),
    (C5, -4, false),
    (BB4, -3, false),
    (G4, -4, false),
    (BB4, -3, false),
    (EB5, -3, false),
    (0, 0, false),
    (D5, -4, true),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (FS4, -4, false),
    (A4, -4, false),
    (D5, -4, false),
    (0, 0, false),
];
const MELODY_B2: [(u8, i8, bool); 32] = [
    (C5, -3, false),
    (EB5, -3, true),
    (D5, -3, false),
    (C5, -4, false),
    (G4, -4, false),
    (C5, -3, false),
    (EB5, -3, false),
    (0, 0, false),
    (D5, -3, true),
    (BB4, -3, false),
    (G4, -4, false),
    (BB4, -3, false),
    (D5, -3, false),
    (0, 0, false),
    (BB4, -3, false),
    (A4, -4, false),
    (G4, -4, false),
    (EB4, -3, false),
    (F4, -3, false),
    (G4, -4, false),
    (A4, -4, true),
    (G4, -4, false),
    (FS4, -4, false),
    (EB4, -3, false),
    (D4, -4, false),
    (FS4, -4, false),
    (A4, -4, true),
    (CS4 + 12, -4, false),
    (D5, -4, false),
    (0, 0, false),
    (A4, -4, false),
    (0, 0, false),
];

const MELODY_C1: [(u8, i8, bool); 32] = [
    // Soaring high-register fanfare climax!
    (D5, -4, true),
    (FS5, -4, false),
    (A5, -4, true),
    (G5, -4, false),
    (FS5, -4, false),
    (D5, -4, false),
    (A4, -4, false),
    (0, 0, false),
    (G5, -3, true),
    (D5, -3, false),
    (BB4, -3, false),
    (D5, -3, false),
    (G5, -3, false),
    (0, 0, false),
    (FS5, -4, false),
    (D5, -4, false),
    (EB5, -3, true),
    (G5, -3, false),
    (EB5, -3, false),
    (BB4, -3, false),
    (D5, -4, true),
    (FS5, -4, false),
    (D5, -4, false),
    (A4, -4, false),
    (FS4, -4, false),
    (A4, -4, false),
    (D5, -4, false),
    (FS5, -4, true),
    (G5, -4, false),
    (FS5, -4, false),
    (D5, -4, false),
    (0, 0, false),
];
const MELODY_C2: [(u8, i8, bool); 32] = [
    (A5, -4, true),
    (G5, -4, false),
    (FS5, -4, false),
    (EB5, -3, false),
    (D5, -4, false),
    (FS5, -4, false),
    (A5, -4, false),
    (0, 0, false),
    (G5, -3, false),
    (FS5, -4, false),
    (EB5, -3, false),
    (D5, -4, false),
    (BB4, -3, true),
    (D5, -3, false),
    (G5, -3, false),
    (0, 0, false),
    (EB5, -3, true),
    (D5, -3, false),
    (C5, -4, false),
    (BB4, -3, false),
    (A4, -4, false),
    (BB4, -3, false),
    (C5, -4, false),
    (EB5, -3, false),
    (D5, -4, true),
    (A4, -4, false),
    (FS4, -4, false),
    (A4, -4, false),
    (D5, -4, true),
    (0, 0, false),
    (A5, -4, false),
    (0, 0, false),
];

pub struct BalkanBrassSynth {
    sample_pos: u64,
    step_accum: f32,
    sixteenth_index: u64,
    pub intensity: f32,
    smoothed_intensity: f32,

    tuba: ToneVoice,
    horn: [ToneVoice; 3],
    lead: ToneVoice,
    harm: ToneVoice,
    reed: ToneVoice,

    kick_age: f32,
    kick_phase: f32,
    snare_age: f32,
    snare_accent: f32,
    snare_lp: OnePole,
    cym_age: f32,
    cym_lp: OnePole,

    fanfare: FanfareState,
    reverb: StereoReverb,
    rng: NoiseRng,
}

impl Default for BalkanBrassSynth {
    fn default() -> Self {
        Self::new()
    }
}

impl BalkanBrassSynth {
    pub fn new() -> Self {
        Self {
            sample_pos: 0,
            step_accum: 0.0,
            sixteenth_index: 0,
            intensity: 0.2,
            smoothed_intensity: 0.2,
            tuba: ToneVoice::default(),
            horn: [ToneVoice::default(); 3],
            lead: ToneVoice::default(),
            harm: ToneVoice::default(),
            reed: ToneVoice::default(),
            kick_age: 10.0,
            kick_phase: 0.0,
            snare_age: 10.0,
            snare_accent: 1.0,
            snare_lp: OnePole::default(),
            cym_age: 10.0,
            cym_lp: OnePole::default(),
            fanfare: FanfareState::default(),
            reverb: StereoReverb::new(),
            rng: NoiseRng::new(1984_0214),
        }
    }

    pub fn trigger_fanfare(&mut self, grand: bool) {
        self.fanfare.active = true;
        self.fanfare.elapsed = 0.0;
        self.fanfare.grand = grand;
    }

    /// Rich brassy oscillator using band-limited harmonic sum (warm, punchy, never buzzy harsh).
    #[inline]
    fn brass_wave(phase: f32, brightness: f32) -> f32 {
        let p = phase * TAU;
        let h1 = p.sin();
        let h2 = (p * 2.0).sin() * (0.48 + 0.16 * brightness);
        let h3 = (p * 3.0).sin() * (0.34 + 0.20 * brightness);
        let h4 = (p * 4.0).sin() * (0.20 + 0.16 * brightness);
        let h5 = (p * 5.0).sin() * (0.10 + 0.12 * brightness);
        let h6 = (p * 6.0).sin() * (0.04 + 0.07 * brightness);
        (h1 + h2 + h3 + h4 + h5 + h6) * 0.48
    }

    /// Hollow woody clarinet/accordion reed tone (odd harmonics dominant).
    #[inline]
    fn reed_wave(phase: f32) -> f32 {
        let p = phase * TAU;
        (p.sin() * 0.65 + (p * 3.0).sin() * 0.30 + (p * 5.0).sin() * 0.14 + (p * 2.0).sin() * 0.08)
            * 0.85
    }

    fn on_sixteenth(&mut self, step_dur: f32) {
        let step = self.sixteenth_index;
        let section = ((step / 256) % 3) as usize;
        let bar_in_sec = ((step / 16) % 16) as usize;
        let pos = (step % 16) as usize;
        let inten = self.smoothed_intensity;

        let bass_arr = match section {
            0 => &BASS_A,
            1 => &BASS_B,
            _ => &BASS_C,
        };
        let chord_arr = match section {
            0 => &CHORDS_A,
            1 => &CHORDS_B,
            _ => &CHORDS_C,
        };

        // 1. Helicon / Tuba: oom-pah hora + syncopated Balkan pickup.
        if pos == 0 || pos == 8 {
            let root_idx = bar_in_sec * 2 + if pos == 8 { 1 } else { 0 };
            let note = bass_arr[root_idx] as f32 - 12.0; // Deep punchy tuba octave
            self.tuba.trigger(note, step_dur * 3.8, 0.92, -0.35, 0.0);
        } else if pos == 14 && inten > 0.35 {
            // Syncopated Balkan turnaround bass pickup
            let next_bar = (bar_in_sec + 1) % 16;
            let note = bass_arr[next_bar * 2] as f32 - 13.0;
            self.tuba.trigger(note, step_dur * 1.4, 0.65, 0.0, 0.0);
        }

        // 2. Baritone/Tenor horns: crisp offbeat stabs + cocek syncopation.
        let horn_hit = pos == 4 || pos == 12 || (inten > 0.45 && pos == 10);
        if horn_hit {
            let chord = chord_arr[bar_in_sec];
            let vel = if pos == 10 { 0.46 } else { 0.68 + 0.16 * inten };
            for i in 0..3 {
                self.horn[i].trigger(chord[i] as f32 - 12.0, step_dur * 1.65, vel, -0.15, 0.0);
            }
        }

        // 3. Lead & Harmonized 2nd Trumpet (eighth-note grid: pos % 2 == 0).
        if pos.is_multiple_of(2) {
            let eighth = (bar_in_sec * 8 + pos / 2) % 64;
            let (lead_m, harm_off, trill) = match (section, eighth < 32) {
                (0, true) => MELODY_A1[eighth],
                (0, false) => MELODY_A2[eighth - 32],
                (1, true) => MELODY_B1[eighth],
                (1, false) => MELODY_B2[eighth - 32],
                (_, true) => MELODY_C1[eighth],
                (_, false) => MELODY_C2[eighth - 32],
            };
            if lead_m > 0 {
                let dur = if trill {
                    step_dur * 2.6
                } else {
                    step_dur * 1.8
                };
                let scoop = if trill { -0.95 } else { -0.52 };
                let trill_dir = if trill { 1.0 } else { 0.0 };
                self.lead
                    .trigger(lead_m as f32, dur, 0.94, scoop, trill_dir);
                if inten > 0.22 {
                    let h_vel = ((inten - 0.22) / 0.50).clamp(0.0, 1.0) * 0.80;
                    self.harm.trigger(
                        (lead_m as i8 + harm_off) as f32,
                        dur,
                        h_vel,
                        scoop * 0.75,
                        0.0,
                    );
                }
            }
        }

        // 4. Accordion / Clarinet rapid Balkan arpeggiated fills.
        if pos % 2 == 1 || inten > 0.55 {
            let chord = chord_arr[bar_in_sec];
            let arp_idx = (pos + bar_in_sec) % 3;
            let r_note = chord[arp_idx] as f32 + if pos >= 12 { 12.0 } else { 0.0 };
            let r_vel = (0.34 + 0.30 * inten) * if pos % 2 == 1 { 0.85 } else { 0.55 };
            self.reed.trigger(r_note, step_dur * 0.85, r_vel, 0.0, 0.0);
        }

        // 5. Tapan (Davul) booming bass drum + crisp marching snare + cymbal splash.
        // Balkan 2/4 hora / cocek groove: strong beat 1 & 2 + syncopated snare roll!
        if pos == 0 || pos == 8 || (pos == 14 && bar_in_sec % 2 == 1) {
            self.kick_age = 0.0;
        }
        if pos == 4 || pos == 12 || pos == 6 || (pos == 15 && inten > 0.25) {
            self.snare_age = 0.0;
            self.snare_accent = if pos == 4 || pos == 12 {
                0.85 + 0.15 * inten
            } else {
                0.38 + 0.25 * inten
            };
        }
        if pos == 0 && (bar_in_sec == 0 || bar_in_sec == 8) {
            self.cym_age = 0.0;
        }

        self.sixteenth_index = self.sixteenth_index.wrapping_add(1);
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / SAMPLE_RATE;
        // Smooth tempo & intensity ramp (114 BPM calm -> 134 BPM peak combo!)
        self.smoothed_intensity +=
            (self.intensity.clamp(0.0, 1.0) - self.smoothed_intensity) * 0.00025;
        let bpm = 114.0 + 20.0 * self.smoothed_intensity;
        let step_dur = 60.0 / (bpm * 4.0); // 16th-note duration

        self.step_accum += dt;
        if self.step_accum >= step_dur {
            self.step_accum -= step_dur;
            self.on_sixteenth(step_dur);
        }

        let t = self.sample_pos as f32 * dt;
        self.sample_pos = self.sample_pos.wrapping_add(1);

        let mut left = 0.0_f32;
        let mut right = 0.0_f32;

        // 1. Helicon / Tuba (center)
        if self.tuba.active {
            let env = self.tuba.env(0.012, 0.055);
            let scoop = self.tuba.scoop * (-self.tuba.age * 38.0).exp();
            let hz = midi_hz(self.tuba.note + scoop);
            self.tuba.phase = (self.tuba.phase + hz * dt).fract();
            let raw = Self::brass_wave(self.tuba.phase, 0.22);
            let filtered = self.tuba.lp.lp(raw, 0.14) * env * self.tuba.vel * 0.34;
            left += filtered;
            right += filtered;
            self.tuba.advance(dt, 0.055);
        }

        // 2. Baritone Horns (stereo pair spread left/right)
        for (i, h) in self.horn.iter_mut().enumerate() {
            if h.active {
                let env = h.env(0.010, 0.04);
                let hz = midi_hz(h.note + h.scoop * (-h.age * 45.0).exp());
                h.phase = (h.phase + hz * dt).fract();
                let raw = Self::brass_wave(h.phase, 0.55);
                let f = h.bp.process(raw, 920.0 + i as f32 * 260.0, 0.55) * 0.8
                    + h.lp.lp(raw, 0.28) * 0.45;
                let s = f * env * h.vel * 0.105;
                let pan = match i {
                    0 => -0.55,
                    1 => 0.10,
                    _ => 0.55,
                };
                left += s * (0.5 - pan * 0.4);
                right += s * (0.5 + pan * 0.4);
                h.advance(dt, 0.04);
            }
        }

        // 3. Lead Trumpet (vibrato + crisp brass attack + Balkan triluri ornaments, slightly right)
        if self.lead.active {
            let env = self.lead.env(0.009, 0.05);
            let scoop = self.lead.scoop * (-self.lead.age * 46.0).exp();
            let vib = (t * TAU * 5.8).sin() * 0.17 * (self.lead.age * 4.5).clamp(0.0, 1.0);
            let trill = if self.lead.trill_dir > 0.0 && self.lead.age < 0.11 {
                if ((self.lead.age * 38.0) as i32) % 2 == 0 {
                    1.0
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let hz = midi_hz(self.lead.note + scoop + vib + trill);
            self.lead.phase = (self.lead.phase + hz * dt).fract();
            let bite = (-self.lead.age * 28.0).exp();
            let raw = Self::brass_wave(
                self.lead.phase,
                0.88 + 0.18 * self.smoothed_intensity + 0.35 * bite,
            );
            let lip_puff = self.rng.next_bipolar() * (-self.lead.age * 95.0).exp() * 0.14;
            let cutoff = 1200.0 + 720.0 * (1.0 - (-self.lead.age * 32.0).exp());
            let formed = self.lead.bp.process(raw + lip_puff, cutoff, 0.44) * 0.76
                + self.lead.lp.lp(raw, 0.44) * 0.50;
            let s = formed * env * self.lead.vel * 0.27;
            left += s * 0.38;
            right += s * 0.70;
            self.lead.advance(dt, 0.05);
        }

        // 4. Harmonized 2nd Trumpet (slightly left)
        if self.harm.active {
            let env = self.harm.env(0.013, 0.05);
            let scoop = self.harm.scoop * (-self.harm.age * 40.0).exp();
            let vib = (t * TAU * 5.2 + 1.1).sin() * 0.12;
            let hz = midi_hz(self.harm.note + scoop + vib);
            self.harm.phase = (self.harm.phase + hz * dt).fract();
            let raw = Self::brass_wave(self.harm.phase, 0.68);
            let formed =
                self.harm.bp.process(raw, 1450.0, 0.52) * 0.68 + self.harm.lp.lp(raw, 0.36) * 0.48;
            let s = formed * env * self.harm.vel * 0.20;
            left += s * 0.66;
            right += s * 0.38;
            self.harm.advance(dt, 0.05);
        }

        // 5. Accordion / Clarinet counter-voice (left-center)
        if self.reed.active {
            let env = self.reed.env(0.008, 0.03);
            let hz = midi_hz(self.reed.note);
            self.reed.phase = (self.reed.phase + hz * dt).fract();
            let raw = Self::reed_wave(self.reed.phase);
            let s = self.reed.lp.lp(raw, 0.34) * env * self.reed.vel * 0.12;
            left += s * 0.62;
            right += s * 0.42;
            self.reed.advance(dt, 0.03);
        }

        // 6. Tapan / Davul (booming bass drum)
        if self.kick_age < 0.26 {
            let pitch = 48.0 + 108.0 * (-self.kick_age * 28.0).exp();
            self.kick_phase = (self.kick_phase + pitch * dt).fract();
            let body = (self.kick_phase * TAU).sin() * (-self.kick_age * 11.5).exp();
            let slap = self.rng.next_bipolar() * (-self.kick_age * 70.0).exp() * 0.22;
            let s = (body * 0.42 + slap) * (0.72 + 0.28 * self.smoothed_intensity);
            left += s;
            right += s;
            self.kick_age += dt;
        }

        // Marching snare
        if self.snare_age < 0.13 {
            let noise = self.rng.next_bipolar();
            let hp = noise - self.snare_lp.lp(noise, 0.18);
            let s = hp * (-self.snare_age * 32.0).exp() * self.snare_accent * 0.16;
            left += s * 0.48;
            right += s * 0.56;
            self.snare_age += dt;
        }

        // Brass cymbal splash on phrase turnarounds (kept crisp and airy)
        if self.cym_age < 0.48 {
            let noise = self.rng.next_bipolar();
            let hp = noise - self.cym_lp.lp(noise, 0.28);
            let s =
                hp * (-self.cym_age * 7.2).exp() * 0.055 * (0.5 + 0.5 * self.smoothed_intensity);
            left += s * 0.58;
            right += s * 0.48;
            self.cym_age += dt;
        }

        let fanfare = self.next_fanfare_sample();
        let (rev_l, rev_r) = self.reverb.process(left + fanfare, right + fanfare, 0.42);
        (soft_limit(rev_l), soft_limit(rev_r))
    }

    /// Play event cues without advancing the backing band.
    pub fn next_fanfare_sample(&mut self) -> f32 {
        if self.fanfare.active {
            let f = &mut self.fanfare;
            let dt = 1.0 / SAMPLE_RATE;
            let t = f.elapsed;
            let total = if f.grand { 1.45 } else { 0.65 };
            let notes = [62.0, 66.0, 69.0, 74.0];
            let mut sum = 0.0;
            for (i, &n) in notes.iter().enumerate() {
                let onset = i as f32 * if f.grand { 0.10 } else { 0.065 };
                if f.elapsed >= onset {
                    let age = f.elapsed - onset;
                    let env =
                        (age / 0.015).min(1.0) * (-age * if f.grand { 2.2 } else { 4.2 }).exp();
                    let hz = midi_hz(n + (t * TAU * 5.8).sin() * 0.12);
                    f.phases[i] = (f.phases[i] + hz * dt).fract();
                    sum += Self::brass_wave(f.phases[i], 0.9) * env * 0.16;
                }
            }
            let out = f.lp.lp(sum, 0.45);
            f.elapsed += dt;
            if f.elapsed >= total {
                f.active = false;
            }
            out
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synth_renders_bounded_nonzero_audio_and_responds_to_intensity() {
        let mut s_calm = BalkanBrassSynth::new();
        s_calm.intensity = 0.1;
        let mut s_hot = BalkanBrassSynth::new();
        s_hot.intensity = 0.95;

        let n = (SAMPLE_RATE * 4.0) as usize;
        let mut peak = 0.0_f32;
        let mut sum_sq_calm = 0.0_f32;
        let mut sum_sq_hot = 0.0_f32;

        for _ in 0..n {
            let (l1, r1) = s_calm.next_frame();
            let (l2, r2) = s_hot.next_frame();
            assert!(l1.is_finite() && r1.is_finite() && l2.is_finite() && r2.is_finite());
            peak = peak.max(l1.abs()).max(r1.abs()).max(l2.abs()).max(r2.abs());
            sum_sq_calm += l1 * l1 + r1 * r1;
            sum_sq_hot += l2 * l2 + r2 * r2;
        }
        let rms_calm = (sum_sq_calm / (n as f32 * 2.0)).sqrt();
        let rms_hot = (sum_sq_hot / (n as f32 * 2.0)).sqrt();
        assert!(peak <= 0.98, "peak exceeded bound: {peak}");
        assert!(rms_calm > 0.03, "calm RMS too quiet: {rms_calm}");
        assert!(
            rms_hot > rms_calm * 1.05,
            "expected higher intensity RMS: calm={rms_calm}, hot={rms_hot}"
        );
    }
}
