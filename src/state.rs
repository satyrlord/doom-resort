use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::config::COMBO_TIMEOUT;

pub const HIGHSCORE_PATH: &str = "doom_resort_scores.json";

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
    Paused,
    FinaleClimax,
    Report,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    ResortTour,
    EndlessCarnival,
}

impl GameMode {
    pub fn label(self) -> &'static str {
        match self {
            GameMode::ResortTour => "Resort Tour",
            GameMode::EndlessCarnival => "Endless Carnival",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MusicMode {
    #[default]
    Soundtrack,
    CustomPlaylist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemCategory {
    Vehicle,
    Building,
    Landmark,
    Nature,
    Prop,
    Gondola,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmashSfxKind {
    Wood,
    Glass,
    Concrete,
    Car,
    Tree,
}

#[derive(Resource, Clone, Debug)]
pub struct GameSession {
    pub mode: GameMode,
    pub lap: u32,
    pub finale_timer: f32,
    pub ski_school_hits: u32,
    pub last_tier: u8,
    pub music_mode: MusicMode,
    pub music_enabled: bool,
    pub sound_enabled: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub status_toast: Option<(String, f32)>,
}

impl Default for GameSession {
    fn default() -> Self {
        Self {
            mode: GameMode::ResortTour,
            lap: 1,
            finale_timer: 0.0,
            ski_school_hits: 0,
            last_tier: 1,
            music_mode: MusicMode::Soundtrack,
            music_enabled: true,
            sound_enabled: true,
            music_volume: 0.65,
            sfx_volume: 0.85,
            status_toast: None,
        }
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub struct RunStats {
    pub score: u64,
    pub total_lei: u64,
    pub bystanders_tumbled: u32,
    pub hats_knocked_off: u32,
    pub max_diameter_m: f32,
    pub combo: u32,
    pub combo_timer: f32,
    pub max_combo: u32,
    pub distance_m: f32,
    pub elapsed_secs: f32,
    pub palaces_flattened: u32,
    pub itemized: BTreeMap<String, (u32, u64)>,
}

impl RunStats {
    pub fn multiplier(&self) -> f32 {
        1.0 + (self.combo.min(80) as f32) * 0.08
    }

    pub fn record_property(&mut self, name: &str, lei: u64, base_score: u64) -> u64 {
        self.combo += 1;
        self.combo_timer = COMBO_TIMEOUT;
        self.max_combo = self.max_combo.max(self.combo);
        self.total_lei += lei;
        let entry = self.itemized.entry(name.to_string()).or_default();
        entry.0 += 1;
        entry.1 += lei;
        let gained = ((base_score as f32) * self.multiplier()).round() as u64;
        self.score += gained;
        gained
    }

    pub fn stamp_label(&self) -> &'static str {
        if self.total_lei >= 40_000_000 {
            "PLAN DEPASIT 420%!"
        } else if self.total_lei >= 20_000_000 {
            "CATASTROFA FESTIVA!"
        } else if self.total_lei >= 8_000_000 {
            "TOVARASUL AVALANSA!"
        } else if self.total_lei >= 2_500_000 {
            "AVIZ FAVORABIL!"
        } else {
            "INCALZIRE DE SEZON"
        }
    }

    pub fn intensity(&self) -> f32 {
        let combo_part = (self.combo as f32 / 30.0).clamp(0.0, 1.0);
        let active_part = (self.combo_timer / COMBO_TIMEOUT).clamp(0.0, 1.0);
        (combo_part * 0.72 + active_part * 0.28).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HighScoreEntry {
    pub mode: GameMode,
    pub score: u64,
    pub total_lei: u64,
    pub bystanders: u32,
    pub max_combo: u32,
    pub elapsed_secs: u32,
}

#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct HighScoreStore {
    pub entries: Vec<HighScoreEntry>,
    #[serde(skip)]
    pub last_inserted_index: Option<usize>,
    /// The file on disk could not be read. Set it aside before the next save.
    #[serde(skip)]
    unreadable_file: bool,
}

fn score_sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn score_order(a: &HighScoreEntry, b: &HighScoreEntry) -> std::cmp::Ordering {
    b.score
        .cmp(&a.score)
        .then_with(|| b.total_lei.cmp(&a.total_lei))
}

impl HighScoreStore {
    pub fn load_from_path(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let error = match std::fs::read_to_string(path) {
            Ok(data) => match serde_json::from_str::<Self>(&data) {
                Ok(mut store) => {
                    store.entries.sort_by(score_order);
                    store.entries.truncate(10);
                    return store;
                }
                Err(error) => error.to_string(),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => return Self::default(),
            Err(error) => error.to_string(),
        };
        eprintln!("Cannot read scores from {}. {error}", path.display());
        Self {
            unreadable_file: true,
            ..Self::default()
        }
    }

    /// Replace the score file in one step. An unreadable file is renamed, never overwritten.
    pub fn save_to_path(&mut self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        let json = serde_json::to_string_pretty(self)?;
        let temp = score_sibling(path, ".tmp");
        std::fs::write(&temp, json)?;
        let result = self
            .preserve_unreadable(path)
            .and_then(|()| std::fs::rename(&temp, path));
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }

    fn preserve_unreadable(&mut self, path: &Path) -> std::io::Result<()> {
        if !self.unreadable_file {
            return Ok(());
        }
        let mut number = 1_u64;
        let backup = loop {
            let candidate = score_sibling(path, &format!(".unreadable-{number}"));
            if !candidate.try_exists()? {
                break candidate;
            }
            number += 1;
        };
        match std::fs::rename(path, &backup) {
            Ok(()) => eprintln!("Kept the unreadable score file as {}.", backup.display()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        self.unreadable_file = false;
        Ok(())
    }

    pub fn record(&mut self, entry: HighScoreEntry) -> Option<usize> {
        let mut tagged: Vec<(bool, HighScoreEntry)> = self
            .entries
            .drain(..)
            .map(|existing| (false, existing))
            .chain(std::iter::once((true, entry)))
            .collect();
        tagged.sort_by(|(_, a), (_, b)| score_order(a, b));
        tagged.truncate(10);
        let idx = tagged.iter().position(|(inserted, _)| *inserted);
        self.entries = tagged.into_iter().map(|(_, item)| item).collect();
        self.last_inserted_index = idx;
        idx
    }
}

#[derive(Event, Clone, Debug)]
pub struct DestructionPopupEvent {
    pub label: String,
    pub detail: String,
    pub big: bool,
    pub gold: bool,
}

#[derive(Event, Clone, Debug)]
pub struct TierUpEvent {
    pub new_tier: u8,
    pub unlocked_label: &'static str,
}

/// Handle scoring and the cartoon tumble together, once per bystander.
#[derive(Event, Clone, Debug)]
pub struct BystanderReactionEvent {
    pub entity: Entity,
    pub impact_origin: Vec3,
    pub impact_velocity: Vec3,
    pub is_slam: bool,
}

#[derive(Event, Clone, Debug)]
pub struct DebrisBurstEvent {
    pub origin: Vec3,
    pub velocity: Vec3,
    pub count: u32,
    pub kind: SmashSfxKind,
    pub scale: f32,
}

#[derive(Event, Clone, Debug)]
pub struct ScreenShakeEvent {
    pub strength: f32,
}

#[derive(Event, Clone, Debug)]
pub struct GroundSlamWaveEvent {
    pub origin: Vec3,
    pub max_radius: f32,
}

#[derive(Event, Clone, Debug)]
pub struct SnowBurstEvent {
    pub origin: Vec3,
    pub velocity: Vec3,
    pub count: u32,
    pub spread: f32,
    pub confetti: bool,
}

#[derive(Event, Clone, Debug)]
pub struct TrophyAttachEvent {
    pub kind_index: u8,
}

#[derive(Event, Clone, Copy, Debug)]
pub struct StartRunEvent {
    pub mode: GameMode,
}

#[derive(Event, Clone, Copy, Debug)]
pub struct FinishRunEvent;

pub fn fmt_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

pub fn fmt_lei(n: u64) -> String {
    format!("{} LEI", fmt_commas(n))
}

pub fn fmt_time(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highscore_round_trip_and_sorting() {
        let mut store = HighScoreStore::default();
        store.record(HighScoreEntry {
            mode: GameMode::ResortTour,
            score: 1200,
            total_lei: 500_000,
            bystanders: 12,
            max_combo: 9,
            elapsed_secs: 280,
        });
        let idx = store.record(HighScoreEntry {
            mode: GameMode::EndlessCarnival,
            score: 9800,
            total_lei: 4_200_000,
            bystanders: 44,
            max_combo: 31,
            elapsed_secs: 340,
        });
        assert_eq!(idx, Some(0));

        let json = serde_json::to_string(&store).unwrap();
        let decoded: HighScoreStore = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.entries.len(), 2);
        assert_eq!(decoded.entries[0].score, 9800);
        assert_eq!(decoded.entries[1].total_lei, 500_000);
    }

    #[test]
    fn saving_keeps_an_unreadable_score_file() {
        crate::tests::with_test_dir(|dir| {
            let path = dir.join("scores.json");
            let entry = HighScoreEntry {
                mode: GameMode::ResortTour,
                score: 1200,
                total_lei: 500_000,
                bystanders: 12,
                max_combo: 9,
                elapsed_secs: 280,
            };

            // The first run has no score file.
            let mut store = HighScoreStore::load_from_path(&path);
            store.record(entry.clone());
            store.save_to_path(&path).unwrap();
            store = HighScoreStore::load_from_path(&path);
            store.save_to_path(&path).unwrap();
            assert_eq!(HighScoreStore::load_from_path(&path).entries, [entry]);
            assert_eq!(std::fs::read_dir(dir).unwrap().count(), 1);

            for (n, damaged) in [&b"{\"entries\": ["[..], &[0xff, 0xfe][..]]
                .iter()
                .enumerate()
            {
                std::fs::write(&path, damaged).unwrap();
                let mut store = HighScoreStore::load_from_path(&path);
                assert!(store.entries.is_empty());
                // Loading must not touch the file.
                assert_eq!(std::fs::read(&path).unwrap(), *damaged);
                store.save_to_path(&path).unwrap();
                store.save_to_path(&path).unwrap();
                let backup = dir.join(format!("scores.json.unreadable-{}", n + 1));
                assert_eq!(std::fs::read(backup).unwrap(), *damaged);
            }
            assert_eq!(std::fs::read_dir(dir).unwrap().count(), 3);
        });
    }

    #[test]
    fn tied_scores_track_the_inserted_run_and_normalize_loaded_files() {
        let tie = HighScoreEntry {
            mode: GameMode::ResortTour,
            score: 500,
            total_lei: 100_000,
            bystanders: 2,
            max_combo: 2,
            elapsed_secs: 30,
        };
        let mut store = HighScoreStore::default();
        assert_eq!(store.record(tie.clone()), Some(0));
        assert_eq!(store.record(tie.clone()), Some(1));
        for _ in 2..10 {
            store.record(tie.clone());
        }
        assert_eq!(store.record(tie.clone()), None);
        assert_eq!(store.last_inserted_index, None);

        crate::tests::with_test_dir(|dir| {
            let path = dir.join("scores.json");
            let mut entries: Vec<HighScoreEntry> = (0..12)
                .map(|score| HighScoreEntry {
                    score,
                    ..tie.clone()
                })
                .collect();
            let raw = serde_json::json!({ "entries": entries });
            std::fs::write(&path, serde_json::to_vec(&raw).unwrap()).unwrap();
            let loaded = HighScoreStore::load_from_path(&path);
            entries.reverse();
            entries.truncate(10);
            assert_eq!(loaded.entries, entries);
        });
    }
}
