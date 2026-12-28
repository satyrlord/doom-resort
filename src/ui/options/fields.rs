//! Choices and labels in menu focus order.

use crate::display::{
    AdapterChoice, Adapters, Anisotropy, Antialiasing, FrameCap, RenderScale, VideoProfiles,
    VideoSettings,
};
use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct Fields(pub Vec<Field>, pub AdapterChoice);

pub(super) struct Field {
    pub label: &'static str,
    pub help: &'static str,
    pub toggle: bool,
    pub choices: Vec<Choice>,
}

pub(super) struct Choice {
    pub label: String,
    pub enabled: bool,
    value: Value,
}

type Switch = fn(&mut VideoSettings) -> &mut bool;

enum Value {
    Adapter(AdapterChoice),
    Fullscreen(bool),
    Scale(RenderScale),
    Msaa(Antialiasing),
    Filter(Anisotropy),
    Switch(Switch, bool),
    Limit(FrameCap),
}

impl Choice {
    fn new(label: impl Into<String>, value: Value) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            value,
        }
    }

    fn available(mut self, enabled: bool) -> Self {
        if !enabled {
            self.label.push_str(" (unavailable)");
            self.enabled = false;
        }
        self
    }

    fn selected(&self, profiles: &VideoProfiles) -> bool {
        let mut candidate = *profiles;
        self.select(&mut candidate);
        candidate == *profiles
    }

    pub fn select(&self, profiles: &mut VideoProfiles) {
        let settings = profiles.for_adapter_mut(profiles.adapter);
        match &self.value {
            Value::Adapter(v) => profiles.adapter = *v,
            Value::Fullscreen(v) => settings.fullscreen = *v,
            Value::Scale(v) => settings.scale = *v,
            Value::Msaa(v) => settings.antialiasing = *v,
            Value::Filter(v) => settings.anisotropy = *v,
            Value::Switch(field, v) => *field(settings) = *v,
            Value::Limit(v) => settings.frame_cap = *v,
        }
    }
}

impl Field {
    fn list(label: &'static str, help: &'static str, choices: Vec<Choice>) -> Self {
        Self {
            label,
            help,
            toggle: false,
            choices,
        }
    }

    fn switch(label: &'static str, help: &'static str, field: Switch) -> Self {
        Self {
            label,
            help,
            toggle: true,
            choices: vec![
                Choice::new("Off", Value::Switch(field, false)),
                Choice::new("On", Value::Switch(field, true)),
            ],
        }
    }

    pub fn selected(&self, settings: &VideoProfiles) -> usize {
        self.choices
            .iter()
            .position(|choice| choice.selected(settings))
            .unwrap_or_default()
    }

    pub fn step(&self, from: usize, delta: isize) -> usize {
        let count = self.choices.len() as isize;
        (1..=count)
            .map(|step| (from as isize + step * delta).rem_euclid(count) as usize)
            .find(|&index| self.choices[index].enabled)
            .unwrap_or(from)
    }
}

// Bevy's bundled font only covers printable ASCII.
pub(super) fn device_label(name: &str, max: usize) -> String {
    let mut label: String = name
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .collect();
    if label.len() > max {
        label.truncate(max - 3);
        label.push_str("...");
    }
    label
}

fn adapters(list: &Adapters) -> Vec<Choice> {
    let mut choices = vec![
        Choice::new("Automatic", Value::Adapter(AdapterChoice::Automatic)),
        Choice::new(
            "Software rendering",
            Value::Adapter(AdapterChoice::Software),
        )
        .available(list.software),
    ];
    for (i, (adapter, name)) in list.hardware.iter().enumerate() {
        let label = format!("Adapter #{} - {}", i + 1, device_label(name, 34));
        choices.push(Choice::new(label, Value::Adapter(*adapter)));
    }
    choices
}

impl Fields {
    pub fn new(list: &Adapters, adapter: AdapterChoice) -> Self {
        let limits = list.limits(adapter);
        let aa = [Antialiasing::Off, Antialiasing::X2, Antialiasing::X4].map(|v| {
            Choice::new(multiplier(v.msaa().samples()), Value::Msaa(v))
                .available(limits.supports(v))
        });
        let filtering = [
            Anisotropy::Off,
            Anisotropy::X2,
            Anisotropy::X4,
            Anisotropy::X8,
            Anisotropy::X16,
        ]
        .map(|v| {
            Choice::new(multiplier(v as u32), Value::Filter(v))
                .available(v == Anisotropy::Off || limits.anisotropic)
        });
        let caps = [
            FrameCap::Fps30,
            FrameCap::Fps60,
            FrameCap::Fps120,
            FrameCap::Uncapped,
        ]
        .map(|cap| {
            let name = if cap == FrameCap::Uncapped {
                "Uncapped".into()
            } else {
                format!("{} FPS", cap as u32)
            };
            Choice::new(name, Value::Limit(cap))
        });
        Self(
            vec![
                Field::list(
                    "Video adapter",
                    "Hardware and software keep separate settings. Restart to switch adapters.",
                    adapters(list),
                ),
                Field::list(
                    "Display mode",
                    "Borderless fullscreen fills the current monitor.",
                    vec![
                        Choice::new("Windowed", Value::Fullscreen(false)),
                        Choice::new("Borderless fullscreen", Value::Fullscreen(true)),
                    ],
                ),
                Field::list(
                    "3D resolution",
                    "Lower the 3D resolution for faster rendering. Menus stay sharp.",
                    vec![
                        Choice::new("Up to 480p", Value::Scale(RenderScale::Fit480)),
                        Choice::new("50%", Value::Scale(RenderScale::Half)),
                        Choice::new("75%", Value::Scale(RenderScale::ThreeQuarters)),
                        Choice::new("100% (native)", Value::Scale(RenderScale::Full)),
                    ],
                ),
                Field::list(
                    "Antialiasing",
                    "MSAA smooths the edges of buildings, trees and the snowball.",
                    aa.into(),
                ),
                Field::list(
                    "Anisotropic filtering",
                    "Keep textures sharp as the slope stretches into the distance.",
                    filtering.into(),
                ),
                Field::switch(
                    "Shadows",
                    "Cast shadows on the slope. Turn off to reduce graphics load.",
                    |s| &mut s.shadows,
                ),
                Field::switch(
                    "V-sync",
                    "Match the display refresh to prevent tearing. This can limit frame rate.",
                    |s| &mut s.vsync,
                ),
                Field::list(
                    "Frame rate cap",
                    "Limit frames per second. V-sync can still limit an uncapped game.",
                    caps.into(),
                ),
                Field::switch(
                    "Show FPS",
                    "Show the frame rate in the corner of the screen.",
                    |s| &mut s.show_fps,
                ),
            ],
            adapter,
        )
    }
}

fn multiplier(samples: u32) -> String {
    if samples == 1 {
        "Off".into()
    } else {
        format!("{samples}x")
    }
}
