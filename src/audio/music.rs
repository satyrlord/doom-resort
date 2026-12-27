use super::balkan_synth::SAMPLE_RATE;
use crate::config::{zone_for_distance, TOUR_DISTANCE};
use crate::state::{AppState, GameMode};
use rodio::{source::UniformSourceIterator, Decoder};
use std::io::Cursor;
use std::path::{Path, PathBuf};

// File, gain and quiet lead-in (ms). Match the first 95 seconds to Cocek (-15.2 LUFS).
const TRACKS: [(&str, f32, usize); 5] = [
    ("main-menu.mp3", 0.66, 340),
    ("level-1.mp3", 0.51, 600),
    ("level-2.mp3", 0.70, 260),
    ("level-3.mp3", 1.00, 0),
    ("level-4.mp3", 0.68, 0),
];

pub fn slot(state: AppState, mode: GameMode, distance: f32) -> usize {
    match state {
        AppState::Menu | AppState::Report => 0,
        AppState::FinaleClimax => 4,
        AppState::Playing | AppState::Paused => {
            if mode == GameMode::ResortTour && distance >= TOUR_DISTANCE {
                4
            } else {
                zone_for_distance(distance).index as usize
            }
        }
    }
}

pub fn soundtrack() -> [Option<PathBuf>; 5] {
    let root = bevy::asset::io::file::FileAssetReader::get_base_path()
        .join(crate::game_assets().file_path)
        .join("soundtrack");
    TRACKS.map(|(name, _, _)| {
        let path = root.join(name);
        path.is_file().then_some(path)
    })
}

pub type Stream = Box<dyn Iterator<Item = f32> + Send>;

pub fn open(path: &Path, looped: bool) -> Result<Stream, Box<dyn std::error::Error>> {
    // Load compressed audio on the worker. Loop without retaining decoded minutes of PCM.
    let data = Cursor::new(std::fs::read(path)?);
    let rate = SAMPLE_RATE as u32;
    let mut samples: Stream = if looped {
        let decoder = Decoder::new_looped(data)?;
        Box::new(UniformSourceIterator::<_, f32>::new(decoder, 2, rate))
    } else {
        let decoder = Decoder::new(data)?;
        Box::new(UniformSourceIterator::<_, f32>::new(decoder, 2, rate))
    };
    for (name, gain, skip_ms) in TRACKS {
        if path.ends_with(Path::new("soundtrack").join(name)) {
            let skip = skip_ms * SAMPLE_RATE as usize / 1000 * 2;
            samples.by_ref().take(skip).for_each(drop);
            return Ok(Box::new(samples.map(move |sample| sample * gain)));
        }
    }
    let mut samples = samples.peekable();
    if samples.peek().is_none() {
        return Err("The file has no audio.".into());
    }
    Ok(Box::new(samples))
}

const FADE_FRAMES: usize = (SAMPLE_RATE * 0.6) as usize;

#[derive(Default)]
pub struct Player {
    current: Option<Stream>,
    outgoing: Option<Stream>,
    remaining: usize,
    ended: bool,
}

impl Player {
    pub fn switch(&mut self, stream: Option<Stream>) {
        self.outgoing = std::mem::replace(&mut self.current, stream);
        self.remaining = FADE_FRAMES;
        self.ended = false;
    }

    /// Report the end of the current stream once.
    pub fn take_ended(&mut self) -> bool {
        std::mem::take(&mut self.ended)
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        fn frame(stream: &mut Option<Stream>) -> (f32, f32) {
            let Some(s) = stream else {
                return (0.0, 0.0);
            };
            let Some(l) = s.next() else {
                *stream = None;
                return (0.0, 0.0);
            };
            (l, s.next().unwrap_or_default())
        }
        let had_stream = self.current.is_some();
        let (l, r) = frame(&mut self.current);
        self.ended |= had_stream && self.current.is_none();
        if self.remaining == 0 {
            return (l, r);
        }
        let (old_l, old_r) = frame(&mut self.outgoing);
        let mix = self.remaining as f32 / FADE_FRAMES as f32;
        self.remaining -= 1;
        if self.remaining == 0 {
            self.outgoing = None;
        }
        (l + (old_l - l) * mix, r + (old_r - r) * mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ZONE_1_END, ZONE_2_END, ZONE_3_END};

    #[test]
    fn soundtrack_follows_zone_boundaries_and_only_wraps_in_endless() {
        for mode in [GameMode::ResortTour, GameMode::EndlessCarnival] {
            assert_eq!(slot(AppState::Menu, mode, 0.0), 0);
            assert_eq!(slot(AppState::Report, mode, TOUR_DISTANCE), 0);
            assert_eq!(slot(AppState::Playing, mode, 0.0), 1);
            for (end, zone) in [(ZONE_1_END, 1), (ZONE_2_END, 2), (ZONE_3_END, 3)] {
                assert_eq!(slot(AppState::Playing, mode, end - 0.1), zone);
                assert_eq!(slot(AppState::Playing, mode, end), zone + 1);
                assert_eq!(slot(AppState::Paused, mode, end), zone + 1);
            }
        }
        assert_eq!(
            slot(AppState::Playing, GameMode::EndlessCarnival, TOUR_DISTANCE),
            1
        );
        assert_eq!(
            slot(AppState::Playing, GameMode::ResortTour, TOUR_DISTANCE),
            4
        );
        assert_eq!(
            slot(AppState::FinaleClimax, GameMode::ResortTour, TOUR_DISTANCE),
            4
        );
    }

    #[test]
    fn crossfade_replaces_both_channels_and_fades_to_silence_if_missing() {
        let mut p = Player::default();
        p.switch(Some(Box::new([1.0, 0.0].into_iter().cycle())));
        for _ in 0..FADE_FRAMES {
            p.next_frame();
        }
        p.switch(Some(Box::new([0.0, 1.0].into_iter().cycle())));
        for i in 0..=FADE_FRAMES {
            let (l, r) = p.next_frame();
            assert!((l + r - 1.0).abs() < 1e-6);
            assert!((r - i as f32 / FADE_FRAMES as f32).abs() < 1e-6);
        }
        p.switch(None);
        for _ in 0..FADE_FRAMES {
            p.next_frame();
        }
        assert_eq!(p.next_frame(), (0.0, 0.0));
    }
}
