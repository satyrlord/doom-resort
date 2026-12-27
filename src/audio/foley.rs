//! Polyphonic whimsical zero-gore procedural foley synthesizer.
//!
//! Includes continuous rolling snow bed (filtered noise + seismic rumble),
//! wood/glass/concrete destruction, vintage 1980s dual-tone car horn crush,
//! playful cartoon bystander bonks, tuba hop, ground-slam, ram whoosh,
//! brake scrape, rubbery oversize bounce, UI click, and dot-matrix receipt bell.

use std::f32::consts::TAU;

use crate::audio::balkan_synth::{SAMPLE_RATE, soft_limit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    WoodShatter,
    GlassShatter,
    ConcreteCrumble,
    CarCrush,
    BystanderBonk,
    TreeCrash,
    Hop,
    GroundSlam,
    RamBurst,
    OversizeBounce,
    UiClick,
    ReceiptPrint,
}

#[derive(Clone, Copy)]
struct FastRng {
    s: u32,
}

impl FastRng {
    fn new(seed: u32) -> Self {
        Self { s: seed.max(1) }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.s;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.s = x;
        x
    }

    #[inline]
    fn bipolar(&mut self) -> f32 {
        (self.next_u32() as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    #[inline]
    fn unipolar(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }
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

pub struct FoleyMixer {
    voices: [Voice; 24],
    next_slot: usize,
    rng: FastRng,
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
            voices: [Voice::default(); 24],
            next_slot: 0,
            rng: FastRng::new(0x1984_CAFE),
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

    pub fn trigger(&mut self, kind: SfxKind) {
        let slot = self.next_slot;
        self.next_slot = (self.next_slot + 1) % self.voices.len();

        let (dur, variant) = match kind {
            SfxKind::WoodShatter => (0.38, (self.rng.next_u32() % 3) as u8),
            SfxKind::GlassShatter => (0.58, 0),
            SfxKind::ConcreteCrumble => (0.72, 0),
            SfxKind::CarCrush => (0.68, (self.rng.next_u32() % 2) as u8),
            SfxKind::BystanderBonk => (0.42, (self.rng.next_u32() % 3) as u8),
            SfxKind::TreeCrash => (0.50, 0),
            SfxKind::Hop => (0.28, 0),
            SfxKind::GroundSlam => (0.65, 0),
            SfxKind::RamBurst => (0.52, 0),
            SfxKind::OversizeBounce => (0.36, 0),
            SfxKind::UiClick => (0.07, 0),
            SfxKind::ReceiptPrint => (0.85, 0),
        };

        let mut shimmer_f = [0.0; 6];
        if kind == SfxKind::GlassShatter {
            for f in shimmer_f.iter_mut() {
                *f = 2200.0 + self.rng.unipolar() * 5200.0;
            }
        }

        self.voices[slot] = Voice {
            active: true,
            kind,
            variant,
            age: 0.0,
            dur,
            phase: 0.0,
            phase2: 0.0,
            lp: 0.0,
            lp2: 0.0,
            shimmer: [0.0; 6],
            shimmer_f,
        };
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / SAMPLE_RATE;
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;

        // 1. Continuous rolling snow bed + low seismic snowball rumble.
        if self.grounded && self.roll_speed > 0.5 {
            let spd_norm = (self.roll_speed / 28.0).clamp(0.0, 1.0);
            let rad_norm = ((self.roll_radius - 0.9) / 5.5).clamp(0.0, 1.0);
            let white = self.rng.bipolar();
            self.roll_lp += 0.085 * (white - self.roll_lp);
            self.roll_lp_hi += 0.34 * (white - self.roll_lp_hi);
            let snow_hiss = (self.roll_lp_hi - self.roll_lp) * spd_norm * 0.14;

            let rumble_hz = 38.0 + 22.0 * (1.0 - rad_norm) + 12.0 * spd_norm;
            self.roll_rumble_phase = (self.roll_rumble_phase + rumble_hz * dt).fract();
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

        // 2. Active one-shot SFX voices.
        let noise_sample = self.rng.bipolar();
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let t = v.age;
            let s;
            let mut pan = 0.0_f32;

            match v.kind {
                SfxKind::WoodShatter | SfxKind::TreeCrash => {
                    let env = (-t * 11.0).exp();
                    v.lp += 0.28 * (noise_sample - v.lp);
                    let crack = v.lp * env * 0.48;
                    let base = if v.kind == SfxKind::TreeCrash {
                        130.0
                    } else {
                        210.0
                    };
                    let f1 = base + v.variant as f32 * 45.0;
                    v.phase = (v.phase + f1 * dt).fract();
                    v.phase2 = (v.phase2 + (f1 * 1.48) * dt).fract();
                    let clack = ((v.phase * TAU).sin() * (-t * 22.0).exp()
                        + (v.phase2 * TAU).sin()
                            * (-((t - 0.045).max(0.0)) * 24.0).exp()
                            * if t > 0.045 { 0.8 } else { 0.0 })
                        * 0.28;
                    s = crack + clack;
                    pan = (v.variant as f32 - 1.0) * 0.3;
                }
                SfxKind::GlassShatter => {
                    let mut sum = 0.0;
                    for i in 0..6 {
                        let onset = i as f32 * 0.022;
                        if t >= onset {
                            let age = t - onset;
                            v.shimmer[i] = (v.shimmer[i] + v.shimmer_f[i] * dt).fract();
                            sum += (v.shimmer[i] * TAU).sin() * (-age * (10.0 + i as f32)).exp();
                        }
                    }
                    let hp = noise_sample - {
                        v.lp += 0.45 * (noise_sample - v.lp);
                        v.lp
                    };
                    s = sum * 0.085 + hp * (-t * 18.0).exp() * 0.22;
                    pan = 0.15;
                }
                SfxKind::ConcreteCrumble => {
                    let pitch = 44.0 + 52.0 * (-t * 9.0).exp();
                    v.phase = (v.phase + pitch * dt).fract();
                    let thump = (v.phase * TAU).sin() * (-t * 4.8).exp() * 0.58;
                    v.lp += 0.16 * (noise_sample - v.lp);
                    let rumble = v.lp * (-t * 3.2).exp() * 0.45;
                    s = thump + rumble;
                }
                SfxKind::CarCrush => {
                    // Metallic crunch + comical doppler-dropping 1980s dual-tone car horn!
                    v.lp += 0.38 * (noise_sample - v.lp);
                    let crunch = v.lp * (-t * 12.0).exp() * 0.42;
                    let drop = 1.0 - (t / v.dur).clamp(0.0, 1.0) * 0.34;
                    let h1 = if v.variant == 0 { 388.0 } else { 415.0 } * drop;
                    let h2 = if v.variant == 0 { 488.0 } else { 520.0 } * drop;
                    v.phase = (v.phase + h1 * dt).fract();
                    v.phase2 = (v.phase2 + h2 * dt).fract();
                    let honk_env = (t / 0.015).min(1.0) * (-t * 3.6).exp();
                    let honk = (((v.phase * TAU).sin() + (v.phase * TAU * 2.0).sin() * 0.45)
                        + ((v.phase2 * TAU).sin() + (v.phase2 * TAU * 2.0).sin() * 0.45))
                        * 0.14
                        * honk_env;
                    s = crunch + honk;
                    pan = -0.2;
                }
                SfxKind::BystanderBonk => {
                    // Whimsical zero-gore slapstick cues:
                    // 0 = slide-whistle zwoop, 1 = springy cartoon boing, 2 = muted horn wah-wah
                    let u = (t / v.dur).clamp(0.0, 1.0);
                    let env = (t / 0.008).min(1.0) * (1.0 - u).powf(1.2);
                    match v.variant {
                        0 => {
                            let hz = 420.0 + 780.0 * (u * std::f32::consts::PI).sin();
                            v.phase = (v.phase + hz * dt).fract();
                            s = (v.phase * TAU).sin() * env * 0.24;
                            pan = 0.25;
                        }
                        1 => {
                            let hz =
                                190.0 + 260.0 * (-t * 6.0).exp() + (t * TAU * 22.0).sin() * 35.0;
                            v.phase = (v.phase + hz * dt).fract();
                            s = (v.phase * TAU).sin() * env * 0.30;
                            pan = -0.25;
                        }
                        _ => {
                            let hz = if u < 0.48 {
                                392.0
                            } else {
                                349.0 - (u - 0.48) * 140.0
                            };
                            v.phase = (v.phase + hz * dt).fract();
                            let raw =
                                (v.phase * TAU).sin() * 0.7 + (v.phase * TAU * 3.0).sin() * 0.3;
                            v.lp2 += 0.22 * (raw - v.lp2);
                            s = v.lp2 * env * 0.28;
                        }
                    }
                }
                SfxKind::Hop => {
                    // Bouncy tuba "bwoomp!"
                    let hz = 95.0 + 130.0 * (t / v.dur).clamp(0.0, 1.0);
                    v.phase = (v.phase + hz * dt).fract();
                    let raw = (v.phase * TAU).sin() + (v.phase * TAU * 2.0).sin() * 0.35;
                    s = raw * (-t * 8.5).exp() * 0.32;
                }
                SfxKind::GroundSlam => {
                    let hz = 38.0 + 115.0 * (-t * 11.0).exp();
                    v.phase = (v.phase + hz * dt).fract();
                    v.lp += 0.20 * (noise_sample - v.lp);
                    let boom = (v.phase * TAU).sin() * (-t * 5.0).exp() * 0.62;
                    let blast = v.lp * (-t * 6.5).exp() * 0.35;
                    s = boom + blast;
                }
                SfxKind::RamBurst => {
                    let hp = noise_sample - {
                        v.lp += 0.22 * (noise_sample - v.lp);
                        v.lp
                    };
                    let hz = 160.0 + 220.0 * (t / v.dur).clamp(0.0, 1.0);
                    v.phase = (v.phase + hz * dt).fract();
                    s = (hp * 0.22 + (v.phase * TAU).sin() * 0.14) * (-t * 4.5).exp();
                }
                SfxKind::OversizeBounce => {
                    let hz = 110.0 + 85.0 * (t * TAU * 14.0).sin() * (-t * 7.0).exp();
                    v.phase = (v.phase + hz * dt).fract();
                    s = (v.phase * TAU).sin() * (-t * 6.8).exp() * 0.38;
                }
                SfxKind::UiClick => {
                    v.phase = (v.phase + 980.0 * dt).fract();
                    s = (v.phase * TAU).sin() * (-t * 65.0).exp() * 0.22;
                }
                SfxKind::ReceiptPrint => {
                    // Retro dot-matrix chatter + cash-register brass bell ding!
                    if t < 0.42 {
                        let pulse = if ((t * 36.0) as i32) % 2 == 0 {
                            1.0
                        } else {
                            0.15
                        };
                        s = noise_sample * pulse * 0.12;
                    } else {
                        let age = t - 0.42;
                        v.phase = (v.phase + 1568.0 * dt).fract();
                        v.phase2 = (v.phase2 + 2349.0 * dt).fract();
                        s = ((v.phase * TAU).sin() + (v.phase2 * TAU).sin() * 0.45)
                            * (-age * 6.5).exp()
                            * 0.25;
                    }
                }
            }

            l += s * (0.5 - pan * 0.4);
            r += s * (0.5 + pan * 0.4);

            v.age += dt;
            if v.age >= v.dur {
                v.active = false;
            }
        }

        let gain = self.sfx_gain.clamp(0.0, 1.5);
        (soft_limit(l * gain), soft_limit(r * gain))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foley_triggers_all_variants_bounded_and_audible() {
        let kinds = [
            SfxKind::CarCrush,
            SfxKind::GlassShatter,
            SfxKind::WoodShatter,
            SfxKind::ConcreteCrumble,
            SfxKind::BystanderBonk,
            SfxKind::GroundSlam,
        ];
        for kind in kinds {
            let mut m = FoleyMixer::new();
            m.trigger(kind);
            let mut peak = 0.0_f32;
            let mut sum_sq = 0.0_f32;
            let n = (SAMPLE_RATE * 0.6) as usize;
            for _ in 0..n {
                let (l, r) = m.next_frame();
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
