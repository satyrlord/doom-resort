use super::spawn::bus;
use super::*;

impl Segment<'_, '_, '_> {
    pub(super) fn opening(self) {
        let d0 = self.d0;
        let arch_d = d0 + 10.0;
        let acx = self.terrain.center_x(arch_d);
        let ay = self.terrain.add_terrace(acx, arch_d, 18.0, 8.0);
        let arch = spawn_property(
            self.commands,
            Model::GrandArch,
            Vec3::new(acx, ay, -arch_d),
            0.0,
            1.0,
            Destructible {
                name: "Piscu Roșu Arch",
                category: ItemCategory::Landmark,
                lei_value: 900_000,
                score_value: 1400,
                required_tier: 4,
                half_extents: Arch::HALF_EXTENTS,
                material_sfx: SmashSfxKind::Concrete,
                mass_gain: 0.25,
                is_finale_palace: false,
            },
        );
        self.commands.entity(arch).insert(Arch);
        for i in -2..=2 {
            let fx = acx + i as f32 * 5.2;
            let fy = self.terrain.height_at(fx, arch_d - 6.0);
            spawn_property(
                self.commands,
                Model::Fence,
                Vec3::new(fx, fy, -(arch_d - 6.0)),
                0.0,
                1.0,
                Destructible {
                    name: "Ski Fence",
                    category: ItemCategory::Prop,
                    lei_value: 18_000,
                    score_value: 95,
                    required_tier: 1,
                    half_extents: Vec3::new(1.9, 0.7, 0.35),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.03,
                    is_finale_palace: false,
                },
            );
        }
        for i in 0..10 {
            let sd = arch_d + 16.0 + i as f32 * 4.5;
            spawn_skier(
                self.commands,
                self.terrain,
                self.terrain.center_x(sd) - 4.0 + (i as f32 * 0.5).sin() * 2.0,
                sd,
                BystanderKind::SkiSchool,
                self.rng,
            );
        }
        for i in -2..=2 {
            spawn_property(
                self.commands,
                Model::Skirack,
                Vec3::new(
                    acx + i as f32 * 4.0,
                    self.terrain.height_at(acx + i as f32 * 4.0, arch_d + 22.0),
                    -(arch_d + 22.0),
                ),
                0.0,
                1.0,
                Destructible {
                    name: "Ski Rack",
                    category: ItemCategory::Prop,
                    lei_value: 35_000,
                    score_value: 140,
                    required_tier: 1,
                    half_extents: Vec3::new(1.5, 0.9, 0.5),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.035,
                    is_finale_palace: false,
                },
            );
        }
    }

    pub(super) fn palace(self) {
        let d0 = self.d0;
        let pd = d0 + 40.0;
        let pcx = self.terrain.center_x(pd);
        let py = self.terrain.add_terrace(pcx, pd, 34.0, 28.0);
        spawn_property(
            self.commands,
            Model::PalaceFinale,
            Vec3::new(pcx, py, -pd),
            0.0,
            1.0,
            Destructible {
                name: "Palatul Sporturilor ’84",
                category: ItemCategory::Landmark,
                lei_value: 25_000_000,
                score_value: 12_000,
                required_tier: 5,
                half_extents: Vec3::new(16.0, 10.0, 12.0),
                material_sfx: SmashSfxKind::Concrete,
                mass_gain: 0.4,
                is_finale_palace: true,
            },
        );
        for sx in [-18.0_f32, -10.0, 10.0, 18.0] {
            let lx = pcx + sx;
            let ld = pd - 20.0;
            self.commands.spawn((
                Model::Lamp,
                LampLight::Palace,
                Transform::from_xyz(lx, self.terrain.height_at(lx, ld), -ld),
                WorldEntity { spawn_d: ld },
            ));
        }
        for _ in 0..24 {
            let tx = pcx + self.rng.gen_range(-20.0..20.0);
            let td = pd - self.rng.gen_range(16.0..34.0);
            spawn_tourist(
                self.commands,
                self.terrain,
                (tx, td),
                "Congress Delegate",
                120_000,
                self.rng,
            );
        }
    }

    pub(super) fn parade(mut self, seg: u32) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 40.0, 34.0, 28.0);
        if seg.is_multiple_of(2) {
            let arch = spawn_property(
                self.commands,
                Model::GrandArch,
                Vec3::new(cx0, py, -(d0 + 40.0)),
                0.0,
                1.0,
                Destructible {
                    name: "Parade Triumph Arch",
                    category: ItemCategory::Landmark,
                    lei_value: 1_600_000,
                    score_value: 1900,
                    required_tier: 4,
                    half_extents: Arch::HALF_EXTENTS,
                    material_sfx: SmashSfxKind::Concrete,
                    mass_gain: 0.24,
                    is_finale_palace: false,
                },
            );
            self.commands.entity(arch).insert(Arch);
            for sx in [-20.0_f32, 20.0] {
                spawn_property(
                    self.commands,
                    Model::BillboardCongres,
                    Vec3::new(cx0 + sx, py, -(d0 + 24.0)),
                    -0.25 * sx.signum(),
                    1.0,
                    Destructible {
                        name: "Congress Banner Sign",
                        category: ItemCategory::Prop,
                        lei_value: 110_000,
                        score_value: 300,
                        required_tier: 1,
                        half_extents: Vec3::new(3.2, 2.5, 0.5),
                        material_sfx: SmashSfxKind::Wood,
                        mass_gain: 0.06,
                        is_finale_palace: false,
                    },
                );
            }
        } else {
            for bx in [-12.0_f32, 12.0] {
                spawn_property(
                    self.commands,
                    Model::IkarusBus,
                    Vec3::new(cx0 + bx, py, -(d0 + 40.0)),
                    0.0,
                    1.0,
                    bus("VIP Parade Bus", 1_050_000, 1150),
                );
            }
            spawn_property(
                self.commands,
                Model::Gazebo,
                Vec3::new(cx0, py, -(d0 + 42.0)),
                0.0,
                1.0,
                Destructible {
                    name: "Parade Bandstand",
                    category: ItemCategory::Building,
                    lei_value: 780_000,
                    score_value: 880,
                    required_tier: 3,
                    half_extents: Vec3::new(3.8, 3.0, 3.8),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.18,
                    is_finale_palace: false,
                },
            );
        }
        self.spawn_crowd(20, 20.0, 16.0..60.0, "Parade Spectator", 95_000);
        98.0
    }
}
