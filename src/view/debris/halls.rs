//! The congress auditorium and municipal registry have separate prop layouts.
//! Keep the mesh handles after an impact removes the building from the world.
use super::{Aabb, DebrisAssets, DebrisChunk};
use crate::view::camera::Approach;
use bevy::{
    ecs::system::EntityCommands, prelude::*, render::view::visibility::VisibilityRange,
    scene::SceneInstanceReady,
};
use doom_resort::{state::DebrisBurstEvent, world_gen::Model};

#[derive(Component)]
pub(in crate::view) struct HouseLight(f32);

pub(in crate::view) fn attach_hall(object: &mut EntityCommands, model: Model) {
    object
        .insert(Approach::Hall { open: 0.0 })
        .observe(prepare_hall);
    let (power, range, fixtures): (_, _, &[[f32; 3]]) = match model {
        Model::PalaceFinale => (
            1_500_000.0,
            14.0,
            &[
                [-7.2, 10.1, -6.0],
                [7.2, 10.1, -6.0],
                [-7.2, 9.0, 3.2],
                [7.2, 9.0, 3.2],
            ],
        ),
        Model::TownHall => (
            880_000.0,
            10.0,
            &[[-7.0, 6.8, 0.6], [0.0, 7.3, 1.1], [7.0, 6.8, 0.6]],
        ),
        _ => return,
    };
    for &pos in fixtures {
        object.with_child((
            HouseLight(power),
            PointLight {
                color: Color::srgb(1.0, 0.84, 0.62),
                intensity: 0.0,
                radius: 0.8,
                range,
                ..default()
            },
            Transform::from_translation(pos.into()),
        ));
    }
}

pub(in crate::view) fn light_halls(
    halls: Query<&Approach>,
    mut fixtures: Query<(&Parent, &HouseLight, &mut PointLight)>,
) {
    for (parent, power, mut light) in &mut fixtures {
        if let Ok(Approach::Hall { open }) = halls.get(parent.get()) {
            let intensity = open * power.0;
            if light.intensity != intensity {
                light.intensity = intensity;
            }
        }
    }
}

#[derive(Component)]
pub(in crate::view) struct Shell(Entity);

/// Offset the dither band by the camera setback. The roof and front wall
/// must clear at the same downhill distance for every snowball size.
pub(in crate::view) fn cut_away_shell(
    camera: Single<&Transform, With<Camera3d>>,
    halls: Query<(&Approach, &Transform)>,
    mut parts: Query<(&Shell, &mut VisibilityRange)>,
) {
    for (shell, mut range) in &mut parts {
        let Ok((&Approach::Hall { open }, pose)) = halls.get(shell.0) else {
            continue;
        };
        let near = if open <= 0.0 {
            0.0..0.0
        } else if open >= 1.0 {
            180.0..180.0
        } else {
            let distance = camera.translation.distance(pose.translation);
            let start = distance - 8.0 * (1.0 - open);
            start..start + 8.0
        };
        if range.start_margin != near {
            range.start_margin = near;
        }
    }
}

pub(super) struct Piece {
    pub mesh: Handle<Mesh>,
    pose: Transform,
    bounds: Aabb,
}

impl Piece {
    pub(super) fn toss(&self, chunk: &mut DebrisChunk, tf: &mut Transform, ev: &DebrisBurstEvent) {
        *tf = ev.source.mul_transform(self.pose);
        chunk.size = tf.scale.x;
        chunk.furniture_bounds = Some(self.bounds);
        // Keep some of the burst's random velocity so the seats do not
        // travel in a single row. The outside seats fan out further.
        let p = self.pose.translation;
        let impulse = Vec3::new(p.x * 0.94, p.z * 0.56, p.z * 1.52);
        chunk.vel = ev.velocity.lerp(chunk.vel, 0.82) + ev.source.rotation * impulse;
        chunk.ang_vel = chunk.ang_vel * 0.3 + Vec3::new(-3.8, p.x * 0.22, -p.x * 0.34);
        chunk.drag = 0.26;
        chunk.bounce = 0.28;
    }
}

impl DebrisAssets {
    pub(super) fn furniture_piece(&self, ev: &DebrisBurstEvent, index: u32) -> Option<&Piece> {
        self.furniture.get(&ev.model?)?.get(index as usize)
    }
}

fn prepare_hall(
    ready: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    halls: Query<&Model>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
    meshes: Query<(&Mesh3d, &Aabb)>,
    mut assets: ResMut<DebrisAssets>,
) {
    let Ok(&model) = halls.get(ready.entity()) else {
        return;
    };
    let pieces = assets.furniture.entry(model).or_default();
    pieces.clear();
    for entity in children.iter_descendants(ready.entity()) {
        let Ok((name, pose)) = nodes.get(entity) else {
            continue;
        };
        let part = name.split('.').next().unwrap_or_default();
        let end_margin = match part {
            // A nonzero far fade keeps the dither pipeline active from
            // the first draw. Switching pipelines at the door stalls a frame.
            "Facade" => 445.0..465.0,
            "Interior" | "CongressSeat" | "WaitingBench" | "Palm" => 135.0..155.0,
            _ => continue,
        };
        // Bevy applies the range to mesh primitives, not their parent node.
        for child in children.iter_descendants(entity) {
            if let Ok((mesh, bounds)) = meshes.get(child) {
                commands.entity(child).insert(VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: end_margin.clone(),
                    use_aabb: false,
                });
                if part == "Facade" {
                    commands.entity(child).insert(Shell(ready.entity()));
                } else if part != "Interior" {
                    pieces.push(Piece {
                        pose: *pose,
                        mesh: mesh.0.clone(),
                        bounds: *bounds,
                    });
                }
            }
        }
    }
}
