//! Shared terrain and snowball tuning.

pub const MENU_SEED: u32 = 1984;

pub const PISTE_HALF_WIDTH: f32 = 40.0;
pub const TERRAIN_HALF_WIDTH: f32 = 98.0;
pub const CHUNK_LENGTH: f32 = 60.0;
pub const CHUNK_ROWS: usize = 20;
pub const SPAWN_AHEAD: f32 = 360.0;
pub const DESPAWN_BEHIND: f32 = 95.0;

pub const BRAKE_MIN_SPEED: f32 = 8.5;
pub const RAM_BONUS_SPEED: f32 = 9.0;
pub const RAM_MAX_STAMINA: f32 = 4.0;
pub const RAM_RECHARGE_RATE: f32 = 1.65;
pub const RAM_DRAIN_RATE: f32 = 1.0;

pub const AVALANCHE_SECS: f32 = 4.0;
pub const AVALANCHE_RECOVERY_M: f32 = 500.0;
pub const AVALANCHE_RECHARGE_M: f32 = 500.0;

pub const START_RADIUS: f32 = 0.98;
pub const MAX_RADIUS: f32 = 6.2;

pub const CELEBRATION_SECS: f32 = 3.5;

pub const COMBO_TIMEOUT: f32 = 4.6;
pub const MAX_DEBRIS: usize = 220;
pub const MAX_PARTICLES: usize = 360;
pub const MAX_TROPHIES: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrushTierSpec {
    pub tier: u8,
    pub min_radius: f32,
    pub label: &'static str,
}

pub const CRUSH_TIERS: [CrushTierSpec; 5] = [
    CrushTierSpec {
        tier: 1,
        min_radius: 0.90,
        label: "Tourists & Stalls",
    },
    CrushTierSpec {
        tier: 2,
        min_radius: 1.65,
        label: "Dacias & Kiosks",
    },
    CrushTierSpec {
        tier: 3,
        min_radius: 2.65,
        label: "Buses & Cabanas",
    },
    CrushTierSpec {
        tier: 4,
        min_radius: 3.90,
        label: "Concrete Hotels",
    },
    CrushTierSpec {
        tier: 5,
        min_radius: 5.20,
        label: "Civic Landmarks",
    },
];

pub fn base_crush_tier(radius: f32) -> u8 {
    let mut tier = 1u8;
    for spec in CRUSH_TIERS.iter() {
        if radius >= spec.min_radius {
            tier = spec.tier;
        }
    }
    tier
}

pub fn effective_crush_tier(radius: f32, ramming: bool) -> u8 {
    let base = base_crush_tier(radius);
    if ramming { (base + 1).min(5) } else { base }
}

pub fn oversize_bounce_radius(radius: f32) -> f32 {
    // A recovering ball can already be smaller than the bounce floor.
    (radius * 0.94).max(0.95).min(radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crush_tier_thresholds_and_ram_bonus() {
        assert_eq!(base_crush_tier(0.95), 1);
        assert_eq!(effective_crush_tier(0.95, true), 2);
        assert_eq!(base_crush_tier(1.70), 2);
        assert_eq!(effective_crush_tier(1.70, true), 3);
        assert_eq!(base_crush_tier(2.70), 3);
        assert_eq!(base_crush_tier(4.00), 4);
        assert_eq!(effective_crush_tier(4.00, true), 5);
        assert_eq!(base_crush_tier(5.30), 5);
        assert_eq!(effective_crush_tier(5.30, true), 5);
    }

    #[test]
    fn oversize_bounce_shrinks_the_ball_to_a_minimum_radius() {
        let mut r = oversize_bounce_radius(2.0);
        assert_eq!(r, 1.88);
        for _ in 0..50 {
            r = oversize_bounce_radius(r);
        }
        assert_eq!(r, 0.95);
    }
}
