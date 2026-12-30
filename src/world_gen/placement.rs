//! Features are positioned by downhill distance and signed offset from the route.
use super::catalog::property;
use super::spawn::{spawn_crowd, spawn_passenger, spawn_property, spawn_riders};
use super::*;
use crate::config::PISTE_HALF_WIDTH;
use crate::routes::District;
use crate::state::ItemCategory;
use std::f32::consts::{FRAC_PI_2, TAU};

const SIGN_HALF_WIDTH: f32 = 3.5;
const SIGN_APPROACH: f32 = 22.0;

pub(super) struct Placer<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub terrain: &'a MountainTerrain,
    pub zones: &'a [Zone],
    pub rng: &'a mut StdRng,
    pub seed: u32,
}

impl Placer<'_, '_, '_> {
    pub fn populate(&mut self, zone: &Zone, from: f32, to: f32) {
        let span = from..to;
        let first = zone.sites.partition_point(|s| f32::from(s.at) < from);
        for site in zone.sites[first..]
            .iter()
            .take_while(|s| f32::from(s.at) < to)
        {
            self.place(site, zone.district);
        }
        for r in &self.terrain.ramps {
            if span.contains(&r.d_start) {
                let d = r.d_start + r.length * 0.5;
                self.commands.spawn((
                    Model::Ramp,
                    Transform::from_xyz(r.x, r.base_y, -d),
                    WorldEntity { spawn_d: d },
                ));
            }
        }
        self.verge(zone, from, to);
    }

    fn place(&mut self, site: &Site, district: District) {
        let d = f32::from(site.at);
        let offset = f32::from(site.x);
        let yaw = f32::from(site.yaw).to_radians();
        match site.kind {
            Kind::Object(model) => {
                self.object(model, d, offset, yaw, 1.0);
            }
            Kind::Host(kind) => self.host(site, kind),
            Kind::Lift => self.lift(d),
            Kind::School | Kind::Skiers | Kind::Sledders | Kind::Bobsledders => {
                spawn_riders(self.commands, self.terrain, site, self.rng);
            }
            Kind::Guests => spawn_crowd(self.commands, self.terrain, site, district, self.rng),
            Kind::Parking | Kind::Orchard | Kind::FenceLine | Kind::BusQueue => {
                self.row(site, district, yaw);
            }
        }
    }

    fn row(&mut self, site: &Site, district: District, yaw: f32) {
        let mid = f32::from(site.count - 1) * 0.5;
        for i in 0..site.count {
            let u = (f32::from(i) - mid) * site.kind.spacing();
            let x = f32::from(site.x) + u * yaw.cos();
            let at = f32::from(site.at) + u * yaw.sin();
            if site.kind == Kind::BusQueue {
                spawn_passenger(self.commands, self.terrain, district, at, x, i);
            } else {
                let model = self.row_item(site.kind);
                self.object(model, at, x, yaw, 1.0);
            }
        }
    }

    /// The seed selects the first name, so the names change between runs. The hosts of one
    /// type use the subsequent names in downhill order.
    fn host(&mut self, site: &Site, kind: HostKind) {
        let earlier = self
            .zones
            .iter()
            .flat_map(|zone| &zone.sites)
            .take_while(|other| !std::ptr::eq(*other, site))
            .filter(|other| other.kind == Kind::Host(kind))
            .count();
        let name = kind.name(self.seed as usize % 1024 + earlier);
        let d = f32::from(site.at);
        let x = self.terrain.center_x(d) + f32::from(site.x);
        let entity = spawn_property(
            self.commands,
            Model::Host(kind, site.stars),
            Vec3::new(x, self.terrain.height_at(x, d), -d),
            f32::from(site.yaw).to_radians(),
            1.0,
            kind.property(site.stars, name),
        );
        self.commands.entity(entity).insert(HostSign {
            kind,
            stars: site.stars,
            name,
        });
    }

    fn row_item(&mut self, kind: Kind) -> Model {
        use Model::*;
        let cars = [DaciaBlue, DaciaRed, DaciaCream, LadaNiva, TrabantCar];
        match kind {
            Kind::Parking => cars[self.rng.gen_range(0..cars.len())],
            Kind::Orchard => AppleTree,
            _ => Fence,
        }
    }

    fn object(&mut self, model: Model, d: f32, offset: f32, yaw: f32, scale: f32) -> Entity {
        let x = self.terrain.center_x(d) + offset;
        let prop = property(model);
        let y = if model.is_billboard() {
            self.billboard_base(x, d, yaw, scale)
        } else {
            let depth = match (model, prop.category) {
                (Model::Outcrop, _) => 3.8,
                (Model::PhoneBooth, _) => 0.11,
                (_, ItemCategory::Nature) => 0.18 * scale,
                _ => 0.0,
            };
            self.terrain.height_at(x, d) - depth
        };
        let entity = spawn_property(self.commands, model, Vec3::new(x, y, -d), yaw, scale, prop);
        self.attach_markers(entity, model);
        entity
    }

    fn attach_markers(&mut self, entity: Entity, model: Model) {
        match model {
            Model::GrandArch => {
                self.commands.entity(entity).insert(Arch);
            }
            Model::Lamp => {
                self.commands.entity(entity).insert(LampLight::Boulevard);
            }
            Model::IronLamp => {
                self.commands.entity(entity).insert(LampLight::Iron);
            }
            Model::SpaHotel => {
                self.commands.entity(entity).insert(HostSign {
                    kind: HostKind::Hotel,
                    stars: 0,
                    name: "Centru de Agrement\nCristal",
                });
            }
            _ => {}
        }
    }

    // The two posts are five metres apart. On a slope, seat the lower
    // post below the surface and let the uphill one sit deeper in the snow.
    fn billboard_base(&self, x: f32, d: f32, yaw: f32, scale: f32) -> f32 {
        let (sin, cos) = yaw.sin_cos();
        let ground = |side: f32| self.terrain.height_at(x + side * cos, d + side * sin);
        ground(-2.5 * scale).min(ground(2.5 * scale)) - 0.2
    }

    fn lift(&mut self, d: f32) {
        let center_x = self.terrain.center_x(d);
        let height = self.terrain.height_at(center_x + 28.0, d) + 13.1;
        for side in [-28.0, 28.0] {
            self.object(Model::GondolaTower, d, side, FRAC_PI_2, 1.0);
        }
        self.commands.spawn((
            Cable,
            Transform::from_xyz(center_x, height, -d),
            WorldEntity { spawn_d: d },
        ));
        let base_y = height - 4.35;
        for u in [-17.0, 0.0, 17.0] {
            let pos = Vec3::new(center_x + u, base_y, -d);
            let car = spawn_property(
                self.commands,
                Model::GondolaCabin,
                pos,
                0.0,
                1.0,
                property(Model::GondolaCabin),
            );
            self.commands.entity(car).insert(GondolaCableCar {
                center_x,
                line_d: d,
                u,
                vel_u: 3.4,
                base_y,
            });
        }
    }

    fn verge(&mut self, zone: &Zone, from: f32, to: f32) {
        let count = (f32::from(zone.trees_per_100m) * (to - from) / 100.0).round() as u16;
        for i in 0..count {
            let d = from
                + (to - from) * (f32::from(i) + self.rng.gen_range(0.0..1.0)) / f32::from(count);
            let side = if self.rng.gen_bool(0.5) { -1.0 } else { 1.0 };
            // Open and close the tree line around overlooks instead of marking parallel rows.
            let fringe = (d * 0.018 + side * 2.7).sin() * 6.0;
            let (model, min) = self.tree(zone.biome);
            let x = side * self.rng.gen_range(min + fringe..72.0);
            let yaw = self.rng.gen_range(0.0..TAU);
            let scale = self.rng.gen_range(0.78..1.61);
            // Sample the complete placement before clipping it. Skipping a
            // backdrop tree must not change the next car, rider or fence.
            if x.abs() <= PISTE_HALF_WIDTH
                && !self.blocks_site(model, scale, d, x)
                && !self.blocks_ramp(model, scale, d, x)
            {
                self.object(model, d, x, yaw, scale);
            }
        }
    }

    fn blocks_ramp(&self, model: Model, scale: f32, d: f32, offset: f32) -> bool {
        let half = property(model).half_extents * scale;
        let reach = half.x.hypot(half.z);
        let x = self.terrain.center_x(d) + offset;
        self.terrain.ramps.iter().any(|r| {
            d + reach > r.d_start - 3.5
                && d - reach < r.d_start + r.length + 3.5
                && (x - r.x).abs() < r.half_w + reach
        })
    }

    fn blocks_site(&self, model: Model, scale: f32, d: f32, offset: f32) -> bool {
        let radius = model.canopy().map_or(0.0, |(r, _)| r * scale);
        // Check the whole approach, even if it crosses a zone boundary.
        let reach = (SIGN_HALF_WIDTH + radius).hypot(SIGN_APPROACH + radius);
        self.zones.iter().any(|zone| {
            let first = zone.sites.partition_point(|s| f32::from(s.at) < d - reach);
            zone.sites[first..]
                .iter()
                .take_while(|s| f32::from(s.at) <= d + reach)
                .any(|s| self.overlaps_site(s, d, offset, radius))
        })
    }

    fn overlaps_site(&self, site: &Site, d: f32, offset: f32, radius: f32) -> bool {
        let (width, back, front) = match site.kind {
            Kind::Object(Model::CabanaLodge) => (6.0, 5.0, 12.0),
            Kind::Object(Model::Newsstand | Model::Shelter) => (2.3, 1.75, 3.0),
            Kind::Object(Model::PhoneBooth) => (0.9, 0.9, 1.5),
            Kind::Object(board) if board.is_billboard() => (SIGN_HALF_WIDTH, 0.5, SIGN_APPROACH),
            _ => return false,
        };
        let at = f32::from(site.at);
        let x = self.terrain.center_x(d) + offset - self.terrain.center_x(at) - f32::from(site.x);
        let (sin, cos) = f32::from(site.yaw).to_radians().sin_cos();
        let across = x * cos + (d - at) * sin;
        let uphill = x * sin - (d - at) * cos;
        across.abs() < width + radius && (-radius - back..=front + radius).contains(&uphill)
    }

    fn tree(&mut self, biome: Biome) -> (Model, f32) {
        use Model::*;
        let (common, other, offset) = match biome {
            Biome::Ridge => (SpruceSmall, SpruceTall, 25.0),
            Biome::Forest => (SpruceTall, SpruceSmall, 21.0),
            Biome::FirWood => (SnowFir, SpruceSmall, 27.0),
            Biome::Meadow => (Pine, SpruceTall, 30.0),
            Biome::Park => (AppleTree, SpruceTall, 49.0),
            Biome::Streets => (SpruceTall, SpruceSmall, 50.0),
        };
        (
            if self.rng.gen_bool(0.72) {
                common
            } else {
                other
            },
            offset,
        )
    }
}
