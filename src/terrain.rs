//! Terrain heights for rolling, jumping, and placing resort objects.

use crate::config::{PISTE_HALF_WIDTH, TERRAIN_HALF_WIDTH};
use crate::routes::GameMode;
use bevy::prelude::*;

pub const TERRACE_MARGIN: f32 = 9.0;

#[derive(Clone, Copy, Debug)]
pub struct TerracePad {
    pub x: f32,
    pub d: f32,
    pub half_w: f32,
    pub half_l: f32,
    pub target_y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct JumpRampSurface {
    pub x: f32,
    pub d_start: f32,
    pub length: f32,
    pub half_w: f32,
    pub height: f32,
    pub base_y: f32,
}

#[derive(Resource, Clone)]
pub struct MountainTerrain {
    pub mode: GameMode,
    pub terraces: Vec<TerracePad>,
    pub ramps: Vec<JumpRampSurface>,
}

impl Default for MountainTerrain {
    fn default() -> Self {
        Self::new(GameMode::default())
    }
}

impl MountainTerrain {
    pub fn new(mode: GameMode) -> Self {
        let mut terrain = Self {
            mode,
            terraces: Vec::new(),
            ramps: Vec::new(),
        };
        terrain.add_terrace(terrain.center_x(46.0), 46.0, 15.0, 6.0);
        for &(d, offset, width, length) in mode.route().plazas {
            let d = f32::from(d);
            let x = terrain.center_x(d) + f32::from(offset);
            terrain.add_terrace(x, d, f32::from(width), f32::from(length));
        }
        let square = mode.distance() - 48.0;
        terrain.add_terrace(terrain.center_x(square), square, 33.0, 24.0);
        for &(d, offset) in mode.route().ramps {
            let d = f32::from(d);
            let x = terrain.center_x(d) + f32::from(offset);
            // The whole timber wedge rests on a level snow platform.
            terrain.add_terrace(x, d + 6.2, 6.5, 8.5);
            terrain.add_ramp(x, d, 12.4, 4.2, 3.65);
        }
        terrain
    }

    pub fn add_terrace(&mut self, x: f32, d: f32, half_w: f32, half_l: f32) -> f32 {
        let y = self.base_height(x, d);
        self.terraces.push(TerracePad {
            x,
            d,
            half_w,
            half_l,
            target_y: y,
        });
        y
    }

    pub fn add_ramp(&mut self, x: f32, d_start: f32, length: f32, half_w: f32, height: f32) -> f32 {
        let base_y = self.height_at(x, d_start);
        self.ramps.push(JumpRampSurface {
            x,
            d_start,
            length,
            half_w,
            height,
            base_y,
        });
        base_y
    }

    pub fn center_x(&self, d: f32) -> f32 {
        self.mode.route().position(d).0
    }

    pub fn grade(&self, d: f32) -> f32 {
        let route = self.mode.route();
        (route.position(d - 1.0).1 - route.position(d + 1.0).1) * 0.5
    }

    #[inline]
    pub fn center_slope_dx(&self, d: f32) -> f32 {
        let e = 1.0;
        (self.center_x(d + e) - self.center_x(d - e)) / (2.0 * e)
    }

    // Along a row only the sideways offset changes. Share the downhill
    // terms across all vertices and the two lateral normal samples.
    fn base_row(&self, d: f32) -> impl Fn(f32) -> f32 {
        let (center, elevation) = self.mode.route().position(d);
        let mountain = 1.0 - self.mode.progress(d);
        let ridge = (d * 0.009).sin() * 12.0 + (d * 0.023).cos() * 4.0;
        move |x| {
            let offset = x - center;
            let u = offset.abs();
            let piste = elevation - (1.0 - (offset * 0.055).cos()) * (0.08 + mountain * 0.22);
            let t =
                ((u - PISTE_HALF_WIDTH) / (TERRAIN_HALF_WIDTH - PISTE_HALF_WIDTH)).clamp(0.0, 1.5);
            // The high piste cuts into one side of the ridge. It opens onto a broad valley floor.
            let bank = 10.0 + mountain * (32.0 + ridge * offset.signum());
            piste + t * t * bank
        }
    }

    pub fn base_height(&self, x: f32, d: f32) -> f32 {
        self.base_row(d)(x)
    }

    /// Blend the slope into each terrace over its outer nine metres.
    pub fn height_at(&self, x: f32, d: f32) -> f32 {
        self.blend_terraces(x, d, self.base_height(x, d))
    }

    fn blend_terraces(&self, x: f32, d: f32, mut h: f32) -> f32 {
        for pad in &self.terraces {
            let dx = (x - pad.x).abs() - pad.half_w;
            let dd = (d - pad.d).abs() - pad.half_l;
            if dx >= TERRACE_MARGIN || dd >= TERRACE_MARGIN {
                continue;
            }
            let edge = dx.max(dd);
            let w = if edge <= 0.0 {
                1.0
            } else {
                let t = 1.0 - (edge / TERRACE_MARGIN).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            h = h + (pad.target_y - h) * w;
        }
        h
    }

    /// Ground height for snowball physics, plus the grade of the kicker ramp under the ball.
    pub fn ground_with_ramps(&self, x: f32, d: f32) -> (f32, Option<f32>) {
        let mut h = self.height_at(x, d);
        let mut ramp_grade = None;
        for r in &self.ramps {
            if d >= r.d_start && d <= r.d_start + r.length && (x - r.x).abs() <= r.half_w {
                let t = ((d - r.d_start) / r.length).clamp(0.0, 1.0);
                let ry = r.base_y + r.height * t;
                if ry > h {
                    h = ry;
                    ramp_grade = Some(r.height / r.length);
                }
            }
        }
        (h, ramp_grade)
    }

    /// Sample elevations and smooth normals across a horizontal strip.
    pub fn surface_row(&self, d: f32) -> impl Fn(f32) -> (f32, Vec3) + '_ {
        const STEP: f32 = 0.85;
        let row = self.base_row(d);
        let uphill = self.base_row(d - STEP);
        let downhill = self.base_row(d + STEP);
        move |x| {
            let height = |x| self.blend_terraces(x, d, row(x));
            let left = height(x - STEP);
            let right = height(x + STEP);
            let back = self.blend_terraces(x, d - STEP, uphill(x));
            let front = self.blend_terraces(x, d + STEP, downhill(x));
            // Downhill distance increases along negative Z.
            let normal = Vec3::new(
                (left - right) / (2.0 * STEP),
                1.0,
                (front - back) / (2.0 * STEP),
            );
            (height(x), normal.normalize_or_zero())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_rows_match_physics_across_banks_terraces_and_seams() {
        let mut terrain = MountainTerrain::new(GameMode::Scenic);
        let center = terrain.center_x(3000.0);
        terrain.add_terrace(center, 3000.0, 18.0, 12.0);
        for d in [2980.0, 2988.0, 3000.0, 3013.0, 4500.0] {
            let sample = terrain.surface_row(d);
            for offset in [-72.0, -32.0, -18.0, 0.0, 24.0, 41.0, 93.0] {
                let x = center + offset;
                let (height, normal) = sample(x);
                let h = |x, d| terrain.height_at(x, d);
                assert_eq!(height, h(x, d));
                let reference = Vec3::new(
                    h(x - 0.85, d) - h(x + 0.85, d),
                    1.7,
                    h(x, d + 0.85) - h(x, d - 0.85),
                )
                .normalize();
                assert!(normal.abs_diff_eq(reference, 1e-6));
            }
        }
    }

    #[test]
    fn terrace_pad_flattens_terrain_accurately() {
        let mut t = MountainTerrain::default();
        let pad_x = t.center_x(600.0);
        let target = t.add_terrace(pad_x, 600.0, 14.0, 12.0);
        assert!((t.height_at(pad_x, 600.0) - target).abs() < 1e-3);
        assert!((t.height_at(pad_x + 12.0, 610.0) - target).abs() < 1e-3);
        // Outside feather margin, height returns cleanly to base slope.
        let far_h = t.height_at(pad_x + 30.0, 600.0);
        let base_h = t.base_height(pad_x + 30.0, 600.0);
        assert!((far_h - base_h).abs() < 1e-3);
    }
}
