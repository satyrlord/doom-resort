//! Copy the local pivots from the lodge scene. Every cabana shares this layout.
//! The simulation removes the entire lodge before the view handles the hit.
use super::{Aabb, DebrisAssets, DebrisChunk};
use crate::view::camera::Approach;
use bevy::{prelude::*, render::view::visibility::VisibilityRange, scene::SceneInstanceReady};
use doom_resort::{state::DebrisBurstEvent, world_gen::Model};

#[derive(Component)]
pub(in crate::view) struct Shell(Entity);

/// Offset the dither band by the camera setback. The roof and front wall
/// must clear at the same downhill distance for every snowball size.
pub(in crate::view) fn cut_away_shell(
    camera: Single<&Transform, With<Camera3d>>,
    lodges: Query<(&Approach, &Transform)>,
    mut parts: Query<(&Shell, &mut VisibilityRange)>,
) {
    for (shell, mut range) in &mut parts {
        let Ok((&Approach::Cabana { open }, pose)) = lodges.get(shell.0) else {
            continue;
        };
        let near = if open <= 0.0 {
            0.0..0.0
        } else if open >= 1.0 {
            150.0..150.0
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
        // Fan the seats out from the table. The uphill bench rises higher
        // and the downhill bench travels farther down the slope.
        let p = self.pose.translation;
        let impulse = Vec3::new(p.x * 2.8, 1.5 + p.z, (p.z - 1.17) * 3.0);
        chunk.vel = ev.velocity + ev.source.rotation * impulse;
        chunk.ang_vel = chunk.ang_vel * 0.3 + Vec3::new(-3.8, p.x * 0.7, -p.x);
        chunk.drag = 0.26;
        chunk.bounce = 0.28;
    }
}

impl DebrisAssets {
    pub(super) fn furniture_piece(&self, ev: &DebrisBurstEvent, index: u32) -> Option<&Piece> {
        if ev.model == Some(Model::CabanaLodge) {
            self.furniture.get(index as usize)
        } else {
            None
        }
    }
}

pub(in crate::view) fn prepare_cabana(
    ready: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
    meshes: Query<(&Mesh3d, &Aabb)>,
    mut assets: ResMut<DebrisAssets>,
) {
    assets.furniture.clear();
    for entity in children.iter_descendants(ready.entity()) {
        let Ok((name, pose)) = nodes.get(entity) else {
            continue;
        };
        let part = name.split('.').next().unwrap_or_default();
        let end_margin = match part {
            // A nonzero far fade keeps the dither pipeline active from
            // the first draw. Switching pipelines at the door stalls a frame.
            "CabanaShell" => 445.0..465.0,
            "CabanaFittings" | "CabanaTable" | "CabanaBench" => 106.0..118.0,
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
                if part == "CabanaShell" {
                    commands.entity(child).insert(Shell(ready.entity()));
                } else if matches!(part, "CabanaTable" | "CabanaBench") {
                    assets.furniture.push(Piece {
                        pose: *pose,
                        mesh: mesh.0.clone(),
                        bounds: *bounds,
                    });
                }
            }
        }
    }
}
