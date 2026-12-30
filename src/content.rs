//! Editable scenery and populations, independent of fixed route geometry.
use crate::hosts::HostKind;
use crate::routes::{District, GameMode};
use crate::world_gen::Model;
use bevy::prelude::*;
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Biome {
    Ridge,
    FirWood,
    Forest,
    Meadow,
    Park,
    Streets,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Lift,
    School,
    Skiers,
    Sledders,
    Bobsledders,
    Guests,
    BusQueue,
    Parking,
    Orchard,
    FenceLine,
    #[serde(untagged)]
    Host(HostKind),
    #[serde(untagged)]
    Object(Model),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub at: u16,
    pub x: i16,
    pub kind: Kind,
    #[serde(default)]
    pub yaw: i16,
    #[serde(default = "one")]
    pub count: u8,
    /// Quality of a tourist host. Other sites have no stars.
    #[serde(default)]
    pub stars: u8,
}

fn one() -> u8 {
    1
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub district: District,
    pub name: String,
    pub hour: f32,
    pub season: Season,
    pub biome: Biome,
    pub trees_per_100m: u8,
    pub sites: Vec<Site>,
}

#[derive(Resource)]
pub struct MapBook([Vec<Zone>; 4]);

const FILES: [(&str, &str); 4] = [
    ("direct.json", include_str!("../assets/maps/direct.json")),
    (
        "standard.json",
        include_str!("../assets/maps/standard.json"),
    ),
    ("scenic.json", include_str!("../assets/maps/scenic.json")),
    (
        "extended.json",
        include_str!("../assets/maps/extended.json"),
    ),
];

impl Default for MapBook {
    fn default() -> Self {
        Self(GameMode::ALL.map(|map| {
            parse(map, FILES[map as usize].1).expect("packaged map must pass validation")
        }))
    }
}

impl MapBook {
    pub fn load(folder: &Path) -> Result<Self, String> {
        let mut book = Self(std::array::from_fn(|_| Vec::new()));
        for map in GameMode::ALL {
            let (file, fallback) = FILES[map as usize];
            let path = folder.join(file);
            let result = std::fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|json| parse(map, &json));
            book.0[map as usize] = match result {
                Ok(zones) => zones,
                Err(error) => {
                    let zones = parse(map, fallback).map_err(|_| {
                        format!(
                            "Cannot load {}. {error} Correct the map file.",
                            path.display()
                        )
                    })?;
                    eprintln!(
                        "Cannot load {}. {error} Using the packaged map.",
                        path.display()
                    );
                    zones
                }
            };
        }
        Ok(book)
    }

    pub fn zones(&self, map: GameMode) -> &[Zone] {
        &self.0[map as usize]
    }

    /// The local light, snow and road surface approach the next district together.
    /// Placement, music and the HUD still change at the exact boundary.
    pub fn transition(&self, map: GameMode, d: f32) -> (&Zone, &Zone, f32) {
        let i = map.zone_index(d);
        let zones = self.zones(map);
        let current = &zones[i];
        let remaining = f32::from(map.route().zones[i].1) - d;
        let t = (1.0 - remaining / 180.0).clamp(0.0, 1.0);
        match zones.get(i + 1) {
            Some(next) => (current, next, t * t * (3.0 - 2.0 * t)),
            None => (current, current, 0.0),
        }
    }

    pub fn zone(&self, map: GameMode, distance: f32) -> &Zone {
        &self.zones(map)[map.zone_index(distance)]
    }
}

fn parse(mode: GameMode, json: &str) -> Result<Vec<Zone>, String> {
    let mut zones: Vec<Zone> =
        serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let route = mode.route();
    if zones.len() != route.zones.len() {
        return Err(format!("{} needs {} zones.", route.name, route.zones.len()));
    }
    let mut start = 0;
    for (zone, &(district, end)) in zones.iter_mut().zip(route.zones) {
        if zone.district != district {
            return Err(format!("Expected {district:?} at {start} m."));
        }
        zone.validate(start, end)?;
        zone.sites.sort_by_key(|s| s.at);
        start = end;
    }
    Ok(zones)
}

impl Zone {
    fn validate(&self, start: u16, end: u16) -> Result<(), String> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > 26
            || self.name.contains(char::is_control)
        {
            return Err("Use 1 to 26 printable characters for the zone name.".into());
        }
        if !(0.0..24.0).contains(&self.hour) || self.trees_per_100m > 40 {
            return Err(format!("Check the hour and tree density in {}.", self.name));
        }
        self.validate_sites(start, end)
    }

    fn validate_sites(&self, start: u16, end: u16) -> Result<(), String> {
        if self.sites.len() > 512 {
            return Err(format!("Too many sites in {}.", self.name));
        }
        let mut halls = 0;
        for site in &self.sites {
            site.validate(start, end)?;
            halls += usize::from(site.kind == Kind::Object(Model::TownHall));
        }
        if halls != usize::from(self.district == District::Town) {
            return Err("Put one town hall in the last zone only.".into());
        }
        Ok(())
    }
}

impl Site {
    fn validate(&self, start: u16, end: u16) -> Result<(), String> {
        let valid = (start..end).contains(&self.at)
            && (-34..=34).contains(&self.x)
            && (1..=self.kind.max_count()).contains(&self.count)
            && (-180..=180).contains(&self.yaw)
            && self.stars_fit();
        if !valid || !self.fits_zone(start, end) {
            return Err(format!(
                "Check the site at {} m in the zone from {start} to {end} m.",
                self.at
            ));
        }
        Ok(())
    }

    fn stars_fit(&self) -> bool {
        match self.kind {
            Kind::Host(_) => (1..=HostKind::MAX_STARS).contains(&self.stars),
            _ => self.stars == 0,
        }
    }

    fn row_fits(&self, intervals: f32, start: u16, end: u16) -> bool {
        let half = self.kind.spacing() * intervals * 0.5;
        let yaw = f32::from(self.yaw).to_radians();
        let span = (half * yaw.sin()).abs();
        f32::from(self.at - start) >= span
            && f32::from(end - self.at) > span
            && f32::from(self.x.abs()) + (half * yaw.cos()).abs() <= crate::config::PISTE_HALF_WIDTH
    }

    fn fits_zone(&self, start: u16, end: u16) -> bool {
        let margin = f32::from((self.at - start).min(end - self.at));
        let n = f32::from(self.count) - 1.0;
        match self.kind {
            Kind::School | Kind::Skiers | Kind::Sledders | Kind::Bobsledders => {
                f32::from(end - self.at) > n * 2.8
            }
            Kind::Guests => margin >= 3.0,
            Kind::Lift => (self.x, self.yaw) == (0, 0),
            Kind::Object(Model::GrandArch) => self.yaw == 0,
            Kind::Parking | Kind::Orchard | Kind::FenceLine | Kind::BusQueue => {
                self.row_fits(n, start, end)
            }
            Kind::Object(Model::TownHall) => margin >= 20.0,
            _ => true,
        }
    }
}

impl Kind {
    fn max_count(self) -> u8 {
        match self {
            Kind::Object(_) | Kind::Host(_) | Kind::Lift => 1,
            Kind::Parking | Kind::FenceLine | Kind::BusQueue => 9,
            Kind::Orchard => 12,
            _ => 24,
        }
    }

    pub(crate) fn spacing(self) -> f32 {
        match self {
            Kind::Parking => 3.45,
            Kind::Orchard => 5.2,
            Kind::FenceLine => 3.94,
            Kind::BusQueue => 1.35,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipped_billboards_are_spaced_apart_at_landings_and_destinations() {
        let maps = MapBook::default();
        for (mode, budget) in GameMode::ALL.into_iter().zip([1, 2, 3, 4]) {
            let route = mode.route();
            let sites = maps
                .zones(mode)
                .iter()
                .flat_map(|z| &z.sites)
                .collect::<Vec<_>>();
            let mut seen = std::collections::HashSet::new();
            let mut previous = 0;
            for site in &sites {
                let Kind::Object(model) = site.kind else {
                    continue;
                };
                if !model.is_billboard() {
                    continue;
                }
                assert!(seen.insert(model), "{mode:?} repeats {model:?}");
                assert!(site.at - previous > 300);
                previous = site.at;
                let landing = route
                    .ramps
                    .iter()
                    .any(|&(at, _)| (at + 12..=at + 45).contains(&site.at));
                let entrance = route
                    .zones
                    .iter()
                    .any(|&(_, end)| end.abs_diff(site.at) <= 60);
                let junction = route.crossings.iter().any(|at| at.abs_diff(site.at) <= 30);
                let gazebo = sites
                    .iter()
                    .any(|s| s.kind == Kind::Object(Model::Gazebo) && s.at.abs_diff(site.at) <= 10);
                if model == Model::BillboardAterizat {
                    assert!(landing);
                } else {
                    assert!(entrance || junction || gazebo);
                }
            }
            assert!(seen.len() <= budget);
        }
    }

    #[test]
    fn every_map_has_all_host_types_and_no_repeated_name() {
        let maps = MapBook::default();
        for mode in GameMode::ALL {
            for kind in HostKind::ALL {
                let count = maps
                    .zones(mode)
                    .iter()
                    .flat_map(|z| &z.sites)
                    .filter(|s| s.kind == Kind::Host(kind))
                    .count();
                let names = (0..count)
                    .map(|i| kind.name(i))
                    .collect::<std::collections::HashSet<_>>();
                assert!(count > 0, "{mode:?} has no {kind:?}");
                assert_eq!(names.len(), count, "{mode:?} repeats a {kind:?}");
            }
        }
    }

    #[test]
    fn reject_invalid_scenery_without_changing_the_route() {
        let map = GameMode::Direct;
        let original: serde_json::Value = serde_json::from_str(FILES[map as usize].1).unwrap();
        for (field, bad) in [
            ("district", serde_json::json!("congress")),
            ("hour", serde_json::json!(24)),
            ("distance", serde_json::json!(4000)),
            ("season", serde_json::json!("unknown")),
            ("trees_per_100m", serde_json::json!(41)),
        ] {
            let mut data = original.clone();
            data[0][field] = bad;
            assert!(parse(map, &data.to_string()).is_err(), "{field}");
        }
        for site in [
            serde_json::json!({"at":1460,"kind":"garage","x":0}),
            serde_json::json!({"at":100,"kind":"lift","x":6}),
            serde_json::json!({"at":100,"kind":"grand_arch","x":0,"yaw":50}),
            serde_json::json!({"at":1450,"kind":"school","x":0,"count":20}),
            serde_json::json!({"at":1400,"kind":"orchard","x":31,"count":10}),
            serde_json::json!({"at":0,"kind":"fence_line","x":0,"count":4,"yaw":15}),
            serde_json::json!({"at":60,"kind":"town_hall","x":0}),
            serde_json::json!({"at":60,"kind":"ramp","x":0}),
            serde_json::json!({"at":60,"kind":"hotel","x":0}),
            serde_json::json!({"at":60,"kind":"motel","x":0,"stars":6}),
            serde_json::json!({"at":60,"kind":"hostel","x":0,"stars":3,"count":2}),
            serde_json::json!({"at":60,"kind":"pine","x":0,"stars":3}),
        ] {
            let mut data = original.clone();
            data[0]["sites"][0] = site;
            assert!(parse(map, &data.to_string()).is_err());
        }
        let mut at_boundary = original.clone();
        at_boundary[1]["sites"][0] =
            serde_json::json!({"at":1460,"kind":"fence_line","x":8,"count":4});
        assert!(parse(map, &at_boundary.to_string()).is_ok());
        let mut no_hall = original;
        no_hall[1]["sites"] = serde_json::json!([]);
        assert!(parse(map, &no_hall.to_string()).is_err());
    }
}
