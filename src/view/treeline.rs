//! All decorative spruces share a depth-tested material. Each section
//! supplies its tree positions once, including for the finish camera orbit.

use super::terrain::TerrainVisuals;
use crate::{display::SoftwareRenderer, preview::RequiredAssets};
use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef},
};

const SHADER: Handle<Shader> = Handle::weak_from_u128(0x9223_b604_33af_4e03_9ee3_d711_eea1_00bf);

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub(crate) struct Treeline {
    #[texture(0)]
    #[sampler(1)]
    pub atlas: Handle<Image>,
}

impl Material for Treeline {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.5)
    }
}

pub(super) fn setup(
    mut terrain: ResMut<TerrainVisuals>,
    mut materials: ResMut<Assets<Treeline>>,
    mut shaders: ResMut<Assets<Shader>>,
    server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
    software: Option<Res<SoftwareRenderer>>,
) {
    let defs = if software.is_some() {
        vec!["SOFTWARE".into()]
    } else {
        Vec::new()
    };
    shaders.insert(
        SHADER.id(),
        Shader::from_wgsl_with_defs(
            include_str!("treeline.wgsl"),
            "doom_resort/treeline.wgsl",
            defs,
        ),
    );
    let atlas = server.load("textures/treeline.png");
    required.track(&atlas);
    terrain.treeline = materials.add(Treeline { atlas });
}
