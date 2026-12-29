//! Tourist hosts. A site selects the type and the stars. The name comes from a shared list.
use crate::destructibles::Destructible;
use crate::state::{ItemCategory, SmashSfxKind};
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum HostKind {
    Hotel,
    Hostel,
    Motel,
    Pensiune,
}

/// The text of a sign. The first line is the name and the second line has the stars.
#[derive(Component, Clone, Copy, Debug)]
pub struct HostSign {
    pub kind: HostKind,
    pub stars: u8,
    /// The type and the name, for example "Hotel Ultima Ședere".
    pub name: &'static str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameLists {
    hotel: Vec<String>,
    hostel: Vec<String>,
    motel: Vec<String>,
    pensiune: Vec<String>,
}

static NAMES: LazyLock<[Vec<String>; 4]> = LazyLock::new(|| {
    let lists: NameLists =
        serde_json::from_str(include_str!("host_names.json")).expect("host names must be valid");
    let full = |kind: HostKind, names: Vec<String>| {
        names
            .into_iter()
            .map(|name| format!("{kind:?} {name}"))
            .collect()
    };
    [
        full(HostKind::Hotel, lists.hotel),
        full(HostKind::Hostel, lists.hostel),
        full(HostKind::Motel, lists.motel),
        full(HostKind::Pensiune, lists.pensiune),
    ]
});

/// Half extents, damage in lei, points, and mass gain for one to five stars.
type Quality = ([f32; 3], u64, u64, f32);

const QUALITIES: [[Quality; 5]; 4] = [
    [
        ([5.2, 4.9, 3.6], 900_000, 1150, 0.21),
        ([6.0, 6.3, 4.0], 1_600_000, 1500, 0.24),
        ([6.9, 7.4, 4.4], 2_600_000, 1950, 0.27),
        ([7.7, 8.0, 4.6], 3_900_000, 2400, 0.30),
        ([8.7, 8.2, 5.4], 6_200_000, 2900, 0.32),
    ],
    [
        ([4.7, 3.0, 3.0], 280_000, 700, 0.15),
        ([4.9, 3.4, 3.3], 480_000, 820, 0.17),
        ([5.0, 4.7, 3.5], 760_000, 980, 0.19),
        ([5.1, 5.2, 3.9], 1_150_000, 1120, 0.21),
        ([5.3, 6.2, 3.8], 1_700_000, 1350, 0.23),
    ],
    [
        ([5.7, 1.7, 3.2], 320_000, 720, 0.15),
        ([6.2, 1.9, 3.3], 560_000, 860, 0.17),
        ([6.2, 3.3, 3.9], 900_000, 1030, 0.20),
        ([6.7, 3.9, 3.9], 1_400_000, 1220, 0.22),
        ([6.9, 3.7, 4.6], 2_100_000, 1500, 0.24),
    ],
    [
        ([3.4, 2.5, 2.9], 240_000, 680, 0.14),
        ([3.8, 3.1, 3.5], 520_000, 840, 0.17),
        ([4.4, 4.2, 4.0], 980_000, 1060, 0.20),
        ([4.8, 4.8, 4.2], 1_500_000, 1250, 0.22),
        ([5.6, 5.6, 4.4], 2_300_000, 1550, 0.24),
    ],
];

impl HostKind {
    pub const ALL: [Self; 4] = [Self::Hotel, Self::Hostel, Self::Motel, Self::Pensiune];
    pub const MAX_STARS: u8 = 5;

    /// The full names for this type of host.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        NAMES[self as usize].iter().map(String::as_str)
    }

    /// The names repeat only when a map has more hosts of one type than the list has names.
    pub(crate) fn name(self, index: usize) -> &'static str {
        let names = &NAMES[self as usize];
        &names[index % names.len()]
    }

    pub(crate) fn property(self, stars: u8, name: &'static str) -> Destructible {
        let (half, lei_value, score_value, mass_gain) =
            QUALITIES[self as usize][usize::from(stars) - 1];
        let timber = match self {
            Self::Hotel => false,
            Self::Hostel => stars <= 2,
            Self::Motel => stars == 1,
            Self::Pensiune => true,
        };
        Destructible {
            name,
            category: ItemCategory::Building,
            material_sfx: if timber {
                SmashSfxKind::Wood
            } else {
                SmashSfxKind::Concrete
            },
            required_tier: if self == Self::Hotel { 4 } else { 3 },
            lei_value,
            score_value,
            mass_gain,
            half_extents: Vec3::from_array(half),
            is_town_hall: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn names_are_unique_and_fit_on_a_sign() {
        let all = NAMES.iter().flatten().collect::<Vec<_>>();
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
        for name in all {
            assert!(name.chars().count() <= 26, "{name}");
            assert!(!name.contains(|c: char| c.is_ascii_digit()), "{name}");
            assert_eq!(name.trim(), name);
        }
    }

    #[test]
    fn each_additional_star_increases_the_damage_and_the_score() {
        for kind in HostKind::ALL {
            for stars in 1..HostKind::MAX_STARS {
                let (low, high) = (kind.property(stars, ""), kind.property(stars + 1, ""));
                assert!(low.lei_value < high.lei_value && low.score_value < high.score_value);
                assert!(low.mass_gain < high.mass_gain);
            }
        }
    }
}
