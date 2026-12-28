//! Fixed course geometry. Distances use the game's downhill coordinate in metres.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Direct,
    Standard,
    Scenic,
    Extended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum District {
    Summit,
    Village,
    Boulevard,
    Congress,
    Town,
}

use District::*;

pub struct Route {
    pub name: &'static str,
    pub seconds: u16,
    pub zones: &'static [(District, u16)],
    // Distance, lateral position, cumulative drop. The summit is at 1,799 m.
    profile: &'static [(u16, i16, u16)],
    // Downhill distance and signed offset from the middle of the piste.
    pub ramps: &'static [(u16, i16)],
    pub crossings: &'static [u16],
    pub plazas: &'static [(u16, i16, u16, u16)],
}

const DIRECT: Route = Route {
    crossings: &[1731, 1984, 2228],
    name: "Direct",
    seconds: 120,
    zones: &[(Summit, 1460), (Town, 2500)],
    profile: &[
        (0, 0, 0),
        (160, 6, 43),
        (390, -23, 151),
        (620, 18, 276),
        (790, 13, 335),
        (1040, -34, 465),
        (1280, -16, 589),
        (1460, 9, 645),
        (1620, 8, 684),
        (1870, -29, 714),
        (2110, -19, 734),
        (2280, 4, 744),
        (2500, 4, 749),
    ],
    ramps: &[(232, 7), (677, -5), (1102, 4), (1380, -12)],
    plazas: &[
        (460, -18, 8, 6),
        (1260, 17, 10, 9),
        (1517, 16, 12, 13),
        (1620, -13, 16, 11),
        (1744, -17, 9, 7),
        (1818, 15, 12, 8),
        (1929, -16, 10, 7),
    ],
};

const STANDARD: Route = Route {
    crossings: &[3048, 3318, 3633, 3815],
    name: "Standard",
    seconds: 210,
    zones: &[(Summit, 1540), (Village, 2780), (Town, 4000)],
    profile: &[
        (0, 0, 0),
        (140, -6, 32),
        (360, 29, 111),
        (650, 76, 227),
        (870, 58, 292),
        (1090, -8, 363),
        (1350, -28, 449),
        (1540, 8, 495),
        (1760, 67, 536),
        (1990, 36, 578),
        (2190, -16, 624),
        (2490, -3, 651),
        (2780, 69, 685),
        (3000, 71, 708),
        (3210, 39, 722),
        (3480, 19, 730),
        (3720, 52, 741),
        (4000, 54, 749),
    ],
    ramps: &[(304, -6), (725, 10), (1386, -12), (1890, 4), (2390, -9)],
    plazas: &[
        (540, 16, 11, 6),
        (1210, -15, 11, 7),
        (1670, 15, 19, 10),
        (1970, -16, 16, 10),
        (2110, 14, 16, 11),
        (2048, 18, 8, 6),
        (2299, 17, 10, 8),
        (2340, -13, 15, 10),
        (2660, 12, 22, 11),
    ],
};

const SCENIC: Route = Route {
    crossings: &[3638, 4030, 4432, 4859, 5140, 5513, 5713],
    name: "Scenic",
    seconds: 330,
    zones: &[
        (Summit, 1780),
        (Village, 3220),
        (Boulevard, 4620),
        (Town, 6000),
    ],
    profile: &[
        (0, 0, 0),
        (190, 10, 44),
        (410, -38, 121),
        (680, -118, 184),
        (900, -101, 255),
        (1150, -23, 301),
        (1320, -11, 331),
        (1510, -59, 395),
        (1780, -116, 451),
        (1930, -114, 474),
        (2200, -46, 516),
        (2490, 40, 554),
        (2740, 35, 589),
        (2960, -29, 617),
        (3220, -68, 642),
        (3540, 2, 666),
        (3740, 24, 671),
        (4150, -35, 691),
        (4390, -27, 704),
        (4620, 20, 714),
        (4890, 32, 717),
        (5090, 65, 721),
        (5360, 26, 733),
        (5600, -28, 741),
        (5840, -31, 747),
        (6000, -24, 749),
    ],
    ramps: &[
        (326, 8),
        (811, -5),
        (1030, 14),
        (1490, -7),
        (2140, 5),
        (2780, -6),
        (3460, 11),
    ],
    plazas: &[
        (620, 16, 12, 12),
        (1170, -14, 10, 7),
        (1570, 16, 15, 9),
        (1870, -10, 19, 12),
        (2080, 15, 18, 12),
        (2273, -15, 14, 16),
        (2418, 16, 11, 8),
        (2600, 4, 30, 17),
        (2920, -14, 15, 9),
        (3450, -18, 14, 12),
        (3810, 17, 15, 10),
        (4230, -15, 16, 12),
    ],
};

const EXTENDED: Route = Route {
    crossings: &[
        3650, 4120, 4560, 5118, 5475, 5888, 6480, 6711, 7141, 7537, 7809,
    ],
    name: "Extended",
    seconds: 480,
    zones: &[
        (Summit, 1900),
        (Village, 3420),
        (Boulevard, 4940),
        (Congress, 6440),
        (Town, 8000),
    ],
    profile: &[
        (0, 0, 0),
        (150, -4, 41),
        (380, -48, 107),
        (570, -64, 155),
        (820, 7, 213),
        (1100, 88, 249),
        (1320, 62, 317),
        (1560, -9, 351),
        (1730, -18, 378),
        (1900, 13, 405),
        (2160, 77, 444),
        (2360, 53, 465),
        (2630, -24, 508),
        (2820, -32, 527),
        (3070, 21, 561),
        (3420, 96, 590),
        (3640, 108, 611),
        (3970, 48, 642),
        (4220, 60, 650),
        (4530, 116, 663),
        (4940, 101, 681),
        (5300, 68, 689),
        (5620, 94, 695),
        (5850, 74, 702),
        (6150, 32, 709),
        (6440, 35, 713),
        (6640, 5, 724),
        (6890, 7, 731),
        (7060, 40, 736),
        (7330, 76, 741),
        (7560, 51, 744),
        (7770, 21, 747),
        (8000, 20, 749),
    ],
    ramps: &[
        (266, -7),
        (541, 8),
        (970, -6),
        (1444, 10),
        (1780, -8),
        (2210, 9),
        (2730, -6),
        (3180, 12),
        (3770, -9),
        (4660, 6),
        (5250, -7),
        (5930, 6),
    ],
    plazas: &[
        (690, -14, 14, 8),
        (1180, 14, 13, 8),
        (1560, -15, 13, 9),
        (1960, 18, 12, 10),
        (2110, -12, 16, 11),
        (2370, 14, 14, 10),
        (2533, 16, 10, 8),
        (2610, -16, 18, 10),
        (2941, -18, 11, 8),
        (2850, 7, 28, 12),
        (3070, -18, 15, 11),
        (3580, 18, 13, 11),
        (3960, -17, 13, 13),
        (6280, 0, 30, 22),
    ],
};

impl GameMode {
    pub const ALL: [Self; 4] = [Self::Direct, Self::Standard, Self::Scenic, Self::Extended];

    pub fn route(self) -> &'static Route {
        match self {
            Self::Direct => &DIRECT,
            Self::Standard => &STANDARD,
            Self::Scenic => &SCENIC,
            Self::Extended => &EXTENDED,
        }
    }

    pub fn distance(self) -> f32 {
        f32::from(self.route().zones.last().expect("each map ends in town").1)
    }

    pub fn zone_index(self, distance: f32) -> usize {
        let zones = self.route().zones;
        zones
            .partition_point(|&(_, end)| distance >= f32::from(end))
            .min(zones.len() - 1)
    }

    pub fn district(self, distance: f32) -> District {
        self.route().zones[self.zone_index(distance)].0
    }

    pub fn progress(self, distance: f32) -> f32 {
        (distance / self.distance()).clamp(0.0, 1.0)
    }

    /// The mean pace over the whole course is target seconds per metre.
    /// Split the acceleration between a continuous climb and a step at each zone.
    pub fn cruise(self, distance: f32) -> f32 {
        let route = self.route();
        let i = self.zone_index(distance);
        let start = if i == 0 {
            0.0
        } else {
            f32::from(route.zones[i - 1].1)
        };
        let midpoint = (start + f32::from(route.zones[i].1)) * 0.5;
        let pace = 1.26 - 0.30 * self.progress(distance) - 0.22 * self.progress(midpoint);
        self.distance() / (f32::from(route.seconds) * pace)
    }
}

impl Route {
    /// Interpolate between landmarks. Use a monotone vertical tangent so
    /// steep approaches cannot introduce an uphill section on the town streets.
    pub fn position(&self, distance: f32) -> (f32, f32) {
        let points = self.profile;
        let n = points.len() - 1;
        let i = points
            .partition_point(|p| f32::from(p.0) <= distance)
            .clamp(1, n);
        let sample = |k: usize| {
            let (d, x, h) = points[k];
            (f32::from(d), f32::from(x), f32::from(h))
        };
        let a = sample(i.saturating_sub(2));
        let b = sample(i - 1);
        let c = sample(i);
        let d = sample((i + 1).min(n));
        let span = c.0 - b.0;
        let t = ((distance - b.0) / span).clamp(0.0, 1.0);
        let curve = |v, w, left, right| {
            v + (w - v) * t * t * (3.0 - 2.0 * t)
                + span * t * (1.0 - t) * ((1.0 - t) * left - t * right)
        };
        let x = curve(
            b.1,
            c.1,
            (c.1 - a.1) / (c.0 - a.0),
            (d.1 - b.1) / (d.0 - b.0),
        );
        let grade = (c.2 - b.2) / span;
        let slope = |dh, length: f32| {
            if length == 0.0 {
                return grade;
            }
            let other = dh / length;
            2.0 * grade * other / (grade + other)
        };
        let drop = curve(
            b.2,
            c.2,
            slope(b.2 - a.2, b.0 - a.0),
            slope(d.2 - c.2, d.0 - c.0),
        );
        (x, -drop)
    }
}
