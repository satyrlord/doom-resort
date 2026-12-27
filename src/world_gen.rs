//! 4-Zone Pure Destruction Buffet Director & GLB Scene Loader.
//!
//! Streams authentic 1980s Eastern Bloc ski resort setpieces ahead of the player:
//!   - Zone 1 (0..1350m):    Varful Cetatii — Welcome Arch, Ski-School Snakes, Mici Plazas,
//!     Jump Ramps aimed at Vintage Gondolas, Carpathian Spruce Glades.
//!   - Zone 2 (1350..2750m): Satul Cabanelor — Timber Cabana Streets, Dacia/Trabant/Lada
//!     Parking Lots, Thermal Hot-Tub Terraces, Brass-Band Gazebos.
//!   - Zone 3 (2750..4350m): Bulevardul Sanatoriului — Brutalist Concrete Hotels (Hotel Carpati),
//!     Ikarus-260 Bus Depots, Snow-Tractor Yards, Grand Slalom Plazas.
//!   - Zone 4 (4350..5400m): Piata Congresului — Ceremonial Parade Gates, VIP Convoys,
//!     and Palatul Sporturilor de Iarna '84 Grand Finale Palace!
//!
//! Zero enemies, zero tunnels/caves, zero yeti/monsters, zero powerup icons, zero gore!

use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::bystanders::{Bystander, BystanderKind};
use crate::config::{
    CHUNK_LENGTH, DESPAWN_BEHIND, PALACE_DISTANCE, SPAWN_AHEAD, TOUR_DISTANCE, ZONE_1_END,
    ZONE_2_END, ZONE_3_END,
};
use crate::destructibles::{Arch, Destructible, GondolaCableCar, WorldEntity};
use crate::preview::RequiredAssets;
use crate::snowball::Snowball;
use crate::state::{AppState, GameMode, GameSession, ItemCategory, SmashSfxKind};
use crate::terrain::{refresh_chunk_mesh, MountainTerrain, TerrainVisuals};

#[derive(Resource)]
pub struct ResortAssets {
    pub dacia_cream: Handle<Scene>,
    pub dacia_blue: Handle<Scene>,
    pub dacia_red: Handle<Scene>,
    pub lada_niva: Handle<Scene>,
    pub trabant_car: Handle<Scene>,
    pub ikarus_bus: Handle<Scene>,
    pub tractor_plow: Handle<Scene>,

    pub kiosk_mici: Handle<Scene>,
    pub cabana_lodge: Handle<Scene>,
    pub hotel_panelak: Handle<Scene>,
    pub grand_arch: Handle<Scene>,
    pub gondola_tower: Handle<Scene>,
    pub gondola_cabin: Handle<Scene>,
    pub gazebo: Handle<Scene>,
    pub hottub: Handle<Scene>,
    pub palace_finale: Handle<Scene>,

    pub spruce_small: Handle<Scene>,
    pub spruce_tall: Handle<Scene>,
    pub bench: Handle<Scene>,
    pub lamp: Handle<Scene>,
    pub skirack: Handle<Scene>,
    pub fence: Handle<Scene>,
    pub ramp: Handle<Scene>,
    pub billboard: Handle<Scene>,
    pub billboard_congres: Handle<Scene>,

    pub skier_red: Handle<Scene>,
    pub skier_teal: Handle<Scene>,
    pub skier_mustard: Handle<Scene>,
    pub tourist_plum: Handle<Scene>,
    pub tourist_olive: Handle<Scene>,
}

#[derive(Resource)]
pub struct WorldDirector {
    pub next_d: f32,
    pub seg_count: u32,
    pub palace_spawned_lap: u32,
    pub rng: StdRng,
}

impl Default for WorldDirector {
    fn default() -> Self {
        Self {
            next_d: 36.0,
            seg_count: 0,
            palace_spawned_lap: 0,
            rng: StdRng::seed_from_u64(1984),
        }
    }
}

pub fn load_resort_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut required: ResMut<RequiredAssets>,
) {
    let mut s = |name: &str| {
        let scene =
            asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}")));
        required.track(&scene);
        scene
    };
    commands.insert_resource(ResortAssets {
        dacia_cream: s("dacia_cream.glb"),
        dacia_blue: s("dacia_blue.glb"),
        dacia_red: s("dacia_red.glb"),
        lada_niva: s("lada_niva.glb"),
        trabant_car: s("trabant_car.glb"),
        ikarus_bus: s("ikarus_bus.glb"),
        tractor_plow: s("tractor_plow.glb"),

        kiosk_mici: s("kiosk_mici.glb"),
        cabana_lodge: s("cabana_lodge.glb"),
        hotel_panelak: s("hotel_panelak.glb"),
        grand_arch: s("grand_arch.glb"),
        gondola_tower: s("gondola_tower.glb"),
        gondola_cabin: s("gondola_cabin.glb"),
        gazebo: s("prop_gazebo.glb"),
        hottub: s("prop_hottub.glb"),
        palace_finale: s("palace_finale.glb"),

        spruce_small: s("spruce_small.glb"),
        spruce_tall: s("spruce_tall.glb"),
        bench: s("prop_bench.glb"),
        lamp: s("prop_lamp.glb"),
        skirack: s("prop_skirack.glb"),
        fence: s("prop_fence.glb"),
        ramp: s("prop_ramp.glb"),
        billboard: s("prop_billboard.glb"),
        billboard_congres: s("prop_billboard_congres.glb"),

        skier_red: s("skier_red.glb"),
        skier_teal: s("skier_teal.glb"),
        skier_mustard: s("skier_mustard.glb"),
        tourist_plum: s("tourist_plum.glb"),
        tourist_olive: s("tourist_olive.glb"),
    });
    commands.insert_resource(WorldDirector::default());
}

fn spawn_destr(
    commands: &mut Commands,
    scene: Handle<Scene>,
    pos: Vec3,
    yaw: f32,
    scale: f32,
    destr: Destructible,
) -> Entity {
    commands
        .spawn((
            SceneRoot(scene),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            WorldEntity { spawn_d: -pos.z },
            destr,
        ))
        .id()
}

fn spawn_skier(
    commands: &mut Commands,
    assets: &ResortAssets,
    terrain: &MountainTerrain,
    x: f32,
    d: f32,
    kind: BystanderKind,
    rng: &mut StdRng,
) {
    let scene = match rng.gen_range(0..3) {
        0 => assets.skier_red.clone(),
        1 => assets.skier_teal.clone(),
        _ => assets.skier_mustard.clone(),
    };
    let y = terrain.height_at(x, d);
    let label = if kind == BystanderKind::SkiSchool {
        "Ski School Pupil"
    } else {
        "Resort Skier"
    };
    commands.spawn((
        SceneRoot(scene),
        Transform::from_xyz(x, y, -d).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        WorldEntity { spawn_d: d },
        Bystander {
            kind,
            label,
            lei_value: 25_000,
            score_value: 140,
            base_x: x,
            d,
            y_offset: 0.0,
            phase: rng.gen_range(0.0..std::f32::consts::TAU),
            speed_downhill: rng.gen_range(2.6..4.8),
            weave_amp: if kind == BystanderKind::SkiSchool {
                4.2
            } else {
                rng.gen_range(1.5..3.8)
            },
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
            tumble_age: 0.0,
        },
    ));
}

fn spawn_tourist(
    commands: &mut Commands,
    assets: &ResortAssets,
    terrain: &MountainTerrain,
    x: f32,
    d: f32,
    label: &'static str,
    lei: u64,
    rng: &mut StdRng,
) {
    let scene = if rng.gen_bool(0.5) {
        assets.tourist_plum.clone()
    } else {
        assets.tourist_olive.clone()
    };
    let y = terrain.height_at(x, d);
    let yaw = rng.gen_range(0.0..std::f32::consts::TAU);
    commands.spawn((
        SceneRoot(scene),
        Transform::from_xyz(x, y, -d).with_rotation(Quat::from_rotation_y(yaw)),
        WorldEntity { spawn_d: d },
        Bystander {
            kind: BystanderKind::Tourist,
            label,
            lei_value: lei,
            score_value: 180,
            base_x: x,
            d,
            y_offset: 0.0,
            phase: rng.gen_range(0.0..std::f32::consts::TAU),
            speed_downhill: 0.0,
            weave_amp: 0.0,
            tumbled: false,
            vel: Vec3::ZERO,
            ang_vel: Vec3::ZERO,
            tumble_age: 0.0,
        },
    ));
}

fn random_retro_car(assets: &ResortAssets, rng: &mut StdRng) -> (Handle<Scene>, &'static str, u64) {
    match rng.gen_range(0..5) {
        0 => (assets.dacia_cream.clone(), "Dacia 1310", 75_000),
        1 => (assets.dacia_blue.clone(), "Dacia 1310", 75_000),
        2 => (assets.dacia_red.clone(), "Dacia 1310", 85_000),
        3 => (assets.lada_niva.clone(), "Lada Niva 4x4", 120_000),
        _ => (assets.trabant_car.clone(), "Trabant 601", 45_000),
    }
}

fn spawn_scenic_edges(
    commands: &mut Commands,
    assets: &ResortAssets,
    terrain: &MountainTerrain,
    d0: f32,
    len: f32,
    rng: &mut StdRng,
) {
    let steps = (len / 18.0).max(2.0) as i32;
    for i in 0..steps {
        let d = d0 + i as f32 * 18.0 + rng.gen_range(-4.0..4.0);
        let cx = terrain.center_x(d);
        for side in [-1.0_f32, 1.0_f32] {
            let u = side * rng.gen_range(36.0..54.0);
            let x = cx + u;
            let y = terrain.height_at(x, d);
            let tall = rng.gen_bool(0.6);
            spawn_destr(
                commands,
                if tall {
                    assets.spruce_tall.clone()
                } else {
                    assets.spruce_small.clone()
                },
                Vec3::new(x, y, -d),
                rng.gen_range(0.0..std::f32::consts::TAU),
                rng.gen_range(0.9..1.2),
                Destructible {
                    name: if tall {
                        "Carpathian Spruce"
                    } else {
                        "Young Spruce"
                    },
                    category: ItemCategory::Nature,
                    lei_value: 20_000,
                    score_value: 150,
                    required_tier: if tall { 3 } else { 2 },
                    half_extents: Vec3::new(
                        if tall { 1.4 } else { 0.9 },
                        if tall { 5.2 } else { 2.5 },
                        if tall { 1.4 } else { 0.9 },
                    ),
                    material_sfx: SmashSfxKind::Tree,
                    mass_gain: if tall { 0.06 } else { 0.035 },
                    is_finale_palace: false,
                    debris_color: Color::srgb(0.32, 0.22, 0.14),
                    crushed: false,
                },
            );
        }
    }
}

fn rebuild_chunks_overlapping(
    commands: &mut Commands,
    terrain: &MountainTerrain,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
    d_min: f32,
    d_max: f32,
) {
    let c0 = ((d_min - 15.0) / CHUNK_LENGTH).floor() as i32;
    let c1 = ((d_max + 15.0) / CHUNK_LENGTH).ceil() as i32;
    for idx in c0..=c1 {
        if visuals.chunks.contains_key(&idx) {
            refresh_chunk_mesh(commands, terrain, visuals, meshes, idx);
        }
    }
}

fn spawn_segment(
    commands: &mut Commands,
    assets: &ResortAssets,
    terrain: &mut MountainTerrain,
    visuals: &mut TerrainVisuals,
    meshes: &mut Assets<Mesh>,
    director: &mut WorldDirector,
    mode: GameMode,
) {
    let d0 = director.next_d;
    let seg = director.seg_count;
    director.seg_count += 1;
    let d_mod = d0.rem_euclid(TOUR_DISTANCE);
    let cx0 = terrain.center_x(d0);
    let rng = &mut director.rng;

    // Opening Welcome Arch & immediately smashable ski props at d = 46m!
    if seg == 0 {
        let arch_d = d0 + 10.0;
        let acx = terrain.center_x(arch_d);
        let ay = terrain.add_terrace(acx, arch_d, 18.0, 8.0);
        let arch = spawn_destr(
            commands,
            assets.grand_arch.clone(),
            Vec3::new(acx, ay, -arch_d),
            0.0,
            1.0,
            Destructible {
                name: "Piscu Rosu Arch",
                category: ItemCategory::Landmark,
                lei_value: 900_000,
                score_value: 1400,
                required_tier: 4,
                half_extents: Arch::HALF_EXTENTS,
                material_sfx: SmashSfxKind::Concrete,
                mass_gain: 0.25,
                is_finale_palace: false,
                debris_color: Color::srgb(0.65, 0.62, 0.58),
                crushed: false,
            },
        );
        commands.entity(arch).insert(Arch);
        // Immediate Tier-1 buffet right in front of the arch!
        for i in -2..=2 {
            let fx = acx + i as f32 * 5.2;
            let fy = terrain.height_at(fx, arch_d - 6.0);
            spawn_destr(
                commands,
                assets.fence.clone(),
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
                    debris_color: Color::srgb(0.45, 0.28, 0.14),
                    crushed: false,
                },
            );
        }
        // Ski school welcoming line straight down the slope!
        for i in 0..10 {
            let sd = arch_d + 16.0 + i as f32 * 4.5;
            spawn_skier(
                commands,
                assets,
                terrain,
                terrain.center_x(sd) - 4.0 + (i as f32 * 0.5).sin() * 2.0,
                sd,
                BystanderKind::SkiSchool,
                rng,
            );
        }
        for i in -2..=2 {
            spawn_destr(
                commands,
                assets.skirack.clone(),
                Vec3::new(
                    acx + i as f32 * 4.0,
                    terrain.height_at(acx + i as f32 * 4.0, arch_d + 22.0),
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
                    debris_color: Color::srgb(0.5, 0.3, 0.15),
                    crushed: false,
                },
            );
        }
        rebuild_chunks_overlapping(commands, terrain, visuals, meshes, d0, d0 + 80.0);
        spawn_scenic_edges(commands, assets, terrain, d0, 80.0, rng);
        director.next_d += 85.0;
        return;
    }

    // Grand Finale Congress Palace in Zone 4!
    let want_palace = if mode == GameMode::ResortTour {
        d0 >= PALACE_DISTANCE - 40.0 && director.palace_spawned_lap == 0
    } else {
        (PALACE_DISTANCE - 60.0..=PALACE_DISTANCE + 40.0).contains(&d_mod)
    };
    if want_palace {
        director.palace_spawned_lap += 1;
        let pd = d0 + 40.0;
        let pcx = terrain.center_x(pd);
        let py = terrain.add_terrace(pcx, pd, 34.0, 28.0);
        spawn_destr(
            commands,
            assets.palace_finale.clone(),
            Vec3::new(pcx, py, -pd),
            0.0,
            1.0,
            Destructible {
                name: "Palatul Sporturilor '84",
                category: ItemCategory::Landmark,
                lei_value: 25_000_000,
                score_value: 12_000,
                required_tier: 5,
                half_extents: Vec3::new(16.0, 10.0, 12.0),
                material_sfx: SmashSfxKind::Concrete,
                mass_gain: 0.4,
                is_finale_palace: true,
                debris_color: Color::srgb(0.75, 0.72, 0.68),
                crushed: false,
            },
        );
        // Festive plaza crowd & glowing floodlight streetlamps flanking the Palace steps!
        for sx in [-18.0_f32, -10.0, 10.0, 18.0] {
            let lx = pcx + sx;
            let ld = pd - 20.0;
            commands.spawn((
                SceneRoot(assets.lamp.clone()),
                Transform::from_xyz(lx, terrain.height_at(lx, ld), -ld),
                WorldEntity { spawn_d: ld },
            ));
            commands.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.78, 0.42),
                    intensity: 450_000.0,
                    range: 36.0,
                    ..default()
                },
                Transform::from_xyz(lx, terrain.height_at(lx, ld) + 6.0, -ld),
                WorldEntity { spawn_d: ld },
            ));
        }
        for _ in 0..24 {
            let tx = pcx + rng.gen_range(-20.0..20.0);
            let td = pd - rng.gen_range(16.0..34.0);
            spawn_tourist(
                commands,
                assets,
                terrain,
                tx,
                td,
                "Congress Delegate",
                120_000,
                rng,
            );
        }
        rebuild_chunks_overlapping(commands, terrain, visuals, meshes, d0, d0 + 130.0);
        spawn_scenic_edges(commands, assets, terrain, d0, 130.0, rng);
        director.next_d += 140.0;
        return;
    }

    // Zone-themed Pure Destruction Buffet segments!
    let len = if d_mod < ZONE_1_END {
        match seg % 4 {
            1 => {
                // Mici & Vin Fiert Plaza
                let py = terrain.add_terrace(cx0, d0 + 36.0, 26.0, 24.0);
                for kx in [-12.0_f32, 0.0, 12.0] {
                    spawn_destr(
                        commands,
                        assets.kiosk_mici.clone(),
                        Vec3::new(cx0 + kx, py, -(d0 + 36.0)),
                        rng.gen_range(-0.18..0.18),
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
                            debris_color: Color::srgb(0.65, 0.25, 0.18),
                            crushed: false,
                        },
                    );
                }
                for bx in [-16.0_f32, -6.0, 6.0, 16.0] {
                    spawn_destr(
                        commands,
                        assets.bench.clone(),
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
                            debris_color: Color::srgb(0.42, 0.28, 0.15),
                            crushed: false,
                        },
                    );
                }
                for _ in 0..14 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-19.0..19.0),
                        d0 + rng.gen_range(16.0..50.0),
                        "Mici Queue Guest",
                        35_000,
                        rng,
                    );
                }
                spawn_destr(
                    commands,
                    assets.billboard.clone(),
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
                        debris_color: Color::srgb(0.85, 0.80, 0.68),
                        crushed: false,
                    },
                );
                88.0
            }
            2 => {
                // Jump Ramp aimed straight at Vintage Gondola Line!
                let ramp_x = cx0 + rng.gen_range(-8.0..8.0);
                let ramp_y = terrain.add_ramp(ramp_x, d0 + 10.0, 12.4, 4.2, 3.65);
                commands.spawn((
                    SceneRoot(assets.ramp.clone()),
                    Transform::from_xyz(ramp_x, ramp_y, -(d0 + 16.2)),
                    WorldEntity { spawn_d: d0 + 16.2 },
                ));
                let line_d = d0 + 38.0;
                let line_cx = terrain.center_x(line_d);
                for sx in [-28.0_f32, 28.0] {
                    let ty = terrain.height_at(line_cx + sx, line_d);
                    spawn_destr(
                        commands,
                        assets.gondola_tower.clone(),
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
                            debris_color: Color::srgb(0.45, 0.48, 0.52),
                            crushed: false,
                        },
                    );
                }
                let cab_y = terrain.height_at(line_cx, line_d) + 3.8;
                for i in 0..3 {
                    let u = (i as f32 - 1.0) * 16.0;
                    commands.spawn((
                        SceneRoot(assets.gondola_cabin.clone()),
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
                            debris_color: Color::srgb(0.75, 0.14, 0.14),
                            crushed: false,
                        },
                    ));
                }
                for i in 0..10 {
                    let sd = d0 + 52.0 + i as f32 * 4.0;
                    spawn_skier(
                        commands,
                        assets,
                        terrain,
                        terrain.center_x(sd) + rng.gen_range(-18.0..18.0),
                        sd,
                        BystanderKind::Skier,
                        rng,
                    );
                }
                96.0
            }
            _ => {
                // Festive Ski-School Snake + Small Spruce Slalom + Benches
                let lead_u = rng.gen_range(-10.0..10.0);
                for i in 0..11 {
                    let sd = d0 + 12.0 + i as f32 * 4.8;
                    spawn_skier(
                        commands,
                        assets,
                        terrain,
                        terrain.center_x(sd) + lead_u,
                        sd,
                        BystanderKind::SkiSchool,
                        rng,
                    );
                }
                for i in 0..5 {
                    let fx = cx0 + (i as f32 - 2.0) * 8.5;
                    let fd = d0 + 28.0 + (i % 2) as f32 * 18.0;
                    spawn_destr(
                        commands,
                        assets.fence.clone(),
                        Vec3::new(fx, terrain.height_at(fx, fd), -fd),
                        rng.gen_range(-0.15..0.15),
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
                            debris_color: Color::srgb(0.42, 0.27, 0.14),
                            crushed: false,
                        },
                    );
                }
                for i in 0..4 {
                    let sd = d0 + 22.0 + i as f32 * 15.0;
                    let su = if i % 2 == 0 { -16.0 } else { 16.0 };
                    spawn_destr(
                        commands,
                        assets.spruce_small.clone(),
                        Vec3::new(
                            terrain.center_x(sd) + su,
                            terrain.height_at(terrain.center_x(sd) + su, sd),
                            -sd,
                        ),
                        rng.gen_range(0.0..std::f32::consts::TAU),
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
                            debris_color: Color::srgb(0.18, 0.32, 0.18),
                            crushed: false,
                        },
                    );
                }
                82.0
            }
        }
    } else if d_mod < ZONE_2_END {
        match seg % 3 {
            0 => {
                // 1980s Eastern-Bloc Resort Parking Lot (Dacias, Trabants, Ladas!)
                let py = terrain.add_terrace(cx0, d0 + 40.0, 28.0, 28.0);
                for row in 0..3 {
                    let rd = d0 + 22.0 + row as f32 * 16.0;
                    for col in -2..=2 {
                        if col == 0 && row == 1 {
                            continue;
                        }
                        let rx = cx0 + col as f32 * 7.2;
                        let (scene, label, lei) = random_retro_car(assets, rng);
                        spawn_destr(
                            commands,
                            scene,
                            Vec3::new(rx, py, -rd),
                            rng.gen_range(-0.12..0.12) + if col < 0 { 0.3 } else { -0.3 },
                            1.0,
                            Destructible {
                                name: label,
                                category: ItemCategory::Vehicle,
                                lei_value: lei,
                                score_value: 340,
                                required_tier: 2,
                                half_extents: Vec3::new(0.95, 0.85, 2.15),
                                material_sfx: SmashSfxKind::Car,
                                mass_gain: 0.095,
                                is_finale_palace: false,
                                debris_color: Color::srgb(0.75, 0.2, 0.16),
                                crushed: false,
                            },
                        );
                    }
                }
                for _ in 0..10 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-20.0..20.0),
                        d0 + rng.gen_range(16.0..60.0),
                        "Car Owner",
                        45_000,
                        rng,
                    );
                }
                92.0
            }
            1 => {
                // Timber Cabana Village Street + Streetlamps
                let py = terrain.add_terrace(cx0, d0 + 42.0, 32.0, 28.0);
                for side in [-1.0_f32, 1.0] {
                    spawn_destr(
                        commands,
                        assets.cabana_lodge.clone(),
                        Vec3::new(cx0 + side * 15.0, py, -(d0 + 42.0)),
                        side * -0.25,
                        1.0,
                        Destructible {
                            name: "Timber Cabana",
                            category: ItemCategory::Building,
                            lei_value: 1_250_000,
                            score_value: 1150,
                            required_tier: 3,
                            half_extents: Vec3::new(5.2, 4.2, 4.8),
                            material_sfx: SmashSfxKind::Wood,
                            mass_gain: 0.22,
                            is_finale_palace: false,
                            debris_color: Color::srgb(0.45, 0.28, 0.14),
                            crushed: false,
                        },
                    );
                    let lx = cx0 + side * 8.5;
                    let ld = d0 + 28.0;
                    spawn_destr(
                        commands,
                        assets.lamp.clone(),
                        Vec3::new(lx, py, -ld),
                        0.0,
                        1.0,
                        Destructible {
                            name: "Resort Streetlamp",
                            category: ItemCategory::Prop,
                            lei_value: 45_000,
                            score_value: 160,
                            required_tier: 2,
                            half_extents: Vec3::new(0.4, 2.8, 0.4),
                            material_sfx: SmashSfxKind::Glass,
                            mass_gain: 0.04,
                            is_finale_palace: false,
                            debris_color: Color::srgb(0.95, 0.80, 0.35),
                            crushed: false,
                        },
                    );
                }
                for _ in 0..14 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-12.0..12.0),
                        d0 + rng.gen_range(18.0..60.0),
                        "Cabana Guest",
                        55_000,
                        rng,
                    );
                }
                98.0
            }
            _ => {
                // Thermal Hot-Tub Terrace & Brass-Band Gazebo
                let py = terrain.add_terrace(cx0, d0 + 38.0, 26.0, 24.0);
                spawn_destr(
                    commands,
                    assets.gazebo.clone(),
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
                        debris_color: Color::srgb(0.68, 0.14, 0.14),
                        crushed: false,
                    },
                );
                spawn_destr(
                    commands,
                    assets.hottub.clone(),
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
                        debris_color: Color::srgb(0.22, 0.72, 0.78),
                        crushed: false,
                    },
                );
                for _ in 0..16 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-18.0..18.0),
                        d0 + rng.gen_range(20.0..54.0),
                        "Festival Dancer",
                        65_000,
                        rng,
                    );
                }
                92.0
            }
        }
    } else if d_mod < ZONE_3_END {
        match seg % 3 {
            0 => {
                // Brutalist Hotel Carpati Strip (emissive warm windows + glowing lamps!)
                let py = terrain.add_terrace(cx0, d0 + 48.0, 36.0, 30.0);
                for side in [-1.0_f32, 1.0] {
                    spawn_destr(
                        commands,
                        assets.hotel_panelak.clone(),
                        Vec3::new(cx0 + side * 19.0, py, -(d0 + 48.0)),
                        side * -0.10,
                        1.0,
                        Destructible {
                            name: "Hotel Carpati Wing",
                            category: ItemCategory::Building,
                            lei_value: 3_800_000,
                            score_value: 2400,
                            required_tier: 4,
                            half_extents: Vec3::new(8.8, 8.2, 5.8),
                            material_sfx: SmashSfxKind::Concrete,
                            mass_gain: 0.30,
                            is_finale_palace: false,
                            debris_color: Color::srgb(0.58, 0.56, 0.52),
                            crushed: false,
                        },
                    );
                }
                // Warm streetlamp glow down the hotel boulevard
                for ld in [d0 + 20.0, d0 + 46.0] {
                    for side in [-1.0_f32, 1.0] {
                        let lx = cx0 + side * 8.5;
                        spawn_destr(
                            commands,
                            assets.lamp.clone(),
                            Vec3::new(lx, py, -ld),
                            0.0,
                            1.0,
                            Destructible {
                                name: "Boulevard Lamp",
                                category: ItemCategory::Prop,
                                lei_value: 45_000,
                                score_value: 160,
                                required_tier: 2,
                                half_extents: Vec3::new(0.4, 2.8, 0.4),
                                material_sfx: SmashSfxKind::Glass,
                                mass_gain: 0.04,
                                is_finale_palace: false,
                                debris_color: Color::srgb(0.95, 0.80, 0.35),
                                crushed: false,
                            },
                        );
                        commands.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.72, 0.32),
                                intensity: 280_000.0,
                                range: 26.0,
                                ..default()
                            },
                            Transform::from_xyz(lx, py + 5.8, -ld),
                            WorldEntity { spawn_d: ld },
                        ));
                    }
                }
                // Cars parked along the center
                for col in [-4.5_f32, 4.5] {
                    let (scene, label, lei) = random_retro_car(assets, rng);
                    spawn_destr(
                        commands,
                        scene,
                        Vec3::new(cx0 + col, py, -(d0 + 30.0)),
                        0.0,
                        1.0,
                        Destructible {
                            name: label,
                            category: ItemCategory::Vehicle,
                            lei_value: lei,
                            score_value: 340,
                            required_tier: 2,
                            half_extents: Vec3::new(0.95, 0.85, 2.15),
                            material_sfx: SmashSfxKind::Car,
                            mass_gain: 0.095,
                            is_finale_palace: false,
                            debris_color: Color::srgb(0.75, 0.2, 0.16),
                            crushed: false,
                        },
                    );
                }
                for _ in 0..16 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-11.0..11.0),
                        d0 + rng.gen_range(16.0..66.0),
                        "Hotel Tourist",
                        75_000,
                        rng,
                    );
                }
                114.0
            }
            1 => {
                // Ikarus-260 Ski Bus Depot & Snow-Tractor Yard!
                let py = terrain.add_terrace(cx0, d0 + 44.0, 32.0, 28.0);
                for bx in [-14.0_f32, 0.0, 14.0] {
                    spawn_destr(
                        commands,
                        assets.ikarus_bus.clone(),
                        Vec3::new(cx0 + bx, py, -(d0 + 44.0)),
                        rng.gen_range(-0.15..0.15),
                        1.0,
                        Destructible {
                            name: "Ikarus-260 Ski Bus",
                            category: ItemCategory::Vehicle,
                            lei_value: 850_000,
                            score_value: 950,
                            required_tier: 3,
                            half_extents: Vec3::new(1.35, 1.65, 5.5),
                            material_sfx: SmashSfxKind::Car,
                            mass_gain: 0.22,
                            is_finale_palace: false,
                            debris_color: Color::srgb(0.84, 0.58, 0.14),
                            crushed: false,
                        },
                    );
                }
                for tx in [-10.0_f32, 10.0] {
                    spawn_destr(
                        commands,
                        assets.tractor_plow.clone(),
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
                            debris_color: Color::srgb(0.82, 0.25, 0.09),
                            crushed: false,
                        },
                    );
                }
                for _ in 0..14 {
                    spawn_tourist(
                        commands,
                        assets,
                        terrain,
                        cx0 + rng.gen_range(-18.0..18.0),
                        d0 + rng.gen_range(16.0..60.0),
                        "Bus Commuter",
                        60_000,
                        rng,
                    );
                }
                104.0
            }
            _ => {
                // Grand Slalom Jump Plaza + Cabana Row + Crowds
                let rx = cx0 + rng.gen_range(-10.0..10.0);
                let ry = terrain.add_ramp(rx, d0 + 12.0, 12.4, 4.2, 3.65);
                commands.spawn((
                    SceneRoot(assets.ramp.clone()),
                    Transform::from_xyz(rx, ry, -(d0 + 18.2)),
                    WorldEntity { spawn_d: d0 + 18.2 },
                ));
                let py = terrain.add_terrace(cx0, d0 + 50.0, 28.0, 22.0);
                spawn_destr(
                    commands,
                    assets.cabana_lodge.clone(),
                    Vec3::new(cx0 - 14.0, py, -(d0 + 50.0)),
                    0.2,
                    1.0,
                    Destructible {
                        name: "Sanatorium Lodge",
                        category: ItemCategory::Building,
                        lei_value: 1_250_000,
                        score_value: 1150,
                        required_tier: 3,
                        half_extents: Vec3::new(5.2, 4.2, 4.8),
                        material_sfx: SmashSfxKind::Wood,
                        mass_gain: 0.22,
                        is_finale_palace: false,
                        debris_color: Color::srgb(0.45, 0.28, 0.14),
                        crushed: false,
                    },
                );
                for i in 0..12 {
                    let sd = d0 + 36.0 + i as f32 * 3.5;
                    spawn_skier(
                        commands,
                        assets,
                        terrain,
                        terrain.center_x(sd) + rng.gen_range(-16.0..16.0),
                        sd,
                        BystanderKind::Skier,
                        rng,
                    );
                }
                98.0
            }
        }
    } else {
        // Zone 4: Piata Congresului Ceremonial Parade Approach!
        let py = terrain.add_terrace(cx0, d0 + 40.0, 34.0, 28.0);
        if seg.is_multiple_of(2) {
            let arch = spawn_destr(
                commands,
                assets.grand_arch.clone(),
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
                    debris_color: Color::srgb(0.65, 0.62, 0.58),
                    crushed: false,
                },
            );
            commands.entity(arch).insert(Arch);
            for sx in [-20.0_f32, 20.0] {
                spawn_destr(
                    commands,
                    assets.billboard_congres.clone(),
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
                        debris_color: Color::srgb(0.75, 0.14, 0.14),
                        crushed: false,
                    },
                );
            }
        } else {
            for bx in [-12.0_f32, 12.0] {
                spawn_destr(
                    commands,
                    assets.ikarus_bus.clone(),
                    Vec3::new(cx0 + bx, py, -(d0 + 40.0)),
                    0.0,
                    1.0,
                    Destructible {
                        name: "VIP Parade Bus",
                        category: ItemCategory::Vehicle,
                        lei_value: 1_050_000,
                        score_value: 1150,
                        required_tier: 3,
                        half_extents: Vec3::new(1.35, 1.65, 5.5),
                        material_sfx: SmashSfxKind::Car,
                        mass_gain: 0.22,
                        is_finale_palace: false,
                        debris_color: Color::srgb(0.84, 0.58, 0.14),
                        crushed: false,
                    },
                );
            }
            spawn_destr(
                commands,
                assets.gazebo.clone(),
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
                    debris_color: Color::srgb(0.68, 0.14, 0.14),
                    crushed: false,
                },
            );
        }
        for _ in 0..20 {
            spawn_tourist(
                commands,
                assets,
                terrain,
                cx0 + rng.gen_range(-20.0..20.0),
                d0 + rng.gen_range(16.0..60.0),
                "Parade Spectator",
                95_000,
                rng,
            );
        }
        98.0
    };

    rebuild_chunks_overlapping(commands, terrain, visuals, meshes, d0, d0 + len);
    spawn_scenic_edges(commands, assets, terrain, d0, len, rng);
    director.next_d += len;
}

pub fn stream_world_segments(
    mut commands: Commands,
    state: Res<State<AppState>>,
    session: Res<GameSession>,
    assets: Res<ResortAssets>,
    mut terrain: ResMut<MountainTerrain>,
    mut visuals: ResMut<TerrainVisuals>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut director: ResMut<WorldDirector>,
    ball_q: Query<&Snowball>,
    world_q: Query<(Entity, &WorldEntity, &Transform)>,
) {
    if !matches!(
        *state.get(),
        AppState::Menu | AppState::Playing | AppState::FinaleClimax
    ) {
        return;
    }
    let player_d = ball_q.get_single().map(|b| b.d).unwrap_or(0.0);
    while director.next_d < player_d + SPAWN_AHEAD {
        spawn_segment(
            &mut commands,
            &assets,
            &mut terrain,
            &mut visuals,
            &mut meshes,
            &mut director,
            session.mode,
        );
    }

    let cutoff = player_d - DESPAWN_BEHIND;
    for (ent, we, tf) in &world_q {
        // Skiers move downhill, so a passed spawn point does not mean a passed skier.
        if we.spawn_d.max(-tf.translation.z) < cutoff {
            commands.entity(ent).despawn_recursive();
        }
    }
    terrain.prune_behind(cutoff);
}

pub fn clear_world_entities(commands: &mut Commands, world_q: &Query<Entity, With<WorldEntity>>) {
    for ent in world_q {
        commands.entity(ent).despawn_recursive();
    }
}
