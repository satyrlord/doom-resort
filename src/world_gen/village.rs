use super::spawn::{cabana, random_retro_car, streetlamp};
use super::*;

impl Segment<'_, '_, '_> {
    pub(super) fn parking_lot(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 40.0, 28.0, 28.0);
        for row in 0..3 {
            let rd = d0 + 22.0 + row as f32 * 16.0;
            for col in -2..=2 {
                if col == 0 && row == 1 {
                    continue;
                }
                let rx = cx0 + col as f32 * 7.2;
                let (scene, car) = random_retro_car(self.rng);
                spawn_property(
                    self.commands,
                    scene,
                    Vec3::new(rx, py, -rd),
                    self.rng.gen_range(-0.12..0.12) + if col < 0 { 0.3 } else { -0.3 },
                    1.0,
                    car,
                );
            }
        }
        self.spawn_crowd(10, 20.0, 16.0..60.0, "Car Owner", 45_000);
        92.0
    }

    pub(super) fn cabana_street(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 42.0, 32.0, 28.0);
        for side in [-1.0_f32, 1.0] {
            spawn_property(
                self.commands,
                Model::CabanaLodge,
                Vec3::new(cx0 + side * 15.0, py, -(d0 + 42.0)),
                side * -0.25,
                1.0,
                cabana("Timber Cabana"),
            );
            let lx = cx0 + side * 8.5;
            let ld = d0 + 28.0;
            spawn_property(
                self.commands,
                Model::Lamp,
                Vec3::new(lx, py, -ld),
                0.0,
                1.0,
                streetlamp("Resort Streetlamp"),
            );
        }
        self.spawn_crowd(14, 12.0, 18.0..60.0, "Cabana Guest", 55_000);
        98.0
    }

    pub(super) fn thermal_terrace(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 38.0, 26.0, 24.0);
        spawn_property(
            self.commands,
            Model::Gazebo,
            Vec3::new(cx0 - 9.0, py, -(d0 + 38.0)),
            0.0,
            1.0,
            Destructible {
                name: "Brass-Band Gazebo",
                category: ItemCategory::Building,
                lei_value: 680_000,
                score_value: 760,
                required_tier: 3,
                half_extents: Vec3::new(3.8, 3.0, 3.8),
                material_sfx: SmashSfxKind::Wood,
                mass_gain: 0.16,
                is_finale_palace: false,
            },
        );
        spawn_property(
            self.commands,
            Model::Hottub,
            Vec3::new(cx0 + 10.0, py, -(d0 + 36.0)),
            0.0,
            1.0,
            Destructible {
                name: "Thermal Hot-Tub Deck",
                category: ItemCategory::Building,
                lei_value: 490_000,
                score_value: 620,
                required_tier: 3,
                half_extents: Vec3::new(2.8, 1.0, 2.8),
                material_sfx: SmashSfxKind::Wood,
                mass_gain: 0.12,
                is_finale_palace: false,
            },
        );
        self.spawn_crowd(16, 18.0, 20.0..54.0, "Festival Dancer", 65_000);
        92.0
    }
}
