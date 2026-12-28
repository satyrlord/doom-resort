mod format;
pub mod hud;
pub mod menu;
pub(crate) mod options;
pub mod popups;
pub mod report;
pub(crate) mod widgets;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::audio::AudioAction;
use crate::input::MenuInput;
use doom_resort::{
    GameSet,
    state::{AppState, WorldReset},
};

pub const COL_NAVY: Color = Color::srgba(0.07, 0.11, 0.20, 0.84);
pub const COL_NAVY_SOLID: Color = Color::srgb(0.09, 0.13, 0.22);
pub const COL_CRIMSON: Color = Color::srgb(0.77, 0.14, 0.15);
pub const COL_CRIMSON_HOVER: Color = Color::srgb(0.89, 0.20, 0.20);
pub const COL_GOLD: Color = Color::srgb(0.94, 0.75, 0.22);
pub const COL_CREAM: Color = Color::srgb(0.95, 0.90, 0.80);
pub const COL_INK: Color = Color::srgb(0.11, 0.12, 0.16);
pub const COL_SNOW: Color = Color::srgb(0.96, 0.98, 1.0);
pub const COL_MUTED: Color = Color::srgb(0.76, 0.80, 0.88);
pub const COL_TEAL: Color = Color::srgb(0.14, 0.62, 0.64);

/// Keep the default size on large windows. Fit all menu and report actions on small windows.
fn fit_interface(
    windows: Query<&Window, (With<bevy::window::PrimaryWindow>, Changed<Window>)>,
    mut scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    let factor = (window.width() / 1180.0)
        .min(window.height() / 720.0)
        .min(1.0);
    if factor > 0.0 && scale.0 != factor {
        scale.0 = factor;
    }
}

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        use self::{hud::*, menu::*, popups::*, report::*};
        options::install(app);
        app.init_resource::<UiScale>()
            .init_resource::<doom_resort::scores::HighScoreStore>()
            .init_resource::<crate::audio::AudioSettings>()
            .init_resource::<MenuInput>()
            .init_resource::<PointerMotion>()
            .add_event::<AudioAction>()
            .add_event::<CursorMoved>()
            .add_systems(Update, track_pointer.in_set(GameSet::Input))
            .add_systems(Startup, (spawn_menu_ui, spawn_hud_ui, spawn_report_ui))
            .add_systems(
                OnEnter(AppState::Report),
                populate_report_on_enter.after(doom_resort::scores::ScoreSet),
            )
            .add_systems(
                Update,
                (
                    (handle_menu_input, handle_pause_and_music_hotkeys)
                        .chain()
                        .run_if(|nav: Res<MenuNav>| !nav.showing_options),
                    options::handle_options,
                    update_report_ui,
                )
                    .chain()
                    .in_set(GameSet::Controls),
            )
            .add_systems(
                Update,
                (
                    fit_interface,
                    refresh_highscores_list,
                    highlight_main_button,
                    refresh_menu_labels,
                    widgets::update_music_toasts,
                    update_menu_visibility,
                    (
                        clear_popups.run_if(on_event::<WorldReset>),
                        tick_popups,
                        spawn_popups,
                    )
                        .chain(),
                    update_hud,
                )
                    .in_set(GameSet::Present),
            );
    }
}

fn move_focus(
    input: &MenuInput,
    index: &mut usize,
    count: usize,
    audio: &mut EventWriter<AudioAction>,
) {
    let prev = input.menu_left || input.menu_up;
    let next = input.menu_right || input.menu_down;
    if prev != next {
        let step = if prev { count - 1 } else { 1 };
        *index = (*index + step) % count;
        audio.send(AudioAction::Click);
    }
}

type ButtonStyle<T> = (
    &'static T,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

#[derive(Resource, Default)]
struct PointerMotion(bool);

fn track_pointer(mut events: EventReader<CursorMoved>, mut motion: ResMut<PointerMotion>) {
    motion.0 = !events.is_empty();
    events.clear();
}

#[derive(SystemParam)]
struct MouseChanges<'w, 's, T: Component> {
    buttons: Query<'w, 's, (&'static Interaction, &'static T), Changed<Interaction>>,
    motion: Res<'w, PointerMotion>,
}

impl<T: Component + Copy> MouseChanges<'_, '_, T> {
    fn target(&self, interaction: Interaction) -> Option<T> {
        // Showing a menu beneath the cursor must not steal keyboard or controller focus.
        if interaction == Interaction::Hovered && !self.motion.0 {
            return None;
        }
        self.buttons
            .iter()
            .find_map(|(&value, &target)| (value == interaction).then_some(target))
    }
}

// Action variants are in focus order. A click takes precedence over a simultaneous confirmation.
fn button_action<'a, A: Component + Copy>(
    index: &mut usize,
    confirm: bool,
    buttons: impl Iterator<Item = &'a A>,
    changes: &MouseChanges<A>,
    index_of: impl Fn(A) -> usize,
) -> Option<A> {
    let confirmed = if confirm {
        buttons.copied().find(|action| index_of(*action) == *index)
    } else {
        None
    };
    if let Some(action) = changes.target(Interaction::Pressed) {
        *index = index_of(action);
        return Some(action);
    }
    if let Some(action) = changes.target(Interaction::Hovered) {
        *index = index_of(action);
    }
    confirmed
}

fn set_display(node: &mut Mut<Node>, display: Display) {
    if node.display != display {
        node.display = display;
    }
}

fn set_text(text: &mut Mut<Text>, value: &str) {
    if text.0 != value {
        value.clone_into(&mut text.0);
    }
}

#[cfg(test)]
#[test]
fn compact_windows_fit_the_full_layout_and_restore_the_default_scale() {
    let mut app = App::new();
    app.init_resource::<UiScale>()
        .add_systems(Update, fit_interface);
    let window = app
        .world_mut()
        .spawn((Window::default(), bevy::window::PrimaryWindow))
        .id();
    for (width, height, expected) in [
        (640.0, 360.0, 0.5),
        (590.0, 700.0, 0.5),
        (1280.0, 720.0, 1.0),
        (1920.0, 1080.0, 1.0),
    ] {
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(width, height);
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, expected);
    }
}
