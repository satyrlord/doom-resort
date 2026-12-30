//! Light the road from the bulb. Confine the illuminated mist to each lamp.
use crate::{display::VideoSettings, lighting::MainSun};
use bevy::{
    ecs::system::EntityCommands,
    pbr::NotShadowCaster,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef},
};
use doom_resort::{destructibles::Destructible, world_gen::LampLight};

const SHADER: Handle<Shader> = Handle::weak_from_u128(0xbe11_1f61_c820_4885_ac95_2703_912c_b8c3);

#[derive(Asset, AsBindGroup, TypePath, Clone, Default)]
pub(super) struct Shaft {
    #[uniform(0)]
    power: f32,
}

impl Material for Shaft {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

#[derive(Resource)]
pub(super) struct StreetLights(Handle<Shaft>);

#[derive(Component)]
pub(super) struct LampPart;

pub(super) fn setup(
    mut commands: Commands,
    mut materials: ResMut<Assets<Shaft>>,
    mut shaders: ResMut<Assets<Shader>>,
) {
    shaders.insert(
        SHADER.id(),
        Shader::from_wgsl(include_str!("lamps.wgsl"), "doom_resort/lamps.wgsl"),
    );
    commands.insert_resource(StreetLights(materials.add(Shaft::default())));
}

impl StreetLights {
    pub fn attach(&self, object: &mut EntityCommands, light: &LampLight, block: &Handle<Mesh>) {
        let (color, intensity, range, bulb) = match light {
            LampLight::Iron => (
                Color::srgb(1.0, 0.64, 0.29),
                190_000.0,
                19.0,
                Vec3::new(0.0, 4.1, 0.0),
            ),
            LampLight::Boulevard => (
                Color::srgb(1.0, 0.72, 0.32),
                280_000.0,
                26.0,
                Vec3::new(0.0, 5.48, 1.16),
            ),
        };
        object.with_child((
            LampPart,
            PointLight {
                color,
                intensity,
                range,
                ..default()
            },
            Transform::from_translation(bulb),
        ));
        // The beam reaches the ground and leaves space above the bulb for its halo.
        object.with_child((
            LampPart,
            NotShadowCaster,
            Mesh3d(block.clone()),
            MeshMaterial3d(self.0.clone()),
            Transform::from_translation(bulb - Vec3::Y * bulb.y * 0.35)
                .with_scale(Vec3::splat(bulb.y * 1.3)),
        ));
    }
}

pub(super) fn update(
    settings: Res<VideoSettings>,
    sun: Single<&DirectionalLight, With<MainSun>>,
    lamps: Res<StreetLights>,
    mut materials: ResMut<Assets<Shaft>>,
    standing: Query<(), With<Destructible>>,
    mut parts: Query<(&Parent, Has<PointLight>, &mut Visibility), With<LampPart>>,
) {
    let power = ((10_000.0 - sun.illuminance) / 7_800.0).clamp(0.0, 1.0);
    if materials.get(&lamps.0).is_some_and(|s| s.power != power)
        && let Some(material) = materials.get_mut(&lamps.0)
    {
        material.power = power;
    }
    let shafts = settings.light_shafts && power > 0.0;
    for (parent, point, mut visibility) in &mut parts {
        let show = (point || shafts) && standing.contains(parent.get());
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
