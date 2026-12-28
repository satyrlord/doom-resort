use super::balkan_synth::SAMPLE_RATE;
use doom_resort::routes::District;
use doom_resort::state::{AppState, GameMode};
use rodio::{Decoder, source::UniformSourceIterator};
use std::io::Cursor;
use std::path::{Path, PathBuf};

// File, gain and playback offset (ms). Match the first 95 seconds to Cocek (-15.2 LUFS).
const TRACKS: [(&str, f32, usize); 5] = [
    ("main-menu.mp3", 0.66, 340),
    ("level-1.mp3", 0.51, 600),
    ("level-2.mp3", 0.70, 260),
    ("level-3.mp3", 1.00, 0),
    // Bring the first brass entry into the fade before the boulevard band drops out.
    ("level-4.mp3", 0.68, 1_600),
];

pub fn slot(state: AppState, mode: GameMode, distance: f32) -> usize {
    if !matches!(state, AppState::Playing | AppState::Paused) {
        return 0;
    }
    match mode.district(distance) {
        District::Summit => 1,
        District::Village => 2,
        District::Boulevard => 3,
        District::Congress => 4,
        District::Town => 0,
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

const FADE_FRAMES: usize = (SAMPLE_RATE * 1.8) as usize;
const START_FRAMES: usize = (SAMPLE_RATE * 0.35) as usize;

#[derive(Default)]
pub struct Player {
    current: Option<Stream>,
    outgoing: Option<Stream>,
    // A replacement may itself be a fade to silence. Keep only the newest request.
    queued: Option<Option<Stream>>,
    remaining: usize,
    duration: usize,
    ended: bool,
}

impl Player {
    pub fn switch(&mut self, stream: Option<Stream>) {
        if self.remaining > 0 && (self.outgoing.is_some() || self.current.is_some()) {
            self.queued = Some(stream);
            return;
        }
        self.queued = None;
        self.outgoing = std::mem::replace(&mut self.current, stream);
        self.duration = if self.outgoing.is_some() && self.current.is_some() {
            FADE_FRAMES
        } else {
            START_FRAMES
        };
        self.remaining = self.duration;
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
        self.ended |= had_stream && self.current.is_none() && self.queued.is_none();
        if self.remaining == 0 {
            return (l, r);
        }
        let (old_l, old_r) = frame(&mut self.outgoing);
        // Equal power keeps the level steady between unrelated performances.
        let t = 1.0 - self.remaining as f32 / self.duration as f32;
        let angle = t * t * (3.0 - 2.0 * t) * std::f32::consts::FRAC_PI_2;
        let (incoming, outgoing) = angle.sin_cos();
        self.remaining -= 1;
        if self.remaining == 0 {
            self.outgoing = None;
            if let Some(next) = self.queued.take() {
                self.switch(next);
            }
        }
        (
            old_l * outgoing + l * incoming,
            old_r * outgoing + r * incoming,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_map_plays_only_its_districts_and_continues_the_menu_theme_after_town() {
        for (mode, slots) in GameMode::ALL.into_iter().zip([
            vec![1, 0],
            vec![1, 2, 0],
            vec![1, 2, 3, 0],
            vec![1, 2, 3, 4, 0],
        ]) {
            let mut start = 0.0;
            for (&(_, end), expected) in mode.route().zones.iter().zip(slots) {
                for state in [AppState::Playing, AppState::Paused] {
                    assert_eq!(slot(state, mode, start), expected);
                    assert_eq!(slot(state, mode, f32::from(end) - 0.1), expected);
                }
                start = f32::from(end);
            }
            for state in [
                AppState::Menu,
                AppState::Playing,
                AppState::FinaleClimax,
                AppState::Report,
            ] {
                assert_eq!(slot(state, mode, mode.distance()), 0);
            }
        }
    }

    #[test]
    fn crossfade_replaces_both_channels_and_fades_to_silence_if_missing() {
        let mut p = Player::default();
        p.switch(Some(Box::new([1.0, 0.0].into_iter().cycle())));
        for _ in 0..FADE_FRAMES {
            p.next_frame();
        }
        p.switch(Some(Box::new([0.0, 1.0].into_iter().cycle())));
        let mut previous = (1.0_f32, 0.0_f32);
        for _ in 0..=FADE_FRAMES {
            let (l, r) = p.next_frame();
            assert!((l * l + r * r - 1.0).abs() < 1e-6);
            assert!((l - previous.0).abs() < 0.00004 && (r - previous.1).abs() < 0.00004);
            previous = (l, r);
        }
        assert_eq!(previous, (0.0, 1.0));
        p.switch(None);
        for _ in 0..FADE_FRAMES {
            p.next_frame();
        }
        assert_eq!(p.next_frame(), (0.0, 0.0));
    }

    #[test]
    fn immediate_report_during_a_crossfade_keeps_the_mix_continuous() {
        let mut player = Player::default();
        let pan =
            |left: f32, right: f32| Some(Box::new([left, right].into_iter().cycle()) as Stream);
        player.switch(pan(1.0, 0.0));
        for _ in 0..START_FRAMES {
            player.next_frame();
        }
        player.switch(pan(0.0, 1.0));
        for _ in 0..FADE_FRAMES / 2 {
            player.next_frame();
        }
        let before = player.next_frame();
        player.switch(None);
        player.switch(pan(0.3, 0.7));
        let after = player.next_frame();
        assert!((before.0 - after.0).abs() < 0.00004 && (before.1 - after.1).abs() < 0.00004);
        for _ in 0..FADE_FRAMES * 2 {
            player.next_frame();
        }
        assert_eq!(player.next_frame(), (0.3, 0.7));
    }

    #[test]
    fn switch_during_menu_fade_in_keeps_the_current_level() {
        let mut player = Player::default();
        player.switch(Some(Box::new(std::iter::repeat(0.65))));
        for _ in 0..START_FRAMES / 3 {
            player.next_frame();
        }
        let before = player.next_frame().0;
        player.switch(Some(Box::new(std::iter::repeat(0.34))));
        assert!((player.next_frame().0 - before).abs() < 0.0002);
    }
}
