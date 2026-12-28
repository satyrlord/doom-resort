//! Short-lived screen-space spray. Anchor the fan to the rolling contact,
// keeping the same proportions when the 3D view uses a smaller render target.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use doom_resort::{
    snowball::Snowball,
    state::{AppState, GameClock},
    terrain::MountainTerrain,
};
use wgpu::{Extent3d, TextureDimension, TextureFormat};

#[derive(Component)]
pub(super) struct Puff {
    phase: f32,
    side: f32,
    mist: bool,
    lift: f32,
}

fn powder_disc() -> Image {
    const SIZE: u32 = 32;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let uv = (Vec2::new(x as f32, y as f32) + 0.5) * (2.0 / SIZE as f32) - 1.0;
            let density = (1.0 - uv.length_squared()).max(0.0).powi(2);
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

pub(super) fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = images.add(powder_disc());
    for i in 0..24 {
        commands.spawn((
            GlobalZIndex(2),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                ..default()
            },
            ImageNode::new(image.clone()),
            Puff {
                phase: (i as f32 * 0.618_034).fract(),
                side: if i % 2 == 0 { -1.0 } else { 1.0 },
                mist: i % 4 < 2,
                lift: 0.45 + (i as f32 * 0.41).fract(),
            },
        ));
    }
}

impl Puff {
    fn position(&self, ball: &Snowball, age: f32, grade: f32) -> Vec3 {
        let lag = age * 0.31;
        let wake = ball.speed * lag + ball.radius * 0.25;
        let reach = ball.scoop_radius() * (0.66 + age * 0.68);
        let rise = age * (1.0 - age) * self.lift * if ball.ramming { 3.6 } else { 2.2 };
        Vec3::new(
            ball.x - ball.vx * lag + self.side * reach,
            ball.y - ball.radius * 0.80 + wake * grade + rise,
            -ball.d + wake,
        )
    }

    fn draw(&self, age: f32, ndc: Vec3, ball: &Snowball, node: &mut Node, image: &mut ImageNode) {
        let (size, opacity) = if self.mist {
            (2.8 + age * 4.5, 0.36)
        } else {
            (0.96 - age * 0.55, 0.91)
        };
        let diameter = size * (ball.radius.sqrt() * 0.45 + 0.55);
        let strength = if ball.scooping { 1.2 } else { 0.9 };
        node.display = Display::Flex;
        node.width = Val::Vh(diameter);
        node.height = Val::Vh(diameter);
        node.left = Val::Percent((ndc.x + 1.0) * 50.0);
        node.top = Val::Percent((1.0 - ndc.y) * 50.0);
        node.margin = UiRect::all(Val::Vh(-diameter * 0.5));
        image.color = Color::WHITE.with_alpha(opacity * strength * (1.0 - age).powi(2));
    }
}

pub(super) fn update(
    clock: Res<GameClock>,
    state: Res<State<AppState>>,
    player: Single<&Snowball>,
    terrain: Res<MountainTerrain>,
    camera: Single<(&Camera, &Transform), With<Camera3d>>,
    mut spray: Query<(&Puff, &mut Node, &mut ImageNode)>,
) {
    let show = matches!(state.get(), AppState::Playing | AppState::Paused) && player.grounded;
    let (camera, transform) = *camera;
    let world = GlobalTransform::from(*transform);
    let grade = terrain.grade(player.d);
    for (puff, mut node, mut image) in &mut spray {
        let age = (clock.elapsed_secs * 2.8 + puff.phase).fract();
        if show
            && let Some(ndc) = camera.world_to_ndc(&world, puff.position(&player, age, grade))
            && (0.0..=1.0).contains(&ndc.z)
        {
            puff.draw(age, ndc, &player, &mut node, &mut image);
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}
