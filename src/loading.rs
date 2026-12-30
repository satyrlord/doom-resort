//! Let the first menu view draw behind the poster until its meshes and shaders are ready.
use crate::ui::loading as poster;
use bevy::{
    asset::{
        DependencyLoadState, LoadState, RecursiveDependencyLoadState, UntypedAssetId, UntypedHandle,
    },
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, RenderApp,
        render_resource::{CachedPipelineState, PipelineCache, PipelineCacheError},
    },
};
use doom_resort::GameSet;

#[derive(Resource, Default)]
pub struct RequiredAssets(Vec<UntypedHandle>);

#[derive(Default)]
pub struct AssetProgress {
    pub pending: Option<UntypedAssetId>,
    loaded: usize,
}

impl RequiredAssets {
    pub fn track<A: Asset>(&mut self, handle: &Handle<A>) {
        self.0.push(handle.clone().untyped());
    }

    pub fn progress(&self, server: &AssetServer) -> Result<AssetProgress, String> {
        let mut progress = AssetProgress::default();
        for handle in &self.0 {
            let id = handle.id();
            match server.get_load_states(id) {
                Some((
                    LoadState::Loaded,
                    DependencyLoadState::Loaded,
                    RecursiveDependencyLoadState::Loaded,
                )) => {
                    progress.loaded += 1;
                }
                Some(
                    (LoadState::Failed(err), _, _)
                    | (_, DependencyLoadState::Failed(err), _)
                    | (_, _, RecursiveDependencyLoadState::Failed(err)),
                ) => {
                    return Err(format!("Cannot load {:?}. {err}", server.get_path(id)));
                }
                _ => progress.pending = Some(id),
            }
        }
        Ok(progress)
    }
}

pub struct LoadingPlugin;

#[derive(Event)]
pub struct SceneryReady;

/// The poster and the off-camera samples share the same lifetime.
#[derive(Component)]
pub struct UntilReady;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>()
            .configure_sets(
                Update,
                GameSet::Controls.run_if(not(resource_exists::<Loading>)),
            )
            .add_systems(Startup, poster::spawn)
            .add_systems(
                Update,
                (check_scene, poster::update, finish)
                    .chain()
                    .run_if(resource_exists::<Loading>)
                    .in_set(GameSet::Present),
            );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(ExtractSchedule, check_pipelines);
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Count {
    done: usize,
    total: usize,
}

impl Count {
    fn complete(self) -> bool {
        self.total > 0 && self.done == self.total
    }
}

#[derive(Default, Resource)]
pub struct Loading {
    assets: Count,
    pipelines: Count,
    settled: u8,
    pub failure: Option<&'static str>,
}

impl Loading {
    pub fn label(&self) -> (&'static str, usize, usize) {
        if self.assets.complete() {
            (
                "PREPARING GRAPHICS",
                self.pipelines.done,
                self.pipelines.total,
            )
        } else {
            ("LOADING SCENERY", self.assets.done, self.assets.total)
        }
    }

    fn finished(&self) -> bool {
        self.failure.is_none() && self.settled >= 3
    }

    fn observe(&mut self, pipelines: Count) {
        // A newly loaded scene needs extraction, material preparation and a
        // draw before its pipelines can appear in the cache. An empty queue
        // on the first frame is not evidence that the scene has drawn.
        if self.assets.complete() && pipelines.complete() && self.pipelines == pipelines {
            self.settled += 1;
        } else {
            self.settled = 0;
        }
        self.pipelines = pipelines;
    }
}

fn check_scene(
    mut commands: Commands,
    server: Res<AssetServer>,
    assets: Res<RequiredAssets>,
    mut loading: ResMut<Loading>,
) {
    if loading.failure.is_some() || loading.assets.complete() {
        return;
    }
    match assets.progress(&server) {
        Ok(progress) => {
            loading.assets = Count {
                done: progress.loaded,
                total: assets.0.len(),
            };
            if loading.assets.complete() {
                commands.trigger(SceneryReady);
            }
        }
        Err(err) => {
            error!("{err}");
            loading.failure = Some("Cannot load the resort. Check the assets folder.");
        }
    }
}

fn finish(
    loading: Res<Loading>,
    mut commands: Commands,
    temporary: Query<Entity, With<UntilReady>>,
    mut buttons: Query<&mut Interaction, With<Button>>,
) {
    if !loading.finished() {
        return;
    }
    // A system that was paused can see an earlier press as a new change.
    for mut button in &mut buttons {
        button.set_if_neq(Interaction::None);
    }
    for entity in &temporary {
        commands.entity(entity).despawn_recursive();
    }
    commands.remove_resource::<Loading>();
}

// The previous render has finished when Bevy hands the main world to extraction.
fn check_pipelines(cache: Res<PipelineCache>, mut main: ResMut<MainWorld>) {
    let Some(mut loading) = main.get_resource_mut::<Loading>() else {
        return;
    };
    if loading.failure.is_some() {
        return;
    }
    let mut count = Count::default();
    for pipeline in cache.pipelines() {
        count.total += 1;
        match &pipeline.state {
            CachedPipelineState::Ok(_) => count.done += 1,
            CachedPipelineState::Err(
                PipelineCacheError::ProcessShaderError(_)
                | PipelineCacheError::CreateShaderModule(_),
            ) => {
                loading.failure = Some("Cannot prepare the graphics. Restart the game.");
                return;
            }
            _ => {}
        }
    }
    loading.observe(count);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game_assets,
        input::ControlsPlugin,
        ui::{InterfacePlugin, menu::MenuAction},
    };
    use bevy::{input::gamepad::GamepadRumbleRequest, state::app::StatesPlugin};
    use doom_resort::{SimulationPlugin, state::AppState};

    const COMPLETE: Count = Count { done: 5, total: 5 };

    #[test]
    fn late_materials_restart_the_readiness_check() {
        let mut loading = Loading::default();
        for _ in 0..6 {
            loading.observe(COMPLETE);
        }
        assert!(!loading.finished());
        loading.assets = COMPLETE;
        for _ in 0..4 {
            loading.observe(Count::default());
        }
        assert!(!loading.finished());
        for _ in 0..3 {
            loading.observe(COMPLETE);
        }
        assert!(!loading.finished());
        loading.observe(Count { done: 5, total: 6 });
        assert_eq!(loading.label(), ("PREPARING GRAPHICS", 5, 6));
        for _ in 0..4 {
            loading.observe(Count { done: 6, total: 6 });
        }
        assert!(loading.finished());
    }

    fn loading_menu() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, game_assets()))
            .init_asset::<Image>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<RequiredAssets>()
            .add_event::<GamepadRumbleRequest>()
            .add_plugins((
                SimulationPlugin::default(),
                InterfacePlugin,
                ControlsPlugin,
                LoadingPlugin,
            ));
        app.update();
        app
    }

    #[test]
    fn the_poster_consumes_input_through_its_last_frame() {
        let mut app = loading_menu();
        let world = app.world_mut();
        world.spawn((UntilReady, Mesh3d::default()));
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::South);
        let pad = world.spawn(pad).id();
        let mut buttons = world.query::<(&MenuAction, &mut Interaction)>();
        for (button, mut interaction) in buttons.iter_mut(world) {
            if *button == MenuAction::Quit {
                *interaction = Interaction::Pressed;
            }
        }
        app.update();
        let world = app.world_mut();
        world.get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        let mut loading = world.resource_mut::<Loading>();
        loading.assets = COMPLETE;
        for _ in 0..4 {
            loading.observe(COMPLETE);
        }
        app.update();
        assert!(!app.world().contains_resource::<Loading>());
        let world = app.world_mut();
        assert_eq!(world.query::<&UntilReady>().iter(world).count(), 0);
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        app.update();
        assert!(app.world().resource::<Events<AppExit>>().is_empty());
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Menu
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::Playing
        );
    }

    #[test]
    fn a_failed_load_keeps_the_error_on_screen_and_allows_exit() {
        let mut app = loading_menu();
        app.world_mut().resource_mut::<Loading>().failure = Some("Cannot load the resort.");
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|s| s.0 == "Cannot load the resort.")
        );
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(app.should_exit(), Some(AppExit::error()));
    }
}
