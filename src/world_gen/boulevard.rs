use super::spawn::{bus, cabana, random_retro_car, streetlamp};
use super::*;

impl Segment<'_, '_, '_> {
    pub(super) fn hotel_strip(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 48.0, 36.0, 30.0);
        for side in [-1.0_f32, 1.0] {
            spawn_property(
                self.commands,
                Model::HotelPanelak,
                Vec3::new(cx0 + side * 19.0, py, -(d0 + 48.0)),
                side * -0.10,
                1.0,
                Destructible {
                    name: "Hotel Carpați Wing",
                    category: ItemCategory::Building,
                    lei_value: 3_800_000,
                    score_value: 2400,
                    required_tier: 4,
                    half_extents: Vec3::new(8.8, 8.2, 5.8),
                    material_sfx: SmashSfxKind::Concrete,
                    mass_gain: 0.30,
                    is_finale_palace: false,
                },
            );
        }
        for ld in [d0 + 20.0, d0 + 46.0] {
            for side in [-1.0_f32, 1.0] {
                let lx = cx0 + side * 8.5;
                let lamp = spawn_property(
                    self.commands,
                    Model::Lamp,
                    Vec3::new(lx, py, -ld),
                    0.0,
                    1.0,
                    streetlamp("Boulevard Lamp"),
                );
                self.commands.entity(lamp).insert(LampLight::Boulevard);
            }
        }
        for col in [-4.5_f32, 4.5] {
            let (scene, car) = random_retro_car(self.rng);
            spawn_property(
                self.commands,
                scene,
                Vec3::new(cx0 + col, py, -(d0 + 30.0)),
                0.0,
                1.0,
                car,
            );
        }
        self.spawn_crowd(16, 11.0, 16.0..66.0, "Hotel Tourist", 75_000);
        114.0
    }

    pub(super) fn bus_depot(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 44.0, 32.0, 28.0);
        for bx in [-14.0_f32, 0.0, 14.0] {
            spawn_property(
                self.commands,
                Model::IkarusBus,
                Vec3::new(cx0 + bx, py, -(d0 + 44.0)),
                self.rng.gen_range(-0.15..0.15),
                1.0,
                bus("Ikarus-260 Ski Bus", 850_000, 950),
            );
        }
        for tx in [-10.0_f32, 10.0] {
            spawn_property(
                self.commands,
                Model::TractorPlow,
                Vec3::new(cx0 + tx, py, -(d0 + 24.0)),
                0.4 * tx.signum(),
                1.0,
                Destructible {
                    name: "Snow-Plow Tractor",
                    category: ItemCategory::Vehicle,
                    lei_value: 410_000,
                    score_value: 600,
                    required_tier: 3,
                    half_extents: Vec3::new(1.65, 1.45, 2.55),
                    material_sfx: SmashSfxKind::Car,
                    mass_gain: 0.15,
                    is_finale_palace: false,
                },
            );
        }
        self.spawn_crowd(14, 18.0, 16.0..60.0, "Bus Commuter", 60_000);
        104.0
    }

    pub(super) fn slalom_jump(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let rx = cx0 + self.rng.gen_range(-10.0..10.0);
        self.spawn_ramp(rx, d0 + 12.0);
        let py = self.terrain.add_terrace(cx0, d0 + 50.0, 28.0, 22.0);
        spawn_property(
            self.commands,
            Model::CabanaLodge,
            Vec3::new(cx0 - 14.0, py, -(d0 + 50.0)),
            0.2,
            1.0,
            cabana("Sanatorium Lodge"),
        );
        for i in 0..12 {
            let sd = d0 + 36.0 + i as f32 * 3.5;
            spawn_skier(
                self.commands,
                self.terrain,
                self.terrain.center_x(sd) + self.rng.gen_range(-16.0..16.0),
                sd,
                BystanderKind::Skier,
                self.rng,
            );
        }
        98.0
    }
}
