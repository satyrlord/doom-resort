//! Audio controls and display status for the desktop session.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MusicMode {
    #[default]
    Soundtrack,
    CustomPlaylist,
}

#[derive(Resource, Clone, Debug)]
pub struct AudioSettings {
    pub music_mode: MusicMode,
    pub music_enabled: bool,
    pub sound_enabled: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub status_toast: Option<(String, f32)>,
    pub source_label: String,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_mode: MusicMode::Soundtrack,
            music_enabled: true,
            sound_enabled: true,
            music_volume: 0.65,
            sfx_volume: 0.85,
            status_toast: None,
            source_label: "Resort Soundtrack".into(),
        }
    }
}

impl AudioSettings {
    pub(super) fn select_soundtrack(&mut self, message: &str, duration: f32) {
        self.music_mode = MusicMode::Soundtrack;
        self.source_label = "Resort Soundtrack".into();
        self.status_toast = Some((message.into(), duration));
    }

    pub(super) fn adjust(&mut self, action: AudioAction) {
        let adjust = |volume: f32, steps: i8| (volume + f32::from(steps) * 0.1).clamp(0.0, 1.0);
        match action {
            AudioAction::ToggleMusic => self.music_enabled = !self.music_enabled,
            AudioAction::ToggleSound => self.sound_enabled = !self.sound_enabled,
            AudioAction::MusicVolume(delta) => self.music_volume = adjust(self.music_volume, delta),
            AudioAction::SoundVolume(delta) => self.sfx_volume = adjust(self.sfx_volume, delta),
            AudioAction::Click | AudioAction::SwitchSource => {}
        }
    }

    pub(super) fn tick_toast(&mut self, dt: f32) {
        if let Some((_, remaining)) = &mut self.status_toast {
            *remaining -= dt;
            if *remaining <= 0.0 {
                self.status_toast = None;
            }
        }
    }
}

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioAction {
    SwitchSource,
    ToggleMusic,
    ToggleSound,
    MusicVolume(i8),
    SoundVolume(i8),
    Click,
}
