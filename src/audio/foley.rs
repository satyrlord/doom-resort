//! Rolling snow, passenger yells and one-shot sound effects.

use std::f32::consts::TAU;

use super::NoiseRng;
use doom_resort::state::SmashSfxKind;
const DT: f32 = 1.0 / SAMPLE_RATE;

use super::balkan_synth::{SAMPLE_RATE, soft_limit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    Smash(SmashSfxKind),
    BystanderBonk,
    Hop,
    GroundSlam,
    RamBurst,
    OversizeBounce,
    UiClick,
    ReceiptPrint,
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    kind: SfxKind,
    variant: u8,
    age: f32,
    dur: f32,
    phase: f32,
    phase2: f32,
    lp: f32,
    lp2: f32,
    shimmer: [f32; 6],
    shimmer_f: [f32; 6],
}

impl SfxKind {
    fn duration(self) -> f32 {
        match self {
            Self::Smash(material) => smash_duration(material),
            Self::BystanderBonk => 0.42,
            Self::Hop => 0.28,
            Self::GroundSlam => 0.65,
            Self::RamBurst => 0.52,
            Self::OversizeBounce => 0.36,
            Self::UiClick => 0.07,
            Self::ReceiptPrint => 0.85,
        }
    }
}

fn smash_duration(material: SmashSfxKind) -> f32 {
    match material {
        SmashSfxKind::Wood => 0.38,
        SmashSfxKind::Glass => 0.58,
        SmashSfxKind::Concrete => 0.72,
        SmashSfxKind::Car => 0.68,
        SmashSfxKind::Tree => 0.50,
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            kind: SfxKind::UiClick,
            variant: 0,
            age: 0.0,
            dur: 0.1,
            phase: 0.0,
            phase2: 0.0,
            lp: 0.0,
            lp2: 0.0,
            shimmer: [0.0; 6],
            shimmer_f: [0.0; 6],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum YellKind {
    #[default]
    Regular,
    Wilhelm,
    Wee,
}

#[derive(Default)]
struct Yell {
    clips: [Vec<i16>; 3],
    kind: YellKind,
    cursor: usize,
    level: f32,
    filtered: f32,
}

impl Yell {
    fn load() -> Self {
        let clips = [
            include_bytes!("../../assets/sfx/bystander-yell.wav").as_slice(),
            include_bytes!("../../assets/sfx/wilhelm-scream.wav").as_slice(),
            include_bytes!("../../assets/sfx/bystander-wee.wav").as_slice(),
        ]
        .map(|wav| {
            let reader = hound::WavReader::new(wav).expect("valid embedded yell");
            let spec = reader.spec();
            assert_eq!((spec.channels, spec.sample_rate), (1, SAMPLE_RATE as u32));
            reader
                .into_samples()
                .collect::<Result<_, _>>()
                .expect("16-bit yell samples")
        });
        Self {
            clips,
            ..Self::default()
        }
    }

    fn sample(&mut self, exposure: f32, paused: bool) -> f32 {
        if paused || exposure <= 0.0 {
            return 0.0;
        }
        let Some(&sample) = self.clips[self.kind as usize].get(self.cursor) else {
            return 0.0;
        };
        self.cursor += 1;
        // Smooth the game's frame steps and roll off treble behind the snow.
        self.level += 0.003 * (exposure - self.level);
        let cutoff = 0.045 + 0.72 * self.level;
        self.filtered += cutoff * (f32::from(sample) / 32768.0 - self.filtered);
        self.filtered * self.level * 1.65
    }
}

pub struct FoleyMixer {
    yell: Yell,
    voices: [Voice; 24],
    next_slot: usize,
    rng: NoiseRng,
    // Rolling snow bed state
    roll_lp: f32,
    roll_lp_hi: f32,
    roll_rumble_phase: f32,
    brake_lp: f32,
    pub roll_speed: f32,
    pub roll_radius: f32,
    pub grounded: bool,
    pub braking: bool,
    pub sfx_gain: f32,
}

impl Default for FoleyMixer {
    fn default() -> Self {
        Self::new()
    }
}

impl FoleyMixer {
    pub fn new() -> Self {
        Self {
            yell: Yell::load(),
            voices: [Voice::default(); 24],
            next_slot: 0,
            rng: NoiseRng::new(0x1984_CAFE),
            roll_lp: 0.0,
            roll_lp_hi: 0.0,
            roll_rumble_phase: 0.0,
            brake_lp: 0.0,
            roll_speed: 0.0,
            roll_radius: 1.0,
            grounded: false,
            braking: false,
            sfx_gain: 0.85,
        }
    }

    pub(super) fn start_yell(&mut self, kind: YellKind) {
        self.yell.kind = kind;
        self.yell.cursor = 0;
        self.yell.level = 0.0;
        self.yell.filtered = 0.0;
    }

    pub fn trigger(&mut self, kind: SfxKind) {
        let slot = self.next_slot;
        self.next_slot = (self.next_slot + 1) % self.voices.len();

        let variant = match kind {
            SfxKind::Smash(SmashSfxKind::Wood) | SfxKind::BystanderBonk => {
                (self.rng.next_u32() % 3) as u8
            }
            SfxKind::Smash(SmashSfxKind::Car) => (self.rng.next_u32() % 2) as u8,
            _ => 0,
        };

        let mut shimmer_f = [0.0; 6];
        if kind == SfxKind::Smash(SmashSfxKind::Glass) {
            for f in shimmer_f.iter_mut() {
                *f = 2200.0 + self.rng.unipolar() * 5200.0;
            }
        }

        self.voices[slot] = Voice {
            active: true,
            kind,
            variant,
            dur: kind.duration(),
            shimmer_f,
            ..Voice::default()
        };
    }

    fn roll(&mut self) -> (f32, f32) {
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;

        if self.grounded && self.roll_speed > 0.5 {
            let spd_norm = (self.roll_speed / 28.0).clamp(0.0, 1.0);
            let rad_norm = ((self.roll_radius - 0.9) / 5.5).clamp(0.0, 1.0);
            let white = self.rng.bipolar();
            self.roll_lp += 0.085 * (white - self.roll_lp);
            self.roll_lp_hi += 0.34 * (white - self.roll_lp_hi);
            let snow_hiss = (self.roll_lp_hi - self.roll_lp) * spd_norm * 0.14;

            let rumble_hz = 38.0 + 22.0 * (1.0 - rad_norm) + 12.0 * spd_norm;
            self.roll_rumble_phase = (self.roll_rumble_phase + rumble_hz * DT).fract();
            let rumble = (self.roll_rumble_phase * TAU).sin() * rad_norm * spd_norm * 0.16;

            let bed = snow_hiss + rumble;
            l += bed;
            r += bed * 0.96;

            if self.braking {
                let b_white = self.rng.bipolar();
                self.brake_lp += 0.42 * (b_white - self.brake_lp);
                let scrape = (b_white - self.brake_lp) * 0.09 * spd_norm;
                l += scrape;
                r += scrape;
            }
        }

        (l, r)
    }

    pub fn next_frame(&mut self, exposure: f32, paused: bool) -> (f32, f32) {
        let (mut l, mut r) = self.roll();
        let yell = self.yell.sample(exposure, paused);
        l += yell;
        r += yell;
        let noise_sample = self.rng.bipolar();
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let (s, pan) = v.sample(noise_sample);
            l += s * (0.5 - pan * 0.4);
            r += s * (0.5 + pan * 0.4);

            v.age += DT;
            if v.age >= v.dur {
                v.active = false;
            }
        }

        let gain = self.sfx_gain.clamp(0.0, 1.5);
        (soft_limit(l * gain), soft_limit(r * gain))
    }
}

impl Voice {
    fn sample(&mut self, noise: f32) -> (f32, f32) {
        match self.kind {
            SfxKind::Smash(material) => self.smash(material, noise),
            SfxKind::BystanderBonk => self.bonk(),
            SfxKind::Hop => self.hop(),
            SfxKind::GroundSlam => self.slam(noise),
            SfxKind::RamBurst => self.ram(noise),
            SfxKind::OversizeBounce => self.bounce(),
            SfxKind::UiClick => self.click(),
            SfxKind::ReceiptPrint => self.receipt(noise),
        }
    }

    fn smash(&mut self, material: SmashSfxKind, noise: f32) -> (f32, f32) {
        match material {
            SmashSfxKind::Wood | SmashSfxKind::Tree => self.wood(noise),
            SmashSfxKind::Glass => self.glass(noise),
            SmashSfxKind::Concrete => self.concrete(noise),
            SmashSfxKind::Car => self.car(noise),
        }
    }

    fn wood(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let env = (-t * 11.0).exp();
        self.lp += 0.28 * (noise_sample - self.lp);
        let crack = self.lp * env * 0.48;
        let base = if self.kind == SfxKind::Smash(SmashSfxKind::Tree) {
            130.0
        } else {
            210.0
        };
        let f1 = base + self.variant as f32 * 45.0;
        self.phase = (self.phase + f1 * DT).fract();
        self.phase2 = (self.phase2 + (f1 * 1.48) * DT).fract();
        let clack = ((self.phase * TAU).sin() * (-t * 22.0).exp()
            + (self.phase2 * TAU).sin()
                * (-((t - 0.045).max(0.0)) * 24.0).exp()
                * if t > 0.045 { 0.8 } else { 0.0 })
            * 0.28;
        let s = crack + clack;
        (s, (self.variant as f32 - 1.0) * 0.3)
    }

    fn glass(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let mut sum = 0.0;
        for i in 0..6 {
            let onset = i as f32 * 0.022;
            if t >= onset {
                let age = t - onset;
                self.shimmer[i] = (self.shimmer[i] + self.shimmer_f[i] * DT).fract();
                sum += (self.shimmer[i] * TAU).sin() * (-age * (10.0 + i as f32)).exp();
            }
        }
        let hp = noise_sample - {
            self.lp += 0.45 * (noise_sample - self.lp);
            self.lp
        };
        let s = sum * 0.085 + hp * (-t * 18.0).exp() * 0.22;
        (s, 0.15)
    }

    fn concrete(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let pitch = 44.0 + 52.0 * (-t * 9.0).exp();
        self.phase = (self.phase + pitch * DT).fract();
        let thump = (self.phase * TAU).sin() * (-t * 4.8).exp() * 0.58;
        self.lp += 0.16 * (noise_sample - self.lp);
        let rumble = self.lp * (-t * 3.2).exp() * 0.45;
        let s = thump + rumble;
        (s, 0.0)
    }

    fn car(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        self.lp += 0.38 * (noise_sample - self.lp);
        let crunch = self.lp * (-t * 12.0).exp() * 0.42;
        let drop = 1.0 - (t / self.dur).clamp(0.0, 1.0) * 0.34;
        let h1 = if self.variant == 0 { 388.0 } else { 415.0 } * drop;
        let h2 = if self.variant == 0 { 488.0 } else { 520.0 } * drop;
        self.phase = (self.phase + h1 * DT).fract();
        self.phase2 = (self.phase2 + h2 * DT).fract();
        let honk_env = (t / 0.015).min(1.0) * (-t * 3.6).exp();
        let honk = (((self.phase * TAU).sin() + (self.phase * TAU * 2.0).sin() * 0.45)
            + ((self.phase2 * TAU).sin() + (self.phase2 * TAU * 2.0).sin() * 0.45))
            * 0.14
            * honk_env;
        let s = crunch + honk;
        (s, -0.2)
    }

    fn bonk(&mut self) -> (f32, f32) {
        let t = self.age;
        let s;
        let mut pan = 0.0;
        let u = (t / self.dur).clamp(0.0, 1.0);
        let env = (t / 0.008).min(1.0) * (1.0 - u).powf(1.2);
        match self.variant {
            0 => {
                let hz = 420.0 + 780.0 * (u * std::f32::consts::PI).sin();
                self.phase = (self.phase + hz * DT).fract();
                s = (self.phase * TAU).sin() * env * 0.24;
                pan = 0.25;
            }
            1 => {
                let hz = 190.0 + 260.0 * (-t * 6.0).exp() + (t * TAU * 22.0).sin() * 35.0;
                self.phase = (self.phase + hz * DT).fract();
                s = (self.phase * TAU).sin() * env * 0.30;
                pan = -0.25;
            }
            _ => {
                let hz = if u < 0.48 {
                    392.0
                } else {
                    349.0 - (u - 0.48) * 140.0
                };
                self.phase = (self.phase + hz * DT).fract();
                let raw = (self.phase * TAU).sin() * 0.7 + (self.phase * TAU * 3.0).sin() * 0.3;
                self.lp2 += 0.22 * (raw - self.lp2);
                s = self.lp2 * env * 0.28;
            }
        }
        (s, pan)
    }

    fn hop(&mut self) -> (f32, f32) {
        let t = self.age;
        let hz = 95.0 + 130.0 * (t / self.dur).clamp(0.0, 1.0);
        self.phase = (self.phase + hz * DT).fract();
        let raw = (self.phase * TAU).sin() + (self.phase * TAU * 2.0).sin() * 0.35;
        let s = raw * (-t * 8.5).exp() * 0.32;
        (s, 0.0)
    }

    fn slam(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let hz = 38.0 + 115.0 * (-t * 11.0).exp();
        self.phase = (self.phase + hz * DT).fract();
        self.lp += 0.20 * (noise_sample - self.lp);
        let boom = (self.phase * TAU).sin() * (-t * 5.0).exp() * 0.62;
        let blast = self.lp * (-t * 6.5).exp() * 0.35;
        let s = boom + blast;
        (s, 0.0)
    }

    fn ram(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let hp = noise_sample - {
            self.lp += 0.22 * (noise_sample - self.lp);
            self.lp
        };
        let hz = 160.0 + 220.0 * (t / self.dur).clamp(0.0, 1.0);
        self.phase = (self.phase + hz * DT).fract();
        let s = (hp * 0.22 + (self.phase * TAU).sin() * 0.14) * (-t * 4.5).exp();
        (s, 0.0)
    }

    fn bounce(&mut self) -> (f32, f32) {
        let t = self.age;
        let hz = 110.0 + 85.0 * (t * TAU * 14.0).sin() * (-t * 7.0).exp();
        self.phase = (self.phase + hz * DT).fract();
        let s = (self.phase * TAU).sin() * (-t * 6.8).exp() * 0.38;
        (s, 0.0)
    }

    fn click(&mut self) -> (f32, f32) {
        let t = self.age;
        self.phase = (self.phase + 980.0 * DT).fract();
        let s = (self.phase * TAU).sin() * (-t * 65.0).exp() * 0.22;
        (s, 0.0)
    }

    fn receipt(&mut self, noise_sample: f32) -> (f32, f32) {
        let t = self.age;
        let s = if t < 0.42 {
            let pulse = if ((t * 36.0) as i32) % 2 == 0 {
                1.0
            } else {
                0.15
            };
            noise_sample * pulse * 0.12
        } else {
            let age = t - 0.42;
            self.phase = (self.phase + 1568.0 * DT).fract();
            self.phase2 = (self.phase2 + 2349.0 * DT).fract();
            ((self.phase * TAU).sin() + (self.phase2 * TAU).sin() * 0.45)
                * (-age * 6.5).exp()
                * 0.25
        };
        (s, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yell_follows_exposure_pauses_and_rewinds() {
        let mut mixer = FoleyMixer::new();
        assert_eq!(
            mixer.yell.clips[YellKind::Regular as usize].len(),
            (crate::view::caught::RIDE_SECS * SAMPLE_RATE) as usize
        );
        let mut level = |kind, exposure| {
            mixer.start_yell(kind);
            let yell = &mut mixer.yell;
            let energy: f32 = (0..10000)
                .map(|_| yell.sample(exposure, false).powi(2))
                .sum();
            assert_eq!(yell.sample(exposure, true), 0.0);
            assert_eq!(yell.cursor, 10000);
            energy
        };
        for kind in [YellKind::Regular, YellKind::Wilhelm, YellKind::Wee] {
            let near = level(kind, 1.0);
            assert!(near > 1.0 && near > 50.0 * level(kind, 0.08));
            assert_eq!(near, level(kind, 1.0));
        }
    }

    #[test]
    fn shorter_reactions_play_once_and_end_before_the_guest_sinks() {
        let mut mixer = FoleyMixer::new();
        for kind in [YellKind::Wilhelm, YellKind::Wee] {
            mixer.start_yell(kind);
            let yell = &mut mixer.yell;
            let length = yell.clips[kind as usize].len();
            assert!(length > SAMPLE_RATE as usize && length < yell.clips[0].len());
            assert_eq!(yell.sample(0.0, false), 0.0);
            assert_eq!(yell.cursor, 0);
            for _ in 0..length {
                yell.sample(1.0, false);
            }
            assert_eq!(yell.sample(1.0, false), 0.0);
            assert_eq!(yell.cursor, length);
        }
    }

    #[test]
    fn every_effect_produces_a_finite_bounded_signal() {
        let kinds = [
            SfxKind::Smash(SmashSfxKind::Car),
            SfxKind::Smash(SmashSfxKind::Glass),
            SfxKind::Smash(SmashSfxKind::Wood),
            SfxKind::Smash(SmashSfxKind::Concrete),
            SfxKind::BystanderBonk,
            SfxKind::GroundSlam,
            SfxKind::Smash(SmashSfxKind::Tree),
            SfxKind::Hop,
            SfxKind::RamBurst,
            SfxKind::OversizeBounce,
            SfxKind::UiClick,
            SfxKind::ReceiptPrint,
        ];
        for kind in kinds {
            let mut m = FoleyMixer::new();
            m.trigger(kind);
            let mut peak = 0.0_f32;
            let mut sum_sq = 0.0_f32;
            // A menu click lasts only 70 ms. Exclude the silence after it from the RMS.
            let seconds = if kind == SfxKind::UiClick { 0.07 } else { 0.6 };
            let n = (SAMPLE_RATE * seconds) as usize;
            for _ in 0..n {
                let (l, r) = m.next_frame(0.0, false);
                assert!(l.is_finite() && r.is_finite());
                peak = peak.max(l.abs()).max(r.abs());
                sum_sq += l * l + r * r;
            }
            let rms = (sum_sq / (n as f32 * 2.0)).sqrt();
            assert!(peak <= 0.98, "{kind:?} peak exceeded bound: {peak}");
            assert!(rms > 0.01, "{kind:?} RMS too quiet: {rms}");
        }
    }
}
