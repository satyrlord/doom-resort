//! Attach Bevy scenes and lights to objects that the simulation places.

use super::camera::Approach;
use crate::loading::RequiredAssets;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use doom_resort::bystanders::{
    BystanderKind::*,
    GuestSize::{Big, Small},
};
use doom_resort::hosts::HostKind;
use doom_resort::world_gen::{Cable, LampLight, Model};
use std::collections::HashMap;

const MODELS: [(Model, &str); 51] = [
    (Model::DaciaCream, "dacia_cream.glb"),
    (Model::DaciaBlue, "dacia_blue.glb"),
    (Model::DaciaRed, "dacia_red.glb"),
    (Model::LadaNiva, "lada_niva.glb"),
    (Model::TrabantCar, "trabant_car.glb"),
    (Model::IkarusBus, "ikarus_bus.glb"),
    (Model::TractorPlow, "tractor_plow.glb"),
    (Model::KioskMici, "kiosk_mici.glb"),
    (Model::Newsstand, "newsstand.glb"),
    (Model::PhoneBooth, "phone_booth.glb"),
    (Model::CabanaLodge, "cabana_lodge.glb"),
    (Model::HotelPanelak, "hotel_panelak.glb"),
    (Model::GrandArch, "grand_arch.glb"),
    (Model::GondolaTower, "gondola_tower.glb"),
    (Model::GondolaCabin, "gondola_cabin.glb"),
    (Model::Gazebo, "prop_gazebo.glb"),
    (Model::Hottub, "prop_hottub.glb"),
    (Model::PalaceFinale, "palace_finale.glb"),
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
    (Model::BillboardProst, "prop_billboard_prost.glb"),
    (Model::BillboardAterizat, "prop_billboard_aterizat.glb"),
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

/// The scenes for one to five stars, type by type, and then one empty sign for each type.
const HOSTS: &str = "models/hosts.glb";
const HOST_COUNT: usize = HostKind::ALL.len() * HostKind::MAX_STARS as usize;

fn host_scenes() -> impl Iterator<Item = (Model, usize)> {
    HostKind::ALL
        .into_iter()
        .flat_map(|kind| (1..=HostKind::MAX_STARS).map(move |stars| Model::Host(kind, stars)))
        .zip(0..)
}

#[derive(Resource)]
pub struct ResortAssets {
    scenes: HashMap<Model, Handle<Scene>>,
    signs: [Handle<Scene>; HostKind::ALL.len()],
    cable: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    block: Handle<Mesh>,
    stone: Handle<StandardMaterial>,
}

impl ResortAssets {
    pub fn sign(&self, kind: HostKind) -> Handle<Scene> {
        self.signs[kind as usize].clone()
    }
}

/// Both civic halls use the same material variants with a dithered cutaway.
pub(super) fn prepare_halls(
    _: Trigger<crate::loading::SceneryReady>,
    mut commands: Commands,
    models: Res<ResortAssets>,
    scenes: Res<Assets<Scene>>,
) {
    let Some(hall) = scenes.get(&models.scenes[&Model::TownHall]) else {
        return;
    };
    for entity in hall.world.iter_entities() {
        if let (Some(mesh), Some(material)) = (
            entity.get::<Mesh3d>(),
            entity.get::<MeshMaterial3d<StandardMaterial>>(),
        ) {
            commands.spawn((
                super::loading_sample(),
                mesh.clone(),
                material.clone(),
                bevy::render::view::VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 3100.0..3200.0,
                    use_aabb: false,
                },
            ));
        }
    }
}

pub fn load_resort_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut required: ResMut<RequiredAssets>,
) {
    let mut load = |path: String, index: usize| {
        let scene = asset_server.load(GltfAssetLabel::Scene(index).from_asset(path));
        required.track(&scene);
        scene
    };
    let mut scenes = MODELS
        .into_iter()
        .map(|(model, name)| (model, load(format!("models/{name}"), 0)))
        .collect::<HashMap<_, _>>();
    scenes.extend(host_scenes().map(|(model, index)| (model, load(HOSTS.into(), index))));
    let signs = HostKind::ALL.map(|kind| load(HOSTS.into(), HOST_COUNT + kind as usize));
    commands.insert_resource(ResortAssets {
        scenes,
        signs,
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
    spruces: Res<super::spruce::Spruces>,
    lamps: Res<super::lamps::StreetLights>,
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
        if spruces.attach(&mut object, *model) {
            continue;
        }
        object.insert(SceneRoot(assets.scenes[model].clone()));
        attach_details(&mut object, *model);
        if let Some(light) = light {
            lamps.attach(&mut object, light, &assets.block);
        }
    }
}

fn attach_details(object: &mut EntityCommands, model: Model) {
    match model {
        Model::Pine => {
            object.observe(super::reflections::matte_needles);
        }
        Model::PalaceFinale | Model::TownHall => super::debris::attach_hall(object, model),
        Model::Newsstand | Model::Shelter | Model::IkarusBus => {
            object.insert(Approach::Street);
        }
        Model::SpaHotel => {
            // Mirror Hotel Crăpați by placing the enamel plate opposite the rooftop penthouse.
            object.with_child((
                Name::new("Sign"),
                Transform::from_xyz(3.4, 17.55, 5.45).with_scale(Vec3::splat(1.25)),
                Visibility::default(),
            ));
        }
        _ => {}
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

#[cfg(test)]
#[test]
fn host_scenes_have_the_order_that_the_package_uses() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(HOSTS);
    let bytes = std::fs::read(path).unwrap();
    let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let gltf: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap();
    let label = |kind: HostKind| format!("{kind:?}").to_lowercase();
    let mut expected = host_scenes()
        .map(|(model, index)| match model {
            Model::Host(kind, stars) => format!("{index:02}_{}_{stars}", label(kind)),
            other => panic!("{other:?} is not a host"),
        })
        .collect::<Vec<_>>();
    expected.extend(
        HostKind::ALL.map(|kind| format!("{}_sign_{}", HOST_COUNT + kind as usize, label(kind))),
    );
    let scenes = gltf["scenes"].as_array().unwrap();
    let names = scenes.iter().map(|s| s["name"].as_str().unwrap());
    assert_eq!(names.collect::<Vec<_>>(), expected);
}
