//! A modal editor shared by the main menu and Pause.

mod fields;
mod layout;

use super::{MouseChanges, menu::MenuNav};
use crate::audio::AudioAction;
use crate::display::{Adapters, OptionsFile, VideoProfiles, VideoSettings};
use crate::input::MenuInput;
use bevy::{ecs::system::SystemParam, prelude::*};
use doom_resort::GameSet;
use fields::{Field, Fields};

const PAGE_SIZE: usize = 6;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    Row(usize),
    Apply,
    Defaults,
    Back,
    Item(usize, usize),
    NextPage,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Popup {
    Item(usize),
    NextPage(usize),
}

impl Popup {
    pub(super) fn page(self) -> usize {
        match self {
            Self::Item(index) => index / PAGE_SIZE,
            Self::NextPage(page) => page,
        }
    }
}

#[derive(Resource)]
pub(super) struct Editor {
    focus: Target,
    popup: Option<Popup>,
    draft: VideoProfiles,
    feedback: Feedback,
}

#[derive(PartialEq, Eq)]
enum Feedback {
    Hint,
    Fallback,
    Saved,
    SaveFailed,
}

impl Editor {
    fn new(settings: &VideoProfiles, adapters: &Adapters) -> Self {
        Self {
            focus: Target::Row(0),
            popup: None,
            draft: *settings,
            feedback: if adapters.fallback {
                Feedback::Fallback
            } else {
                Feedback::Hint
            },
        }
    }

    fn step(&mut self, fields: &Fields, adapters: &Adapters, delta: isize, horizontal: bool) {
        if let Target::Row(i) = self.focus {
            let field = &fields.0[i];
            if let Some(popup) = self.popup {
                self.popup = Some(Popup::Item(step_popup(field, popup, delta)));
                return;
            }
            if horizontal {
                let current = field.selected(&self.draft);
                self.select(field, field.step(current, delta), adapters);
                return;
            }
        }
        let order: Vec<_> = (0..fields.0.len())
            .map(Target::Row)
            .chain([Target::Apply, Target::Defaults, Target::Back])
            .collect();
        let current = order
            .iter()
            .position(|v| *v == self.focus)
            .unwrap_or_default();
        let index = (current as isize + delta).rem_euclid(order.len() as isize);
        self.focus = order[index as usize];
    }

    fn select(&mut self, field: &Field, index: usize, adapters: &Adapters) {
        let choice = &field.choices[index];
        if choice.enabled {
            choice.select(&mut self.draft);
            adapters
                .limits(self.draft.adapter)
                .supported_settings(self.draft.for_adapter_mut(self.draft.adapter));
            self.feedback = Feedback::Hint;
            self.popup = None;
        }
    }

    fn advance_page(&mut self, field: &Field, page: usize) {
        let pages = field.choices.len().div_ceil(PAGE_SIZE);
        let start = ((page + 1) % pages) * PAGE_SIZE;
        let index = if field.choices[start].enabled {
            start
        } else {
            field.step(start, 1)
        };
        self.popup = Some(Popup::Item(index));
    }

    fn confirm_row(&mut self, field: &Field, adapters: &Adapters) {
        let selected = field.selected(&self.draft);
        match self.popup {
            Some(Popup::Item(index)) => self.select(field, index, adapters),
            Some(Popup::NextPage(page)) => self.advance_page(field, page),
            None if field.toggle => self.select(field, 1 - selected, adapters),
            None if field.choices[selected].enabled => self.popup = Some(Popup::Item(selected)),
            None => self.popup = Some(Popup::Item(field.step(selected, 1))),
        }
    }

    fn confirm(&mut self, data: &mut OptionsData) -> bool {
        match self.focus {
            Target::Row(i) => self.confirm_row(&data.fields.0[i], &data.adapters),
            Target::Apply => self.apply(data),
            Target::Defaults => {
                self.draft.reset_selected();
                let limits = data.adapters.limits(self.draft.adapter);
                let selected = self.draft.for_adapter_mut(self.draft.adapter);
                limits.supported_settings(selected);
                self.feedback = Feedback::Hint;
            }
            Target::Back => return true,
            Target::Item(..) | Target::NextPage => {}
        }
        false
    }

    fn apply(&mut self, data: &mut OptionsData) {
        let active = data.adapters.startup;
        let target = self.draft.adapter;
        data.adapters
            .limits(target)
            .supported_settings(self.draft.for_adapter_mut(target));
        let mut live = self.draft.for_adapter(active);
        data.adapters.limits(active).supported_settings(&mut live);
        match data.file.save(&self.draft) {
            Ok(()) => {
                data.profiles.set_if_neq(self.draft);
                data.adapters.fallback = false;
                self.feedback = Feedback::Saved;
            }
            Err(error) => {
                error!("Cannot save video options. {error}");
                *data.profiles.for_adapter_mut(active) = live;
                self.feedback = Feedback::SaveFailed;
            }
        }
        data.settings.set_if_neq(live);
    }

    fn point(&mut self, target: Target, pressed: bool, data: &mut OptionsData) -> bool {
        if self.popup.is_some() {
            self.point_at_list(target, pressed, &data.fields, &data.adapters);
        } else if !matches!(target, Target::Item(..) | Target::NextPage) {
            self.focus = target;
            return pressed && self.confirm(data);
        }
        false
    }

    fn point_at_list(
        &mut self,
        target: Target,
        pressed: bool,
        fields: &Fields,
        adapters: &Adapters,
    ) {
        let (Target::Row(i), Some(popup)) = (self.focus, self.popup) else {
            return;
        };
        let row = &fields.0[i];
        match target {
            Target::Item(owner, index) if owner == i => {
                self.point_at_item(row, index, pressed, adapters);
            }
            Target::NextPage if pressed => self.advance_page(row, popup.page()),
            Target::NextPage => self.popup = Some(Popup::NextPage(popup.page())),
            _ if pressed => self.popup = None,
            _ => {}
        }
    }

    fn point_at_item(&mut self, field: &Field, index: usize, pressed: bool, adapters: &Adapters) {
        if pressed {
            self.select(field, index, adapters);
        } else if field.choices[index].enabled {
            self.popup = Some(Popup::Item(index));
        }
    }
}

fn step_popup(field: &Field, popup: Popup, delta: isize) -> usize {
    match popup {
        Popup::Item(selected) => field.step(selected, delta),
        Popup::NextPage(page) => {
            let count = field.choices.len();
            let anchor = if delta > 0 {
                (page * PAGE_SIZE + count - 1) % count
            } else {
                ((page + 1) * PAGE_SIZE).min(count) % count
            };
            field.step(anchor, delta)
        }
    }
}

#[derive(SystemParam)]
pub(super) struct OptionsData<'w> {
    fields: Res<'w, Fields>,
    settings: ResMut<'w, VideoSettings>,
    profiles: ResMut<'w, VideoProfiles>,
    file: Res<'w, OptionsFile>,
    adapters: ResMut<'w, Adapters>,
}

#[derive(SystemParam)]
pub(super) struct PanelInput<'w, 's> {
    keys: Res<'w, MenuInput>,
    changes: MouseChanges<'w, 's, Target>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
}

enum Input {
    Back,
    Step(isize, bool),
    Confirm,
    Point(Target, bool),
    Outside,
}

impl PanelInput<'_, '_> {
    fn read(&self) -> Option<Input> {
        if self.keys.menu_back || self.keys.pause_pressed {
            return Some(Input::Back);
        }
        if let Some(target) = self.changes.target(Interaction::Pressed) {
            return Some(Input::Point(target, true));
        }
        if self
            .mouse
            .as_ref()
            .is_some_and(|mouse| mouse.just_pressed(MouseButton::Left))
        {
            return Some(Input::Outside);
        }
        self.keyboard().or_else(|| {
            self.changes
                .target(Interaction::Hovered)
                .map(|target| Input::Point(target, false))
        })
    }

    fn keyboard(&self) -> Option<Input> {
        let keys = &self.keys;
        if keys.menu_confirm {
            return Some(Input::Confirm);
        }
        let vertical = isize::from(keys.menu_down) - isize::from(keys.menu_up);
        let horizontal = isize::from(keys.menu_right) - isize::from(keys.menu_left);
        if vertical != 0 {
            Some(Input::Step(vertical, false))
        } else if horizontal != 0 {
            Some(Input::Step(horizontal, true))
        } else {
            None
        }
    }
}

pub(super) fn handle_options(
    mut commands: Commands,
    mut nav: ResMut<MenuNav>,
    editor: Option<ResMut<Editor>>,
    input: PanelInput,
    mut data: OptionsData,
    mut audio: EventWriter<AudioAction>,
) {
    if !nav.showing_options {
        return;
    }
    // Consume the opening press in the parent. Back closes only one level.
    let Some(mut editor) = editor else {
        commands.insert_resource(Editor::new(&data.profiles, &data.adapters));
        return;
    };
    let Some(action) = input.read() else { return };
    if !matches!(action, Input::Point(_, false) | Input::Outside) {
        audio.send(AudioAction::Click);
    }
    let close = match action {
        Input::Back => editor.popup.take().is_none(),
        Input::Step(delta, horizontal) => {
            editor.step(&data.fields, &data.adapters, delta, horizontal);
            false
        }
        Input::Confirm => editor.confirm(&mut data),
        Input::Point(target, pressed) => editor.point(target, pressed, &mut data),
        Input::Outside => {
            editor.popup = None;
            false
        }
    };
    if close {
        nav.showing_options = false;
        commands.remove_resource::<Editor>();
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<VideoSettings>()
        .init_resource::<VideoProfiles>()
        .init_resource::<OptionsFile>()
        .init_resource::<Adapters>()
        .add_systems(Startup, layout::spawn_panel)
        .add_systems(
            Update,
            (layout::refresh, layout::update_fps).in_set(GameSet::Present),
        );
}
