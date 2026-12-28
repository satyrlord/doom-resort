//! Local records. Only an explicit save writes files.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::state::{AppState, GameMode, GameSession, RunStats};

pub const HIGHSCORE_PATH: &str = "doom_resort_scores.json";
const SCORE_LIMIT: usize = 10;

/// Keep the original score labels readable without making them playable maps.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScoreMap {
    ResortTour,
    EndlessCarnival,
    #[serde(untagged)]
    Map(GameMode),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HighScoreEntry {
    pub mode: ScoreMap,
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
    #[serde(skip)]
    pub save_failed: bool,
    /// Only unsaved runs are replayed when another game has updated the same file.
    #[serde(skip)]
    pending: Vec<HighScoreEntry>,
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
        match read_scores(path) {
            Ok(Some(store)) => store,
            Ok(None) => Self::default(),
            Err(error) => {
                eprintln!("Cannot read scores from {}. {error}", path.display());
                Self::default()
            }
        }
    }

    pub fn record(&mut self, entry: HighScoreEntry) -> Option<usize> {
        self.pending.push(entry.clone());
        self.insert(entry);
        self.last_inserted_index
    }

    fn insert(&mut self, entry: HighScoreEntry) {
        let index = self
            .entries
            .partition_point(|other| !score_order(other, &entry).is_gt());
        self.last_inserted_index = (index < SCORE_LIMIT).then_some(index);
        if index < SCORE_LIMIT {
            self.entries.insert(index, entry);
            self.entries.truncate(SCORE_LIMIT);
        }
    }

    /// Keep a stable lock across the read, merge, and atomic rename.
    pub fn save_to_path(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(score_sibling(path, ".lock"))?;
        lock.lock()?;
        let mut merged = self.merge_from_disk(path)?;
        let json = serde_json::to_vec_pretty(&merged)?;
        replace_scores(path, &json)?;
        merged.pending.clear();
        merged.save_failed = false;
        *self = merged;
        Ok(())
    }

    fn merge_pending(&self, mut saved: Self) -> Self {
        if self.pending.is_empty() && saved.entries == self.entries {
            saved.last_inserted_index = self.last_inserted_index;
        }
        for entry in &self.pending {
            saved.insert(entry.clone());
        }
        saved
    }

    fn merge_from_disk(&self, path: &Path) -> io::Result<Self> {
        match read_scores(path) {
            Ok(Some(saved)) => Ok(self.merge_pending(saved)),
            Ok(None) => Ok(self.clone()),
            Err(error) if error.kind() == ErrorKind::InvalidData => {
                back_up_invalid_scores(path)?;
                Ok(self.clone())
            }
            Err(error) => Err(error),
        }
    }
}

fn read_scores(path: &Path) -> io::Result<Option<HighScoreStore>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut store: HighScoreStore = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
    store.entries.sort_by(score_order);
    store.entries.truncate(SCORE_LIMIT);
    Ok(Some(store))
}

fn back_up_invalid_scores(path: &Path) -> io::Result<()> {
    let bytes = fs::read(path)?;
    for number in 1_u64.. {
        let backup = score_sibling(path, &format!(".unreadable-{number}"));
        match write_new(&backup, &bytes) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            result => {
                result?;
                eprintln!("Kept the unreadable score file as {}.", backup.display());
                return Ok(());
            }
        }
    }
    Err(io::Error::other("No free backup name."))
}

fn replace_scores(path: &Path, json: &[u8]) -> io::Result<()> {
    let temp = score_sibling(path, &format!(".tmp-{:016x}", rand::random::<u64>()));
    write_new(&temp, json)?;
    fs::rename(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[derive(SystemSet, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct ScoreSet;

pub struct ScorePlugin {
    pub path: Option<PathBuf>,
}

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        let path = self.path.clone();
        let store = path
            .as_ref()
            .map(HighScoreStore::load_from_path)
            .unwrap_or_default();
        app.insert_resource(store).add_systems(
            OnEnter(AppState::Report),
            (record_score, move |mut scores: ResMut<HighScoreStore>| {
                if let Some(path) = &path
                    && let Err(error) = scores.save_to_path(path)
                {
                    scores.save_failed = true;
                    eprintln!("Cannot save scores to {}. {error}", path.display());
                }
            })
                .chain()
                .in_set(ScoreSet),
        );
    }
}

fn record_score(
    session: Res<GameSession>,
    stats: Res<RunStats>,
    mut store: ResMut<HighScoreStore>,
) {
    store.record(HighScoreEntry {
        mode: ScoreMap::Map(session.mode),
        score: stats.score,
        total_lei: stats.total_lei,
        bystanders: stats.bystanders_tumbled,
        max_combo: stats.max_combo,
        elapsed_secs: stats.elapsed_secs.round() as u32,
    });
}
