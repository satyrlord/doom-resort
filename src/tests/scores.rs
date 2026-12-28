use super::common::with_test_dir;
use crate::{
    scores::{HighScoreEntry, HighScoreStore, ScoreMap},
    state::GameMode,
};

#[test]
fn highscore_round_trip_and_sorting() {
    let mut store = HighScoreStore::default();
    store.record(HighScoreEntry {
        mode: ScoreMap::Map(GameMode::Standard),
        score: 1200,
        total_lei: 500_000,
        bystanders: 12,
        max_combo: 9,
        elapsed_secs: 280,
    });
    let idx = store.record(HighScoreEntry {
        mode: ScoreMap::Map(GameMode::Extended),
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
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        let entry = HighScoreEntry {
            mode: ScoreMap::Map(GameMode::Standard),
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
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 2);

        assert!(dir.join("scores.json.lock").is_file());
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
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 4);
    });
}

#[test]
fn tied_scores_track_the_inserted_run_and_normalize_loaded_files() {
    let tie = HighScoreEntry {
        mode: ScoreMap::Map(GameMode::Standard),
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

    with_test_dir(|dir| {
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

#[test]
fn failed_score_save_removes_the_temporary_file() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        std::fs::create_dir(&path).unwrap();
        assert!(HighScoreStore::default().save_to_path(&path).is_err());
        assert!(
            std::fs::read_dir(dir).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".tmp"))
        );
    });
}

#[test]
fn score_storage_never_moves_a_directory_or_its_contents() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("keep.txt"), "keep").unwrap();
        let mut store = HighScoreStore::load_from_path(&path);
        assert!(store.save_to_path(&path).is_err());
        assert_eq!(std::fs::read(path.join("keep.txt")).unwrap(), b"keep");
        assert!(!dir.join("scores.json.unreadable-1").exists());
    });
}

fn score(value: u64) -> HighScoreEntry {
    HighScoreEntry {
        mode: ScoreMap::Map(GameMode::Standard),
        score: value,
        total_lei: 500,
        bystanders: 0,
        max_combo: 1,
        elapsed_secs: 15,
    }
}

#[test]
fn two_sessions_keep_each_others_scores_even_after_a_tie() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        let mut first = HighScoreStore::load_from_path(&path);
        let mut second = HighScoreStore::load_from_path(&path);
        first.record(score(5));
        first.save_to_path(&path).unwrap();
        second.record(score(5));
        second.save_to_path(&path).unwrap();
        assert_eq!(second.last_inserted_index, Some(1));
        first.record(score(10));
        first.save_to_path(&path).unwrap();
        first.save_to_path(&path).unwrap();
        let saved = HighScoreStore::load_from_path(&path);
        assert_eq!(saved.entries, [score(10), score(5), score(5)]);
    });
}

#[test]
fn score_save_does_not_replace_a_preexisting_temporary_file() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        let other = dir.join("scores.json.tmp");
        std::fs::write(&other, "other session").unwrap();
        let mut store = HighScoreStore::default();
        store.record(score(42));
        store.save_to_path(&path).unwrap();
        assert_eq!(std::fs::read(&other).unwrap(), b"other session");
        assert_eq!(HighScoreStore::load_from_path(&path).entries, [score(42)]);
    });
}

#[test]
fn overlapping_score_saves_retain_each_completed_run_once() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        let barrier = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for value in 1..=8 {
                let (path, barrier) = (&path, &barrier);
                scope.spawn(move || {
                    let mut store = HighScoreStore::load_from_path(path);
                    store.record(score(value));
                    barrier.wait();
                    store.save_to_path(path).unwrap();
                });
            }
        });
        let saved = HighScoreStore::load_from_path(&path);
        assert_eq!(saved.entries, (1..=8).rev().map(score).collect::<Vec<_>>());
    });
}

#[test]
fn save_rechecks_a_damaged_file_and_keeps_unsaved_runs_on_retry() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        std::fs::write(&path, "broken").unwrap();
        let mut store = HighScoreStore::load_from_path(&path);
        store.record(score(23));
        let lock = dir.join("scores.json.lock");
        std::fs::create_dir(&lock).unwrap();
        assert!(store.save_to_path(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"broken");
        std::fs::remove_dir(lock).unwrap();
        let mut repaired = HighScoreStore::default();
        repaired.record(score(10));
        std::fs::write(&path, serde_json::to_vec(&repaired).unwrap()).unwrap();
        store.record(score(11));
        store.save_to_path(&path).unwrap();
        assert!(!dir.join("scores.json.unreadable-1").exists());
        assert_eq!(
            HighScoreStore::load_from_path(&path).entries,
            [score(23), score(11), score(10)]
        );
    });
}

#[test]
fn old_scores_keep_their_labels_when_maps_join_the_shared_top_ten() {
    with_test_dir(|dir| {
        let path = dir.join("scores.json");
        let prior = [ScoreMap::ResortTour, ScoreMap::EndlessCarnival]
            .map(|mode| HighScoreEntry { mode, ..score(700) });
        let json = serde_json::json!({"entries":prior});
        assert_eq!(json["entries"][0]["mode"], "ResortTour");
        assert_eq!(json["entries"][1]["mode"], "EndlessCarnival");
        std::fs::write(&path, json.to_string()).unwrap();
        let mut store = HighScoreStore::load_from_path(&path);
        for map in GameMode::ALL {
            store.record(HighScoreEntry {
                mode: ScoreMap::Map(map),
                ..score(1000)
            });
        }
        store.save_to_path(&path).unwrap();
        let saved = HighScoreStore::load_from_path(&path);
        assert_eq!(&saved.entries[4..], &prior);
        assert_eq!(saved.entries[2].mode, ScoreMap::Map(GameMode::Scenic));
        assert!(!dir.join("scores.json.unreadable-1").exists());
    });
}
