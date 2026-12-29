//! Batch the trees in a 60 m slice at each level of detail.
use super::{Facets, SNOW, cover, ground};
use bevy::prelude::*;
use bevy::render::view::visibility::VisibilityRange;
use doom_resort::{
    config::CHUNK_LENGTH,
    content::{Biome, MapBook},
    terrain::MountainTerrain,
};
use rand::{Rng, rngs::StdRng};

pub(super) struct Woods {
    pub near: Option<Facets>,
    pub far: Facets,
}

impl Woods {
    fn tier(&mut self, edge: [(Vec3, Vec3); 8], tip: Vec3, green: Vec3, cap: Vec3) {
        let Some(near) = &mut self.near else {
            // Software shades the snow across each face of the crown.
            for i in (0..edge.len()).step_by(2) {
                let b = edge[(i + 2) % edge.len()].0;
                self.far
                    .face([edge[i].0, tip, b], [green * 0.58, cap, green * 0.58]);
            }
            return;
        };
        // Keep the full snow line at every outer tip during the crossfade.
        for (mesh, step) in [(near, 1), (&mut self.far, 2)] {
            for i in (0..edge.len()).step_by(step) {
                let (a, c) = edge[i];
                let (b, d) = edge[(i + step) % edge.len()];
                mesh.face([a, c, b], [green * 0.43, green, green * 0.43]);
                mesh.face([b, c, d], [green * 0.43, green, green]);
                mesh.triangle(c, tip, d, cap);
            }
        }
    }

    pub fn meshes(self) -> Vec<(Mesh, VisibilityRange)> {
        if self.far.positions.is_empty() {
            return Vec::new();
        }
        let mut levels = Vec::with_capacity(2);
        let mut start = 0.0..0.0;
        let end = if let Some(near) = self.near {
            let transition = 194.0..218.0;
            levels.push((
                near.mesh(),
                VisibilityRange {
                    start_margin: start,
                    end_margin: transition.clone(),
                    use_aabb: false,
                },
            ));
            start = transition;
            f32::MAX..f32::MAX
        } else {
            335.0..390.0
        };
        levels.push((
            self.far.mesh(),
            VisibilityRange {
                start_margin: start,
                end_margin: end,
                use_aabb: false,
            },
        ));
        levels
    }
}

struct Fir {
    root: Vec3,
    height: f32,
    spread: f32,
    needles: Vec3,
    snow: f32,
}

impl Fir {
    fn draw(&self, woods: &mut Woods, rng: &mut StdRng) {
        let tiers = rng.gen_range(4..=6);
        let step = self.height * 0.83 / tiers as f32;
        let top = self.root + Vec3::Y * self.height;
        let radial = |a: f32| Vec3::new(a.cos(), 0.0, a.sin());
        for mesh in woods.near.iter_mut().chain([&mut woods.far]) {
            for i in 0..4 {
                let point = |j| self.root + radial(j as f32 * std::f32::consts::FRAC_PI_2) * 0.24;
                mesh.triangle(point(i), top, point(i + 1), Vec3::new(0.082, 0.052, 0.038));
            }
        }
        for level in 0..tiers {
            let t = level as f32 / tiers as f32;
            let bottom = self.root + Vec3::Y * (self.height * 0.10 + step * level as f32);
            let tip = top.min(bottom + Vec3::Y * step * 1.79);
            let width = self.spread * (1.0 - t * 0.91);
            let spin = rng.gen_range(0.0..std::f32::consts::TAU);
            // Stagger drooping tips and recesses so the snow rests unevenly.
            let edge: [(Vec3, Vec3); 8] = std::array::from_fn(|i| {
                let angle = spin + i as f32 * std::f32::consts::FRAC_PI_4;
                let length = if i.is_multiple_of(2) { 1.0 } else { 0.68 };
                let out = radial(angle) * width * length * rng.gen_range(0.78..1.24);
                let p = bottom + out + Vec3::Y * (step * (1.0 - length) * 0.85);
                let line = 0.70 - self.snow * rng.gen_range(0.26..0.56);
                (p, p.lerp(tip, line) + out * 0.19)
            });
            let green = self.needles * (0.66 + 0.48 * t);
            let cap = green.lerp(SNOW, self.snow * (0.72 + t * 0.24));
            woods.tier(edge, tip, green, cap);
        }
    }
}

/// Open glades between stands instead of spacing the trees in parallel rows.
fn density(u: f32, d: f32) -> f32 {
    let light = (d * 0.057 + u * 0.09).sin() + 0.67 * (d * 0.028 - u * 0.17).cos();
    (0.72 + light * 0.59).clamp(0.05, 1.0)
}

pub(super) fn grove(
    woods: &mut Woods,
    terrain: &MountainTerrain,
    maps: &MapBook,
    rng: &mut StdRng,
    start: f32,
    side: f32,
) {
    for row in 0..12 {
        for col in 0..7 {
            let d = start + (row as f32 + rng.gen_range(0.06..0.94)) * CHUNK_LENGTH / 12.0;
            let zone = maps.zone(terrain.mode, d);
            // Close the valley beyond the finish, well past the celebration camera.
            let beyond = ((d - terrain.mode.distance() - 115.0) / 135.0).clamp(0.0, 1.0);
            let inner = 60.0 * (1.0 - beyond);
            let u = side * (inner + (96.0 - inner) * col as f32 / 7.0 + rng.gen_range(-2.2..2.2));
            let stand = density(u, d);
            if rng.gen_range(0.0..40.0) >= f32::from(zone.trees_per_100m) * stand {
                continue;
            }
            let narrow = zone.biome == Biome::FirWood;
            let height = rng.gen_range(5.5..15.5) * (0.78 + 0.38 * stand);
            let width = if narrow { 0.15 } else { 0.21 };
            let warm = Vec3::new(0.074, 0.142, 0.057);
            let cool = Vec3::new(0.018, 0.083, 0.084);
            let tree = Fir {
                root: ground(terrain, u, d) - Vec3::Y * 0.84,
                height,
                spread: height * width * rng.gen_range(0.72..1.26),
                needles: cool.lerp(warm, rng.gen_range(0.0..1.0)) * rng.gen_range(0.56..1.17),
                snow: cover(zone) * rng.gen_range(0.32..1.0),
            };
            tree.draw(woods, rng);
        }
    }
}
