//! Choices and labels in menu focus order.

use crate::display::{
    AdapterChoice, Adapters, Anisotropy, Antialiasing, FrameCap, RenderScale, VideoOptions,
    VideoSettings,
};
use crate::ui::type_face::fit_label;
use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct Fields(pub Vec<Field>, pub AdapterChoice);

pub(super) struct Field {
    pub label: &'static str,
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

    fn selected(&self, profiles: &VideoOptions) -> bool {
        let mut candidate = *profiles;
        self.select(&mut candidate);
        candidate == *profiles
    }

    pub fn select(&self, profiles: &mut VideoOptions) {
        let settings = &mut profiles.hardware;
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
    fn list(label: &'static str, choices: Vec<Choice>) -> Self {
        Self {
            label,
            toggle: false,
            choices,
        }
    }

    fn switch(label: &'static str, field: Switch) -> Self {
        Self {
            label,
            toggle: true,
            choices: vec![
                Choice::new("Off", Value::Switch(field, false)),
                Choice::new("On", Value::Switch(field, true)),
            ],
        }
    }

    pub fn selected(&self, settings: &VideoOptions) -> usize {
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

fn adapters(list: &Adapters) -> Vec<Choice> {
    let mut choices = vec![Choice::new(
        "Automatic",
        Value::Adapter(AdapterChoice::Automatic),
    )];
    for (i, (adapter, name)) in list.hardware.iter().enumerate() {
        let label = format!("{}. {}", i + 1, fit_label(name, 40));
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
                Field::list("Video adapter", adapters(list)),
                Field::list(
                    "Display mode",
                    vec![
                        Choice::new("Windowed", Value::Fullscreen(false)),
                        Choice::new("Borderless fullscreen", Value::Fullscreen(true)),
                    ],
                ),
                Field::list(
                    "3D resolution",
                    vec![
                        Choice::new("Up to 480p", Value::Scale(RenderScale::Fit480)),
                        Choice::new("50%", Value::Scale(RenderScale::Half)),
                        Choice::new("75%", Value::Scale(RenderScale::ThreeQuarters)),
                        Choice::new("100% (native)", Value::Scale(RenderScale::Full)),
                        Choice::new("Automatic (50–100%)", Value::Scale(RenderScale::Automatic)),
                    ],
                ),
                Field::list("Antialiasing", aa.into()),
                Field::list("Anisotropic filtering", filtering.into()),
                Field::switch("Shadows", |s| &mut s.shadows),
                Field::switch("Ball contact shadow", |s| &mut s.contact_shadows),
                Field::switch("Ambient occlusion", |s| &mut s.ambient_occlusion),
                Field::switch("Reflections", |s| &mut s.reflections),
                Field::switch("Lamp light shafts", |s| &mut s.light_shafts),
                Field::switch("V-sync", |s| &mut s.vsync),
                Field::list("Frame rate cap", caps.into()),
                Field::switch("Show FPS", |s| &mut s.show_fps),
            ],
            adapter,
        )
    }
}

fn multiplier(samples: u32) -> String {
    if samples == 1 {
        "Off".into()
    } else {
        format!("{samples}×")
    }
}
