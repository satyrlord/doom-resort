//! Attach Bevy scenes and lights to objects that the simulation places.

use crate::preview::RequiredAssets;
use bevy::prelude::*;
use doom_resort::bystanders::{
    BystanderKind::*,
    GuestSize::{Big, Small},
};
use doom_resort::world_gen::{Cable, LampLight, Model};
use std::collections::HashMap;

const MODELS: [(Model, &str); 49] = [
    (Model::DaciaCream, "dacia_cream.glb"),
    (Model::DaciaBlue, "dacia_blue.glb"),
    (Model::DaciaRed, "dacia_red.glb"),
    (Model::LadaNiva, "lada_niva.glb"),
    (Model::TrabantCar, "trabant_car.glb"),
    (Model::IkarusBus, "ikarus_bus.glb"),
    (Model::TractorPlow, "tractor_plow.glb"),
    (Model::KioskMici, "kiosk_mici.glb"),
    (Model::CabanaLodge, "cabana_lodge.glb"),
    (Model::HotelPanelak, "hotel_panelak.glb"),
    (Model::GrandArch, "grand_arch.glb"),
    (Model::GondolaTower, "gondola_tower.glb"),
    (Model::GondolaCabin, "gondola_cabin.glb"),
    (Model::Gazebo, "prop_gazebo.glb"),
    (Model::Hottub, "prop_hottub.glb"),
    (Model::PalaceFinale, "palace_finale.glb"),
    (Model::SpruceSmall, "spruce_small.glb"),
    (Model::SpruceTall, "spruce_tall.glb"),
    (Model::Cottage, "cottage.glb"),
    (Model::Villa, "villa.glb"),
    (Model::Garage, "garage.glb"),
    (Model::Garden, "garden.glb"),
    (Model::AppleTree, "apple_tree.glb"),
    (Model::TownHall, "town_hall.glb"),
    (Model::IronLamp, "iron_lamp.glb"),
    (Model::Pine, "pine.glb"),
    (Model::SnowFir, "snow_fir.glb"),
    (Model::Outcrop, "outcrop.glb"),
    (Model::Chalet, "chalet.glb"),
    (Model::Shelter, "shelter.glb"),
    (Model::SpaHotel, "spa_hotel.glb"),
    (Model::Bench, "prop_bench.glb"),
    (Model::Lamp, "prop_lamp.glb"),
    (Model::Skirack, "prop_skirack.glb"),
    (Model::Fence, "prop_fence.glb"),
    (Model::Ramp, "prop_ramp.glb"),
    (Model::Billboard, "prop_billboard.glb"),
    (Model::BillboardCongres, "prop_billboard_congres.glb"),
    (Model::Person(Skier(Big)), "skier_big.glb"),
    (Model::Person(Skier(Small)), "skier_small.glb"),
    (Model::Person(Sledder), "sledder.glb"),
    (Model::Person(Bobsledder), "bobsledder.glb"),
    (Model::Person(Cop), "cop.glb"),
    (Model::Person(Walker(Big)), "walker_big.glb"),
    (Model::Person(Walker(Small)), "walker_small.glb"),
    (Model::Person(Onlooker(Big)), "onlooker_big.glb"),
    (Model::Person(Onlooker(Small)), "onlooker_small.glb"),
    (Model::Person(IndoorTourist(Big)), "indoor_tourist_big.glb"),
    (
        Model::Person(IndoorTourist(Small)),
        "indoor_tourist_small.glb",
    ),
];

#[derive(Resource)]
pub struct ResortAssets {
    scenes: HashMap<Model, Handle<Scene>>,
    point_lights: bool,
    cable: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    block: Handle<Mesh>,
    stone: Handle<StandardMaterial>,
}

pub fn load_resort_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut required: ResMut<RequiredAssets>,
    software: Option<Res<crate::display::SoftwareRenderer>>,
    preview: Option<Res<crate::preview::PreviewCapture>>,
) {
    let use_mesh_trees = software.is_some() && preview.is_none();
    let scenes = MODELS
        .into_iter()
        .filter(|(model, _)| {
            !use_mesh_trees || !matches!(model, Model::SpruceSmall | Model::SpruceTall)
        })
        .map(|(model, name)| {
            let scene =
                asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}")));
            required.track(&scene);
            (model, scene)
        })
        .collect();
    commands.insert_resource(ResortAssets {
        scenes,
        point_lights: software.is_none(),
        block: meshes.add(Cuboid::default()),
        stone: materials.add(Color::srgb(0.42, 0.40, 0.38)),
        cable: meshes.add(Cuboid::new(56.0, 0.11, 0.11)),
        steel: materials.add(Color::srgb(0.13, 0.14, 0.17)),
    });
}

/// Buildings stay upright on the slopes. A recessed masonry base supports their downhill edge.
pub fn support_buildings(
    mut commands: Commands,
    assets: Res<ResortAssets>,
    terrain: Res<doom_resort::terrain::MountainTerrain>,
    objects: Query<
        (
            Entity,
            &Transform,
            &doom_resort::destructibles::Destructible,
            &Model,
        ),
        Added<Model>,
    >,
) {
    use doom_resort::state::ItemCategory::{Building, Landmark};
    for (entity, tf, prop, model) in &objects {
        if !matches!(prop.category, Building | Landmark) {
            continue;
        }
        let size = prop.half_extents;
        if matches!(model, Model::GrandArch | Model::Outcrop) {
            continue;
        }
        let half_depth = (size.x + size.z) * terrain.grade(-tf.translation.z) * 0.75 + 0.18;
        commands.entity(entity).with_child((
            Mesh3d(assets.block.clone()),
            MeshMaterial3d(assets.stone.clone()),
            Transform::from_xyz(0.0, -half_depth, 0.0).with_scale(Vec3::new(
                size.x * 1.76,
                half_depth * 2.0,
                size.z * 1.78,
            )),
        ));
    }
}

pub fn attach_resort_scenes(
    mut commands: Commands,
    assets: Res<ResortAssets>,
    cables: Query<Entity, Added<Cable>>,
    spruces: Option<Res<super::spruce::Spruces>>,
    models: Query<(Entity, &Model, Option<&LampLight>), Added<Model>>,
) {
    for entity in &cables {
        commands.entity(entity).insert((
            Mesh3d(assets.cable.clone()),
            MeshMaterial3d(assets.steel.clone()),
        ));
    }
    for (entity, model, light) in &models {
        let mut object = commands.entity(entity);
        if let Some(trees) = &spruces
            && trees.attach(&mut object, *model)
        {
            continue;
        }
        object.insert(SceneRoot(assets.scenes[model].clone()));
        if let Some(light) = light.filter(|_| assets.point_lights) {
            let (color, intensity, range, y) = match light {
                LampLight::Iron => (Color::srgb(1.0, 0.64, 0.29), 190_000.0, 19.0, 4.0),
                LampLight::Boulevard => (Color::srgb(1.0, 0.72, 0.32), 280_000.0, 26.0, 5.8),
            };
            object.with_child((
                PointLight {
                    color,
                    intensity,
                    range,
                    ..default()
                },
                Transform::from_xyz(0.0, y, 0.0),
            ));
        }
    }
}

#[cfg(test)]
#[test]
fn resort_models_have_distinct_files_in_the_package() {
    let names = MODELS.map(|(_, name)| name);
    let unique = |names: &[&str]| names.iter().collect::<std::collections::HashSet<_>>().len();
    assert_eq!(unique(&names), MODELS.len());
    assert_eq!(
        MODELS.into_iter().collect::<HashMap<_, _>>().len(),
        MODELS.len()
    );
    for name in names {
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/models")
                .join(name)
                .is_file(),
            "{name}"
        );
    }
}
