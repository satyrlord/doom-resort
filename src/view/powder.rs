//! Powder leaves the contact patch in world space. Clumps fall back onto the
//! piste while the finer spray disperses behind the ball.

use bevy::{image::ImageSampler, pbr::NotShadowCaster, prelude::*};
use doom_resort::{
    snowball::Snowball,
    state::{AppState, GameClock},
};
use noise::NoiseFn;
use wgpu::{Extent3d, TextureDimension, TextureFormat};

#[derive(Component)]
pub(crate) struct Puff {
    side: f32,
    phase: f32,
    mist: bool,
    flight: f32,
    age: f32,
    velocity: Vec3,
    size: f32,
}

fn powder_disc() -> Image {
    const SIZE: u32 = 64;
    let noise = noise::Perlin::new(84);
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let uv = (Vec2::new(x as f32, y as f32) + 0.5) * (2.0 / SIZE as f32) - 1.0;
            let sample =
                |scale: f64| noise.get([f64::from(uv.x) * scale, f64::from(uv.y) * scale]) as f32;
            let cloud = (0.8 + 0.5 * sample(3.0) + 0.28 * sample(8.0)).clamp(0.0, 1.0);
            let density = (1.0 - uv.length_squared()).max(0.0).powi(2) * cloud;
            pixels.extend([249, 253, 255, (density * 255.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

fn spray_mesh() -> Mesh {
    // Bevy's Rectangle puts top vertices at 0..2 (+y) and bottom at 2..4 (-y).
    // Give the mist a cool underside while matching the crest's vertex layout.
    Mesh::from(Rectangle::default()).with_inserted_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![
            [0.95, 0.98, 1.0, 1.0],
            [0.95, 0.98, 1.0, 1.0],
            [0.64, 0.78, 1.0, 1.0],
            [0.68, 0.82, 1.0, 1.0],
        ],
    )
}

pub(super) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    software: Option<Res<crate::display::SoftwareRenderer>>,
    particles: Res<crate::particles::ParticleAssets>,
    server: Res<AssetServer>,
) {
    let spray = meshes.add(spray_mesh());
    let clump = meshes.add(Sphere::new(0.5).mesh().ico(0).expect("icosahedron"));
    let powder = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(powder_disc())),
        base_color: Color::srgba(0.88, 0.94, 1.0, 0.55),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    });
    let snow = &particles.snow_mat;
    let sprite = |mist| {
        (
            Mesh3d(if mist { spray.clone() } else { clump.clone() }),
            MeshMaterial3d(if mist { powder.clone() } else { snow.clone() }),
        )
    };
    super::avalanche::setup(
        &mut commands,
        &mut meshes,
        &mut materials,
        software.is_some(),
        super::terrain::load_repeating_tex(&server, "textures/ball_albedo.png", true),
        sprite,
    );
    let count = if software.is_some() { 36 } else { 72 };
    for i in 0..count {
        let mist = i % 6 < 2;
        let phase = (i as f32 * 0.618_034).fract();
        let flight = 0.27 + 0.16 * (i as f32 * 0.39).fract();
        commands.spawn((
            sprite(mist),
            NotShadowCaster,
            Visibility::Hidden,
            Puff {
                side: if i % 2 == 0 { -1.0 } else { 1.0 },
                mist,
                phase,
                flight,
                age: flight * phase,
                velocity: Vec3::ZERO,
                size: 0.0,
            },
        ));
    }
}

impl Puff {
    fn launch(&mut self, ball: &Snowball, pose: &mut Transform) {
        let scale = ball.radius.sqrt();
        let kick = if ball.ramming || ball.scooping {
            1.45
        } else {
            1.0
        };
        let reach = ball.scoop_radius() * (0.62 + 0.23 * self.phase);
        pose.translation = ball.pos() + Vec3::new(self.side * reach, -0.78 * ball.radius, 0.0);
        let sideways = self.side * (1.3 + self.phase * 2.4) * scale * kick;
        self.velocity = Vec3::new(
            sideways + ball.vx * 0.28,
            (1.6 + self.phase * 2.1) * scale * kick,
            -ball.speed * (0.24 + self.phase * 0.18),
        );
        let diameter = if self.mist { 0.95 } else { 0.09 };
        self.size = diameter * scale * kick * (0.72 + self.phase * 0.52);
    }

    fn advance(&mut self, pose: &mut Transform, camera: Quat, dt: f32) {
        self.velocity.y -= 20.0 * dt;
        pose.translation += self.velocity * dt;
        let remaining = 1.0 - self.age / self.flight;
        if self.mist {
            let tilt = (self.phase - 0.5) * 0.9 + self.age * 0.5 * self.side;
            pose.rotation = camera * Quat::from_rotation_z(tilt);
            pose.scale = Vec3::splat(self.size * remaining * (2.3 - 1.6 * remaining));
        } else {
            pose.scale = Vec3::splat(self.size * remaining.sqrt());
        }
    }
}

pub(super) fn update(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    player: Single<&Snowball>,
    camera: Single<&Transform, (With<Camera3d>, Without<Puff>)>,
    mut spray: Query<(&mut Puff, &mut Transform, &mut Visibility)>,
) {
    if *state.get() != AppState::Playing {
        return;
    }
    for (mut puff, mut pose, mut visible) in &mut spray {
        puff.age += clock.delta_secs;
        let mut dt = clock.delta_secs;
        if puff.age >= puff.flight {
            puff.age -= puff.flight;
            if player.grounded {
                puff.launch(&player, &mut pose);
                *visible = Visibility::Inherited;
                dt = puff.age;
            } else {
                *visible = Visibility::Hidden;
            }
        }
        if *visible != Visibility::Hidden {
            puff.advance(&mut pose, camera.rotation, dt);
        }
    }
}

pub(super) fn clear(mut spray: Query<(&mut Puff, &mut Visibility)>) {
    for (mut puff, mut visible) in &mut spray {
        puff.age = puff.flight * puff.phase;
        *visible = Visibility::Hidden;
    }
}

#[cfg(test)]
#[test]
fn mist_sprite_puts_bright_snow_on_top_and_cool_shade_underneath() {
    use bevy::render::mesh::VertexAttributeValues;
    let mesh = spray_mesh();
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("Missing mist colors")
    };
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    for (pos, color) in positions.iter().zip(colors) {
        if pos[1] > 0.0 {
            top.push(color[0]);
        } else {
            bottom.push(color[0]);
        }
    }
    assert_eq!((top.len(), bottom.len()), (2, 2));
    assert!(top.iter().all(|t| bottom.iter().all(|b| t > b)));
}
