//! A wave borrows snow from the ball for four seconds of play. It follows
//! the player along the ground even when the ball jumps.
use super::{BallEffects, Snowball};
use crate::{
    config::{AVALANCHE_RECHARGE_M, AVALANCHE_RECOVERY_M, AVALANCHE_SECS},
    state::{RumbleEvent, ScreenShakeEvent, SoundCue},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Avalanche {
    original_radius: f32,
    elapsed: f64,
}

impl Avalanche {
    pub fn remaining(self) -> f32 {
        (AVALANCHE_SECS - self.elapsed as f32).max(0.0)
    }

    fn release(self) -> f32 {
        let t = (self.elapsed as f32 / 0.28).min(1.0);
        t * (2.0 - t)
    }

    /// The crest dissipates before the ball starts to recover.
    pub fn strength(self) -> f32 {
        let t = (self.remaining() / 0.42).min(1.0);
        self.release() * t * (2.0 - t)
    }

    pub fn reach(self) -> f32 {
        let inner = self.original_radius * 1.65;
        let outer = 10.0 + self.original_radius * 1.5;
        inner + (outer - inner) * self.release()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Cycle {
    Active(Avalanche),
    Recovering {
        target: f32,
        borrowed: f32,
        until: f32,
    },
    Charging {
        ready_at: f32,
    },
}

impl Snowball {
    pub fn avalanche(&self) -> Option<Avalanche> {
        match self.cycle {
            Cycle::Active(wave) => Some(wave),
            _ => None,
        }
    }

    pub fn avalanche_ready(&self) -> bool {
        matches!(self.cycle, Cycle::Charging { ready_at } if self.d >= ready_at)
    }

    pub fn recovery_metres(&self) -> Option<f32> {
        match self.cycle {
            Cycle::Recovering { until, .. } => Some((until - self.d).max(0.0)),
            _ => None,
        }
    }

    pub fn recharge_metres(&self) -> f32 {
        match self.cycle {
            Cycle::Charging { ready_at } => (ready_at - self.d).max(0.0),
            _ => AVALANCHE_RECHARGE_M,
        }
    }

    pub fn full_radius(&self) -> f32 {
        self.avalanche()
            .map_or(self.radius, |wave| wave.original_radius)
    }

    // Keep the bottom at the same height. A size change must not launch
    // the ball off a slope or end a jump.
    fn resize(&mut self, radius: f32) {
        self.y += 0.94 * (radius - self.radius);
        self.radius = radius;
    }

    pub(super) fn step_avalanche(&mut self, pressed: bool, dt: f32, effects: &mut BallEffects) {
        if pressed && self.avalanche_ready() {
            self.cycle = Cycle::Active(Avalanche {
                original_radius: self.radius,
                elapsed: 0.0,
            });
            effects.feedback.sound.send(SoundCue::GroundSlam);
            effects.feedback.rumble.send(RumbleEvent {
                strong: 0.72,
                weak: 0.48,
                duration_secs: 0.42,
            });
            effects.shake.send(ScreenShakeEvent { strength: 0.48 });
        }
        if let Cycle::Active(wave) = &mut self.cycle {
            wave.elapsed += f64::from(dt);
            let radius = wave.original_radius * (1.0 - 0.40 * wave.release());
            self.resize(radius);
        }
    }

    // Use the distance after steering so a tier regained this frame applies
    // to the landing, the ball and every other contact at this position.
    pub(super) fn recover_snow(&mut self) {
        if let Cycle::Recovering {
            target,
            borrowed,
            until,
        } = self.cycle
        {
            let left = ((until - self.d) / AVALANCHE_RECOVERY_M).clamp(0.0, 1.0);
            self.resize(target - borrowed * left);
        }
    }

    // Only switch phases after all hits of the last frame have scored.
    pub(super) fn advance_cycle(&mut self) {
        match self.cycle {
            Cycle::Active(wave) if wave.remaining() <= 0.000001 => {
                self.cycle = Cycle::Recovering {
                    target: wave.original_radius,
                    borrowed: wave.original_radius - self.radius,
                    until: self.d + AVALANCHE_RECOVERY_M,
                };
            }
            Cycle::Recovering { until, .. } if self.d >= until => {
                self.cycle = Cycle::Charging {
                    ready_at: until + AVALANCHE_RECHARGE_M,
                };
            }
            _ => {}
        }
    }

    pub(crate) fn end_avalanche(&mut self) {
        let radius = match self.cycle {
            Cycle::Active(wave) => wave.original_radius,
            Cycle::Recovering { target, .. } => target,
            Cycle::Charging { .. } => return,
        };
        self.resize(radius);
        self.cycle = Cycle::Charging { ready_at: 0.0 };
    }
}
