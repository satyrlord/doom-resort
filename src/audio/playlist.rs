//! Playlist selection, track changes and messages for the desktop controls.

use super::{AudioEngine, AudioSettings, MusicMode, TrackRequest, TrackStatus, music};
use crate::ui::type_face::{fit_label, has_glyph};
use doom_resort::state::{AppState, GameMode};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

impl AudioEngine {
    pub(super) fn toggle_music_mode(&mut self, settings: &mut AudioSettings) {
        match settings.music_mode {
            MusicMode::Soundtrack => {
                if let Some(dir) = &self.custom_folder {
                    self.custom_tracks = scan_tracks(dir);
                }
                if self.custom_tracks.is_empty() {
                    settings.status_toast = Some(("No files in assets/music/".to_string(), 2.8));
                    return;
                }
                settings.music_mode = MusicMode::CustomPlaylist;
                self.current_track_index = 0;
                self.show_track(settings, true);
            }
            MusicMode::CustomPlaylist => {
                settings.select_soundtrack("Music: Resort Soundtrack", 2.4);
            }
        }
    }

    /// Advance the playlist after each track and remove files that fail to load.
    pub(super) fn advance_playlist(&mut self, settings: &mut AudioSettings) {
        while let Ok(status) = self.status_rx.try_recv() {
            // Ignore late reports about a track that was already replaced.
            if status.id() != self.track_id || settings.music_mode != MusicMode::CustomPlaylist {
                continue;
            }
            self.apply_track_status(status, settings);
            // The new track gets a fresh id in sync_track before another status can apply.
            break;
        }
    }

    fn apply_track_status(&mut self, status: TrackStatus, settings: &mut AudioSettings) {
        let failed = matches!(status, TrackStatus::Failed(_));
        if failed {
            if self.remove_current_track(settings) {
                return;
            }
        } else {
            self.current_track_index += 1;
        }
        self.current_track_index %= self.custom_tracks.len().max(1);
        self.playing = None;
        self.show_track(settings, failed);
    }

    fn show_track(&self, settings: &mut AudioSettings, announce: bool) {
        let index = self.current_track_index;
        if let Some(path) = self.custom_tracks.get(index) {
            settings.source_label = track_label(path, index);
            settings.status_toast =
                announce.then(|| (format!("Music: {}", settings.source_label), 2.6));
        }
    }

    fn remove_current_track(&mut self, settings: &mut AudioSettings) -> bool {
        if self.current_track_index < self.custom_tracks.len() {
            self.custom_tracks.remove(self.current_track_index);
        }
        if !self.custom_tracks.is_empty() {
            return false;
        }
        // Keep the failed request until sync_track selects the soundtrack or silence.
        settings.select_soundtrack("No playable files in assets/music/", 2.8);
        true
    }

    pub(super) fn sync_track(
        &mut self,
        state: AppState,
        mode: GameMode,
        settings: &AudioSettings,
        distance: f32,
    ) {
        let path = match settings.music_mode {
            MusicMode::Soundtrack => self.soundtrack[music::slot(state, mode, distance)].as_ref(),
            MusicMode::CustomPlaylist => self.custom_tracks.get(self.current_track_index),
        };
        // Retain the procedural band for installations without a soundtrack.
        let synth = settings.music_mode == MusicMode::Soundtrack
            && self.soundtrack.iter().all(Option::is_none);
        self.params
            .synth_music_enabled
            .store(synth, Ordering::Relaxed);
        if path != self.playing.as_ref() {
            self.playing = path.cloned();
            self.track_id = self.track_id.wrapping_add(1);
            let _ = self.load_tx.send(TrackRequest {
                id: self.track_id,
                mode: settings.music_mode,
                path: self.playing.clone(),
                looped: settings.music_mode == MusicMode::Soundtrack
                    || self.custom_tracks.len() == 1,
            });
        }
    }
}

fn scan_tracks(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            if p.is_file() && matches!(lower.as_str(), "mp3" | "ogg" | "wav" | "flac") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The embedded fonts have Latin glyphs. Leave the actual file path intact.
fn track_label(path: &Path, index: usize) -> String {
    const LIMIT: usize = 32;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .trim();
    if title.is_empty() || !title.chars().all(has_glyph) {
        return format!("Custom Track {}", index + 1);
    }
    fit_label(title, LIMIT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::with_test_dir;

    #[test]
    fn only_supported_files_are_scanned_in_name_order() {
        with_test_dir(|dir| {
            assert!(scan_tracks(&dir.join("missing")).is_empty());
            std::fs::create_dir(dir.join("directory.mp3")).unwrap();
            for name in [
                "2.Wav",
                "1.MP3",
                "4.flAc",
                "3.ogg",
                "README.txt",
                "other.mp4",
            ] {
                std::fs::write(dir.join(name), []).unwrap();
            }
            assert_eq!(
                scan_tracks(dir),
                ["1.MP3", "2.Wav", "3.ogg", "4.flAc"].map(|name| dir.join(name))
            );
        });
    }

    #[test]
    fn long_or_unsupported_titles_fit_the_pause_menu_font() {
        assert_eq!(track_label(Path::new("one track.wav"), 0), "one track");
        assert_eq!(
            track_label(Path::new("Poiana Brașov.mp3"), 0),
            "Poiana Brașov"
        );
        assert_eq!(track_label(Path::new("Снежок.mp3"), 1), "Custom Track 2");
        let long = track_label(Path::new(&"Ș".repeat(150)), 2);
        assert!(long.chars().count() <= 32 && long.ends_with('…'));
    }
}
