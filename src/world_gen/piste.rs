use super::*;

impl Segment<'_, '_, '_> {
    pub(super) fn mici_plaza(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let py = self.terrain.add_terrace(cx0, d0 + 36.0, 26.0, 24.0);
        for kx in [-12.0_f32, 0.0, 12.0] {
            spawn_property(
                self.commands,
                Model::KioskMici,
                Vec3::new(cx0 + kx, py, -(d0 + 36.0)),
                self.rng.gen_range(-0.18..0.18),
                1.0,
                Destructible {
                    name: "Mici & Vin Fiert Kiosk",
                    category: ItemCategory::Building,
                    lei_value: 260_000,
                    score_value: 480,
                    required_tier: 2,
                    half_extents: Vec3::new(2.2, 1.8, 1.8),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.14,
                    is_finale_palace: false,
                },
            );
        }
        for bx in [-16.0_f32, -6.0, 6.0, 16.0] {
            spawn_property(
                self.commands,
                Model::Bench,
                Vec3::new(cx0 + bx, py, -(d0 + 24.0)),
                0.0,
                1.0,
                Destructible {
                    name: "Park Bench",
                    category: ItemCategory::Prop,
                    lei_value: 16_000,
                    score_value: 90,
                    required_tier: 1,
                    half_extents: Vec3::new(1.0, 0.5, 0.4),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.03,
                    is_finale_palace: false,
                },
            );
        }
        self.spawn_crowd(14, 19.0, 16.0..50.0, "Mici Queue Guest", 35_000);
        spawn_property(
            self.commands,
            Model::Billboard,
            Vec3::new(cx0 + 18.0, py, -(d0 + 16.0)),
            -0.32,
            1.0,
            Destructible {
                name: "Resort Billboard",
                category: ItemCategory::Prop,
                lei_value: 65_000,
                score_value: 200,
                required_tier: 1,
                half_extents: Vec3::new(3.2, 2.5, 0.5),
                material_sfx: SmashSfxKind::Wood,
                mass_gain: 0.05,
                is_finale_palace: false,
            },
        );
        88.0
    }

    pub(super) fn gondola_line(mut self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let ramp_x = cx0 + self.rng.gen_range(-8.0..8.0);
        self.spawn_ramp(ramp_x, d0 + 10.0);
        let line_d = d0 + 38.0;
        let line_cx = self.terrain.center_x(line_d);
        for sx in [-28.0_f32, 28.0] {
            let ty = self.terrain.height_at(line_cx + sx, line_d);
            spawn_property(
                self.commands,
                Model::GondolaTower,
                Vec3::new(line_cx + sx, ty, -line_d),
                0.0,
                1.0,
                Destructible {
                    name: "Gondola Tower",
                    category: ItemCategory::Landmark,
                    lei_value: 450_000,
                    score_value: 700,
                    required_tier: 3,
                    half_extents: Vec3::new(2.0, 7.0, 2.0),
                    material_sfx: SmashSfxKind::Concrete,
                    mass_gain: 0.14,
                    is_finale_palace: false,
                },
            );
        }
        let cab_y = self.terrain.height_at(line_cx, line_d) + 3.8;
        for i in 0..3 {
            let u = (i as f32 - 1.0) * 16.0;
            self.commands.spawn((
                Model::GondolaCabin,
                Transform::from_xyz(line_cx + u, cab_y, -line_d),
                WorldEntity { spawn_d: line_d },
                GondolaCableCar {
                    center_x: line_cx,
                    line_d,
                    u,
                    vel_u: 3.4,
                    base_y: cab_y,
                },
                Destructible {
                    name: "Vintage Gondola",
                    category: ItemCategory::Gondola,
                    lei_value: 520_000,
                    score_value: 820,
                    required_tier: 2,
                    half_extents: Vec3::new(1.5, 1.8, 1.4),
                    material_sfx: SmashSfxKind::Glass,
                    mass_gain: 0.18,
                    is_finale_palace: false,
                },
            ));
        }
        for i in 0..10 {
            let sd = d0 + 52.0 + i as f32 * 4.0;
            spawn_skier(
                self.commands,
                self.terrain,
                self.terrain.center_x(sd) + self.rng.gen_range(-18.0..18.0),
                sd,
                BystanderKind::Skier,
                self.rng,
            );
        }
        96.0
    }

    pub(super) fn ski_school(self) -> f32 {
        let d0 = self.d0;
        let cx0 = self.terrain.center_x(d0);
        let lead_u = self.rng.gen_range(-10.0..10.0);
        for i in 0..11 {
            let sd = d0 + 12.0 + i as f32 * 4.8;
            spawn_skier(
                self.commands,
                self.terrain,
                self.terrain.center_x(sd) + lead_u,
                sd,
                BystanderKind::SkiSchool,
                self.rng,
            );
        }
        for i in 0..5 {
            let fx = cx0 + (i as f32 - 2.0) * 8.5;
            let fd = d0 + 28.0 + (i % 2) as f32 * 18.0;
            spawn_property(
                self.commands,
                Model::Fence,
                Vec3::new(fx, self.terrain.height_at(fx, fd), -fd),
                self.rng.gen_range(-0.15..0.15),
                1.0,
                Destructible {
                    name: "Slalom Fence",
                    category: ItemCategory::Prop,
                    lei_value: 18_000,
                    score_value: 95,
                    required_tier: 1,
                    half_extents: Vec3::new(1.9, 0.7, 0.35),
                    material_sfx: SmashSfxKind::Wood,
                    mass_gain: 0.032,
                    is_finale_palace: false,
                },
            );
        }
        for i in 0..4 {
            let sd = d0 + 22.0 + i as f32 * 15.0;
            let su = if i % 2 == 0 { -16.0 } else { 16.0 };
            spawn_property(
                self.commands,
                Model::SpruceSmall,
                Vec3::new(
                    self.terrain.center_x(sd) + su,
                    self.terrain.height_at(self.terrain.center_x(sd) + su, sd),
                    -sd,
                ),
                self.rng.gen_range(0.0..std::f32::consts::TAU),
                1.0,
                Destructible {
                    name: "Young Spruce",
                    category: ItemCategory::Nature,
                    lei_value: 15_000,
                    score_value: 110,
                    required_tier: 2,
                    half_extents: Vec3::new(0.95, 2.5, 0.95),
                    material_sfx: SmashSfxKind::Tree,
                    mass_gain: 0.05,
                    is_finale_palace: false,
                },
            );
        }
        82.0
    }
}
