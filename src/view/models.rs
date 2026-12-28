//! Attach Bevy scenes and lights to objects that the simulation places.

use crate::preview::RequiredAssets;
use bevy::prelude::*;
use doom_resort::world_gen::{LampLight, Model};
use std::collections::HashMap;

const MODELS: [(Model, &str); 30] = [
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
    (Model::Bench, "prop_bench.glb"),
    (Model::Lamp, "prop_lamp.glb"),
    (Model::Skirack, "prop_skirack.glb"),
    (Model::Fence, "prop_fence.glb"),
    (Model::Ramp, "prop_ramp.glb"),
    (Model::Billboard, "prop_billboard.glb"),
    (Model::BillboardCongres, "prop_billboard_congres.glb"),
    (Model::SkierRed, "skier_red.glb"),
    (Model::SkierTeal, "skier_teal.glb"),
    (Model::SkierMustard, "skier_mustard.glb"),
    (Model::TouristPlum, "tourist_plum.glb"),
    (Model::TouristOlive, "tourist_olive.glb"),
];

#[derive(Resource)]
pub struct ResortAssets {
    scenes: HashMap<Model, Handle<Scene>>,
    point_lights: bool,
}

pub fn load_resort_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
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
    });
}

pub fn attach_resort_scenes(
    mut commands: Commands,
    assets: Res<ResortAssets>,
    spruces: Option<Res<super::spruce::Spruces>>,
    models: Query<(Entity, &Model, Option<&LampLight>), Added<Model>>,
) {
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
                LampLight::Palace => (Color::srgb(1.0, 0.78, 0.42), 450_000.0, 36.0, 6.0),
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
