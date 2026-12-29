//! Two ranges between the ski run and the panorama.
use super::{Facets, SNOW, cover};
use bevy::prelude::*;
use doom_resort::{config::CHUNK_LENGTH, content::MapBook, terrain::MountainTerrain};
use noise::{NoiseFn, Perlin};
use rand::{Rng, SeedableRng, rngs::StdRng};

#[derive(Clone, Copy)]
struct Sample {
    point: Vec3,
    shade: f32,
    snow: f32,
}

struct Range<'a> {
    terrain: &'a MountainTerrain,
    maps: &'a MapBook,
    noise: Perlin,
    side: f32,
    far: bool,
    software: bool,
}

impl Range<'_> {
    fn row(&self, d: f32) -> [Sample; 13] {
        let mode = self.terrain.mode;
        let (x, y) = mode.route().position(d);
        let mountain = 1.0 - mode.progress(d);
        let (foot, run, relief) = if self.far {
            (156.0, 157.0, 65.0 + 104.0 * mountain)
        } else {
            (78.0, 98.0, 24.0 + 51.0 * mountain)
        };
        let sample = |scale: f32, shift: f32| {
            self.noise.get([
                f64::from(d / run * scale),
                f64::from(self.side * foot + shift),
            ]) as f32
        };
        // Long waves shape the skyline. Shorter folds break up the slope below it.
        let span = run * (1.0 + 0.32 * sample(0.65, 1.35));
        let height = relief
            * (0.90
                + 0.51 * sample(0.63, 0.3)
                + 0.12 * sample(2.1, 0.4)
                + 0.032 * sample(6.7, 0.7));
        let (zone, next, mix) = self.maps.transition(mode, d);
        let winter = cover(zone).lerp(cover(next), mix);
        let line = if self.far { 0.65 } else { 0.95 };
        std::array::from_fn(|i| {
            let t = i as f32 * 0.1;
            // The eroded channels continue down the mountain. Snow settles
            // in the hollows while the ridges between them expose rock.
            let gully = (1.0 - sample(4.7, 0.92 * t).abs() * 3.2).max(0.0);
            let fold = sample(2.4, t * 1.7) * 0.155 + sample(6.2, 4.5 * t) * 0.059;
            let profile = 0.5 - 0.5 * (t * std::f32::consts::PI).cos();
            let h = height * (profile * (1.0 - gully * 0.11) + fold) - 13.0 * (1.0 - profile);
            let band = (profile - line + sample(4.2, 4.9 * t) * 0.47 + gully * 0.23) * 4.5;
            Sample {
                point: Vec3::new(x + self.side * (foot + span * t), y + h, -d),
                shade: 0.92 + fold - 0.34 * gully,
                snow: band.clamp(0.0, 1.0) * (winter + mountain * 0.3).min(1.0),
            }
        })
    }

    fn slope(&self, mesh: &mut Facets, samples: [Sample; 3]) {
        let [a, b, c] = samples.map(|s| s.point);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let ledge = ((normal.y - 0.37) * 2.6).clamp(0.0, 1.0);
        let haze = Vec3::new(0.29, 0.39, 0.56);
        let woods = Vec3::new(0.044, 0.115, 0.116);
        let stone = Vec3::new(0.14, 0.155, 0.19);
        let rock = if self.far {
            stone
        } else {
            stone.lerp(woods, ledge)
        };
        let tints = samples.map(|s| {
            (rock * s.shade)
                .lerp(SNOW, ledge * s.snow * 0.9)
                .lerp(haze, if self.far { 0.38 } else { 0.2 })
        });
        mesh.face([a, b, c], tints);
    }

    fn treeline(&self, mesh: &mut Facets, a: &[Sample], b: &[Sample], rng: &mut StdRng) {
        for j in 3..10 {
            let d = -(a[j].point.z + b[j].point.z) * 0.5;
            let density = self.maps.zone(self.terrain.mode, d).trees_per_100m;
            if rng.gen_range(0..45) < density && a[j].snow < 0.5 {
                treetop(mesh, [a[j], a[j + 1], b[j]], rng);
            }
        }
    }

    fn strip(&self, mesh: &mut Facets, start: f32, rng: &mut StdRng) {
        let rows = match (self.software, self.far) {
            (true, true) => 5,
            (false, false) => 20,
            _ => 10,
        };
        let mut row = self.row(start);
        for i in 1..=rows {
            let d = start + i as f32 * (CHUNK_LENGTH / rows as f32);
            let next = self.row(d);
            let (a, b) = if self.side > 0.0 {
                (row, next)
            } else {
                (next, row)
            };
            for j in 0..row.len() - 1 {
                self.slope(mesh, [a[j], a[j + 1], b[j]]);
                self.slope(mesh, [a[j + 1], b[j + 1], b[j]]);
            }
            if !self.far && !self.software {
                self.treeline(mesh, &a, &b, rng);
            }
            row = next;
        }
    }
}

/// Only crowns break the skyline at this distance. Plant them on the actual triangle.
fn treetop(mesh: &mut Facets, slope: [Sample; 3], rng: &mut StdRng) {
    let [a, b, c] = slope.map(|s| s.point);
    let root = a
        .lerp(b, rng.gen_range(0.0..1.0))
        .lerp(c, rng.gen_range(0.0..0.8));
    let height = rng.gen_range(3.0..8.2);
    let green = Vec3::new(0.089, 0.15, 0.18) * rng.gen_range(0.67..1.18);
    let cap = green.lerp(SNOW, 0.11 + slope[0].snow * 0.7);
    for (base, top, radius) in [(-0.30, 0.75, 0.39), (0.32, 1.0, 0.26)] {
        let tip = root + Vec3::Y * height * top;
        let branch = |r| root + (Vec3::Y * base + r * radius) * height;
        let ring = [
            branch(Vec3::X),
            branch(Vec3::Z),
            branch(Vec3::NEG_X),
            branch(Vec3::NEG_Z),
        ];
        for i in 0..4 {
            mesh.face([ring[i], tip, ring[(i + 1) % 4]], [green, cap, green]);
        }
    }
}

pub(super) fn build(
    mesh: &mut Facets,
    terrain: &MountainTerrain,
    maps: &MapBook,
    start: f32,
    side: f32,
    software: bool,
) {
    let mut rng = StdRng::seed_from_u64(u64::from(start.to_bits()) ^ u64::from(side.to_bits()));
    let noise = Perlin::new(1984 + terrain.mode as u32);
    for far in [false, true] {
        Range {
            terrain,
            maps,
            noise,
            side,
            far,
            software,
        }
        .strip(mesh, start, &mut rng);
    }
}
