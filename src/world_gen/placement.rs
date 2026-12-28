//! Features are positioned by downhill distance and signed offset from the route.
use super::catalog::property;
use super::spawn::{spawn_property, spawn_skier, spawn_tourist};
use super::*;
use crate::routes::District;
use crate::state::ItemCategory;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) struct Placer<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub terrain: &'a MountainTerrain,
    pub rng: &'a mut StdRng,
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
        let count = usize::from(site.count);
        match site.kind {
            Kind::Object(model) => {
                self.object(model, d, offset, yaw, 1.0);
            }
            Kind::Lift => self.lift(d),
            Kind::School | Kind::Skiers | Kind::Guests => self.people(site, district),
            Kind::Parking | Kind::Orchard | Kind::FenceLine => {
                for i in 0..count {
                    let model = self.row_item(site.kind);
                    let step = site.kind.spacing();
                    let u = (i as f32 - (count - 1) as f32 * 0.5) * step;
                    let x = offset + u * yaw.cos();
                    let at = d + u * yaw.sin();
                    self.object(model, at, x, yaw, 1.0);
                }
            }
        }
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

    fn people(&mut self, site: &Site, district: District) {
        let d = f32::from(site.at);
        let offset = f32::from(site.x);
        let (label, value) = match district {
            District::Summit => ("Summit Visitor", 35_000),
            District::Village => ("Cabana Guest", 55_000),
            District::Boulevard => ("Hotel Tourist", 75_000),
            District::Congress => ("Congress Delegate", 120_000),
            District::Town => ("Local Resident", 80_000),
        };
        for i in 0..site.count {
            let at = d + f32::from(i) * 2.8;
            let x = self.terrain.center_x(at) + offset;
            if site.kind == Kind::Guests {
                let pos = (
                    self.terrain.center_x(d) + offset + self.rng.gen_range(-3.2..3.2),
                    d + self.rng.gen_range(-3.0..3.0),
                );
                spawn_tourist(self.commands, self.terrain, pos, label, value, self.rng);
            } else {
                let (kind, spread) = if site.kind == Kind::School {
                    (BystanderKind::SkiSchool, 1.3)
                } else {
                    (BystanderKind::Skier, 8.0)
                };
                spawn_skier(
                    self.commands,
                    self.terrain,
                    x + self.rng.gen_range(-spread..spread),
                    at,
                    kind,
                    self.rng,
                );
            }
        }
    }

    fn object(&mut self, model: Model, d: f32, offset: f32, yaw: f32, scale: f32) -> Entity {
        let x = self.terrain.center_x(d) + offset;
        let mut y = self.terrain.height_at(x, d);
        let prop = property(model);
        if model == Model::Outcrop {
            y -= 3.8;
        } else if matches!(prop.category, ItemCategory::Nature) {
            y -= 0.18 * scale;
        }
        let entity = spawn_property(self.commands, model, Vec3::new(x, y, -d), yaw, scale, prop);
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
            _ => {}
        }
        entity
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
            self.object(model, d, x, yaw, scale);
        }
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
