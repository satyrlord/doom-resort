//! Core gameplay, pacing, zone, and crush-tier constants for Doom Resort: Piscu Rosu '84.

pub const TOUR_DISTANCE: f32 = 5400.0;
pub const PALACE_DISTANCE: f32 = 5180.0;

pub const SLOPE_GRADE: f32 = 0.24;
pub const PISTE_HALF_WIDTH: f32 = 40.0;
pub const TERRAIN_HALF_WIDTH: f32 = 98.0;
pub const CHUNK_LENGTH: f32 = 60.0;
pub const CHUNK_COLS: usize = 28;
pub const CHUNK_ROWS: usize = 10;
pub const SPAWN_AHEAD: f32 = 360.0;
pub const DESPAWN_BEHIND: f32 = 95.0;

// Relaxed, readable pacing (~4.5 - 5.5 minutes for the 5400m Resort Tour).
pub const BASE_CRUISE_SPEED: f32 = 13.5;
pub const MAX_CRUISE_SPEED: f32 = 20.5;
pub const BRAKE_MIN_SPEED: f32 = 8.5;
pub const RAM_BONUS_SPEED: f32 = 9.0;
pub const RAM_MAX_STAMINA: f32 = 4.0;
pub const RAM_RECHARGE_RATE: f32 = 1.65;
pub const RAM_DRAIN_RATE: f32 = 1.0;

pub const START_RADIUS: f32 = 0.98;
pub const MAX_TOUR_RADIUS: f32 = 6.2;
pub const MAX_ENDLESS_RADIUS: f32 = 7.5;

pub const COMBO_TIMEOUT: f32 = 4.6;
pub const MAX_DEBRIS: usize = 220;
pub const MAX_PARTICLES: usize = 360;
pub const MAX_TROPHIES: usize = 14;

pub const ZONE_1_END: f32 = 1350.0;
pub const ZONE_2_END: f32 = 2750.0;
pub const ZONE_3_END: f32 = 4350.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneInfo {
    pub index: u8,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub start_d: f32,
    pub end_d: f32,
}

pub const ZONES: [ZoneInfo; 4] = [
    ZoneInfo {
        index: 1,
        name: "ZONE 1: VARFUL CETATII",
        subtitle: "Ski School, Mici Plazas & Vintage Gondolas",
        start_d: 0.0,
        end_d: ZONE_1_END,
    },
    ZoneInfo {
        index: 2,
        name: "ZONE 2: SATUL CABANELOR",
        subtitle: "Timber Lodges, Hot Tubs & Dacia Lots",
        start_d: ZONE_1_END,
        end_d: ZONE_2_END,
    },
    ZoneInfo {
        index: 3,
        name: "ZONE 3: BULEVARDUL SANATORIULUI",
        subtitle: "Brutalist Hotels & Ikarus Bus Depots",
        start_d: ZONE_2_END,
        end_d: ZONE_3_END,
    },
    ZoneInfo {
        index: 4,
        name: "ZONE 4: PIATA CONGRESULUI",
        subtitle: "Parade Gates & The Winter Congress Palace",
        start_d: ZONE_3_END,
        end_d: TOUR_DISTANCE,
    },
];

/// Endless Carnival lap, counted from 1. It changes where the zones wrap.
pub fn lap_for_distance(distance: f32) -> u32 {
    (distance / TOUR_DISTANCE).max(0.0) as u32 + 1
}

pub fn zone_for_distance(distance: f32) -> ZoneInfo {
    let d = distance.rem_euclid(TOUR_DISTANCE);
    if d < ZONE_1_END {
        ZONES[0]
    } else if d < ZONE_2_END {
        ZONES[1]
    } else if d < ZONE_3_END {
        ZONES[2]
    } else {
        ZONES[3]
    }
}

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
        label: "Grand Palace",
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
    if ramming {
        (base + 1).min(5)
    } else {
        base
    }
}

pub fn cruise_speed_for_distance(distance: f32) -> f32 {
    let t = (distance / TOUR_DISTANCE).clamp(0.0, 1.0);
    BASE_CRUISE_SPEED + (MAX_CRUISE_SPEED - BASE_CRUISE_SPEED) * t
}

/// Apply the zero-death oversize bounce radius penalty.
pub fn oversize_bounce_radius(radius: f32) -> f32 {
    (radius * 0.94).max(0.95)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tour_pacing_fits_four_to_six_minutes() {
        // Integrate expected cruise speed over the tour distance.
        let steps = 540;
        let step_d = TOUR_DISTANCE / steps as f32;
        let mut time_s = 0.0f32;
        for i in 0..steps {
            let d = (i as f32 + 0.5) * step_d;
            time_s += step_d / cruise_speed_for_distance(d);
        }
        // ~321 seconds = 5.35 minutes.
        assert!(
            (240.0..=360.0).contains(&time_s),
            "Expected tour cruise time in 240..=360s, got {time_s:.1}s"
        );
    }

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
    fn oversize_bounce_never_kills_or_shrinks_below_floor() {
        let mut r = 2.0;
        for _ in 0..50 {
            r = oversize_bounce_radius(r);
        }
        assert!(r >= 0.95);
    }
}
