//! In-game status, the Crush-O-Meter, and damage popups.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{
    format::{fmt_commas, fmt_lei, fmt_time},
    popups::PopupContainer,
    set_display, set_text,
    type_face::{SMALL, slab, slogan, text},
    widgets::{band, notice, spawn_meter, spawn_music_toast},
};
use crate::audio::AudioSettings;
use crate::ui::{COL_BLUE, COL_INK, COL_PAPER, COL_PAPER_SHADE, COL_RED, COL_YELLOW};
use doom_resort::config::{
    AVALANCHE_RECHARGE_M, AVALANCHE_RECOVERY_M, AVALANCHE_SECS, COMBO_TIMEOUT, CRUSH_TIERS,
    CrushTierSpec, RAM_MAX_STAMINA, base_crush_tier,
};
use doom_resort::content::MapBook;
use doom_resort::snowball::Snowball;
use doom_resort::state::{AppState, GameMode, GameSession, RunStats};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
enum HudLabel {
    Score,
    Combo,
    Lei,
    Guests,
    Status(PlayStatus),
}

enum PlayStatus {
    Zone,
    Diameter,
    Boost,
    AvalanchePhase,
    Avalanche,
    Speed,
    Music,
}

#[derive(Component)]
enum HudBar {
    Combo,
    Zone,
    Diameter,
    Ram,
    Avalanche,
}

/// The ink in the box of one tier. Its height shows the state without color.
#[derive(Component)]
pub(crate) struct TierBox {
    spec: &'static CrushTierSpec,
    state: TierState,
}

/// The foot band of the crush meter. It shows only while there is a badge.
#[derive(Component)]
struct BoostBand;

#[derive(Clone, Copy, Debug, PartialEq)]
enum TierState {
    Locked,
    Temporary,
    Reached,
}

impl TierState {
    fn new(tier: u8, ball: &Snowball) -> Self {
        if tier <= base_crush_tier(ball.radius) {
            Self::Reached
        } else if tier <= ball.effective_tier() {
            Self::Temporary
        } else {
            Self::Locked
        }
    }

    /// Empty, half full, or full.
    fn fill(self) -> Val {
        Val::Percent(match self {
            Self::Locked => 0.0,
            Self::Temporary => 50.0,
            Self::Reached => 100.0,
        })
    }
}

#[derive(Component)]
pub struct FinishBanner;

pub fn show_finish(mut commands: Commands, stats: Res<RunStats>, session: Res<GameSession>) {
    let route = session.mode.route();
    commands
        .spawn((
            FinishBanner,
            GlobalZIndex(8),
            Node {
                width: Val::Percent(100.0),
                top: Val::Percent(8.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((
                notice(Node {
                    align_items: AlignItems::Center,
                    ..default()
                }),
                Transform::from_rotation(Quat::from_rotation_z(-0.035)),
            ))
            .with_children(|ticket| {
                ticket.spawn(band(COL_RED, Node::default())).with_child((
                    Text::new("PRIMĂRIA DEMOLATĂ!"),
                    slab(36.0),
                    TextColor(COL_PAPER),
                ));
                ticket.spawn((
                    Text::new(format!(
                        "{}    /    {} m    /    {}",
                        route.name.to_uppercase(),
                        fmt_commas(stats.distance_m as u64),
                        fmt_time(stats.elapsed_secs)
                    )),
                    slogan(25.0),
                    TextColor(COL_INK),
                    Node {
                        margin: UiRect::vertical(Val::Px(5.0)),
                        ..default()
                    },
                ));
            });
        });
}

pub fn hide_finish(mut commands: Commands, banner: Query<Entity, With<FinishBanner>>) {
    for entity in &banner {
        commands.entity(entity).despawn_recursive();
    }
}

pub fn spawn_hud_ui(mut commands: Commands) {
    commands
        .spawn((
            Node {
                display: Display::None,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(5),
            HudRoot,
        ))
        .with_children(|root| {
            spawn_score(root);
            spawn_zone_and_notices(root);
            spawn_crush_meter(root);
            spawn_speed_panel(root);
        });
}

fn padded(row_gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
        row_gap: Val::Px(row_gap),
        ..default()
    }
}

fn spawn_score(root: &mut ChildBuilder) {
    root.spawn(notice(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(20.0),
        top: Val::Px(16.0),
        min_width: Val::Px(232.0),
        ..default()
    }))
    .with_children(|plate| {
        plate.spawn(padded(0.0)).with_children(|body| {
            body.spawn((
                Text::new("0"),
                slogan(56.0),
                TextColor(COL_RED),
                HudLabel::Score,
            ));
            body.spawn((
                Text::new("0 LEI"),
                slogan(26.0),
                TextColor(COL_INK),
                HudLabel::Lei,
            ));
            body.spawn((
                Text::new("0 guests tumbled"),
                text(SMALL),
                TextColor(COL_INK),
                HudLabel::Guests,
            ));
        });
        plate
            .spawn(band(
                COL_INK,
                Node {
                    column_gap: Val::Px(12.0),
                    ..default()
                },
            ))
            .with_children(|foot| {
                foot.spawn((
                    Text::new("×1.0"),
                    slogan(26.0),
                    TextColor(COL_YELLOW),
                    HudLabel::Combo,
                ));
                spawn_meter(foot, Val::Px(120.0), 8.0, COL_RED, HudBar::Combo);
            });
    });
}

fn spawn_zone_and_notices(root: &mut ChildBuilder) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(25.0),
        right: Val::Percent(25.0),
        top: Val::Px(16.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(6.0),
        ..default()
    })
    .with_children(|column| {
        column
            .spawn(notice(Node {
                min_width: Val::Px(300.0),
                ..default()
            }))
            .with_children(|plate| {
                plate
                    .spawn(band(
                        COL_BLUE,
                        Node {
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_child((
                        Text::default(),
                        slogan(23.0),
                        TextColor(COL_PAPER),
                        HudLabel::Status(PlayStatus::Zone),
                    ));
                spawn_meter(plate, Val::Percent(100.0), 8.0, COL_RED, HudBar::Zone);
            });

        spawn_music_toast(column);

        column.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                margin: UiRect::top(Val::Px(14.0)),
                ..default()
            },
            PopupContainer,
        ));
    });
}

fn spawn_crush_meter(root: &mut ChildBuilder) {
    root.spawn(notice(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(20.0),
        top: Val::Percent(22.0),
        ..default()
    }))
    .with_children(|plate| {
        plate.spawn(band(COL_INK, Node::default())).with_child((
            Text::new("CRUSH-O-METER"),
            slogan(22.0),
            TextColor(COL_PAPER),
        ));
        plate
            .spawn(Node {
                column_gap: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                ..default()
            })
            .with_children(|body| {
                body.spawn((
                    Node {
                        width: Val::Px(14.0),
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    },
                    BackgroundColor(COL_PAPER_SHADE),
                ))
                .with_child((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(10.0),
                        ..default()
                    },
                    BackgroundColor(COL_RED),
                    HudBar::Diameter,
                ));
                body.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|list| {
                    list.spawn((
                        Text::new("2.0 m"),
                        slogan(38.0),
                        TextColor(COL_INK),
                        HudLabel::Status(PlayStatus::Diameter),
                    ));
                    for spec in CRUSH_TIERS.iter().rev() {
                        spawn_tier(list, spec);
                    }
                });
            });
        // The band is the last item in the plate, so nothing moves when it appears.
        plate
            .spawn((
                band(
                    COL_INK,
                    Node {
                        display: Display::None,
                        ..default()
                    },
                ),
                BoostBand,
            ))
            .with_child((
                Text::new(""),
                slogan(20.0),
                TextColor(COL_YELLOW),
                HudLabel::Status(PlayStatus::Boost),
            ));
    });
}

fn spawn_tier(list: &mut ChildBuilder, spec: &'static CrushTierSpec) {
    list.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Node {
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                border: UiRect::all(Val::Px(2.0)),
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            BorderColor(COL_INK),
        ))
        .with_child((
            Node {
                width: Val::Percent(100.0),
                height: TierState::Locked.fill(),
                ..default()
            },
            BackgroundColor(COL_RED),
            TierBox {
                spec,
                state: TierState::Locked,
            },
        ));
        row.spawn((
            Text::new(format!("{}. {}", spec.tier, spec.label)),
            text(SMALL),
            TextColor(COL_INK),
        ));
    });
}

fn spawn_speed_panel(root: &mut ChildBuilder) {
    root.spawn(notice(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(20.0),
        bottom: Val::Px(18.0),
        min_width: Val::Px(232.0),
        ..default()
    }))
    .with_children(|plate| {
        plate.spawn(padded(2.0)).with_children(|body| {
            body.spawn((
                Text::new("14 m/s"),
                slogan(34.0),
                TextColor(COL_INK),
                HudLabel::Status(PlayStatus::Speed),
            ));
            body.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|ram| {
                ram.spawn((Text::new("Ram"), text(SMALL), TextColor(COL_INK)));
                spawn_meter(ram, Val::Px(158.0), 10.0, COL_RED, HudBar::Ram);
            });
            body.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Avalanche"),
                    text(SMALL),
                    TextColor(COL_INK),
                    HudLabel::Status(PlayStatus::AvalanchePhase),
                ));
                row.spawn((
                    Text::default(),
                    slogan(19.0),
                    TextColor(COL_BLUE),
                    HudLabel::Status(PlayStatus::Avalanche),
                ));
            });
            spawn_meter(body, Val::Percent(100.0), 8.0, COL_BLUE, HudBar::Avalanche);
        });
        plate.spawn(band(COL_INK, Node::default())).with_child((
            Text::new("Resort Soundtrack [M]"),
            text(SMALL),
            TextColor(COL_PAPER),
            HudLabel::Status(PlayStatus::Music),
        ));
    });
}

type TierFilter = (Without<HudRoot>, Without<HudBar>);
type BoostBandFilter = (
    With<BoostBand>,
    Without<HudRoot>,
    Without<HudBar>,
    Without<TierBox>,
);

#[derive(SystemParam)]
pub struct Hud<'w, 's> {
    maps: Res<'w, MapBook>,
    root: Query<'w, 's, &'static mut Node, With<HudRoot>>,
    bars: Query<'w, 's, (&'static HudBar, &'static mut Node), Without<HudRoot>>,
    labels: Query<'w, 's, (&'static HudLabel, &'static mut Text)>,
    tiers: Query<'w, 's, (&'static mut TierBox, &'static mut Node), TierFilter>,
    boost_band: Query<'w, 's, &'static mut Node, BoostBandFilter>,
}

/// Only the rounded numbers and badges can change the visible text.
#[derive(PartialEq)]
pub struct Readout {
    score: u64,
    combo: u32,
    lei: u64,
    guests: u32,
    zone: usize,
    mode: GameMode,
    diameter_tenths: i32,
    boost: &'static str,
    avalanche: AvalancheStatus,
    speed: i32,
}

#[derive(PartialEq)]
enum AvalancheStatus {
    Ready,
    Active(u8),
    Recovering(u16),
    Charging(u16),
}

impl AvalancheStatus {
    fn new(ball: &Snowball) -> Self {
        if let Some(wave) = ball.avalanche() {
            Self::Active((wave.remaining() * 10.0).ceil() as u8)
        } else if let Some(distance) = ball.recovery_metres() {
            Self::Recovering(distance.ceil() as u16)
        } else if ball.avalanche_ready() {
            Self::Ready
        } else {
            Self::Charging(ball.recharge_metres().ceil() as u16)
        }
    }

    fn fraction(ball: &Snowball) -> f32 {
        if let Some(wave) = ball.avalanche() {
            wave.remaining() / AVALANCHE_SECS
        } else if let Some(metres) = ball.recovery_metres() {
            1.0 - metres / AVALANCHE_RECOVERY_M
        } else {
            1.0 - ball.recharge_metres() / AVALANCHE_RECHARGE_M
        }
    }

    fn phase(&self) -> &'static str {
        match self {
            Self::Recovering(_) => "Ball recovery",
            Self::Charging(_) => "Recharge",
            _ => "Avalanche",
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Ready => "READY  [E] / X".into(),
            Self::Active(tenths) => format!("{:.1} s", f32::from(*tenths) / 10.0),
            Self::Recovering(metres) | Self::Charging(metres) => format!("{metres} m"),
        }
    }
}

impl Readout {
    fn zone_label(&self, maps: &MapBook) -> String {
        let zones = maps.zones(self.mode);
        let zone = &zones[self.zone];
        let name = super::type_face::fit_label(&zone.name, 26);
        format!(
            "{}   {}/{}   {}",
            self.mode.route().name.to_uppercase(),
            self.zone + 1,
            zones.len(),
            name
        )
    }

    fn guests_label(&self) -> String {
        let noun = if self.guests == 1 { "guest" } else { "guests" };
        format!("{} {noun} tumbled", self.guests)
    }

    fn music_label(audio: &AudioSettings) -> String {
        if audio.music_enabled {
            format!("{} [M]", audio.source_label)
        } else {
            "Music off".into()
        }
    }

    fn new(stats: &RunStats, session: &GameSession, ball: &Snowball) -> Self {
        Self {
            score: stats.score,
            combo: stats.combo,
            lei: stats.total_lei,
            guests: stats.bystanders_tumbled,
            zone: session.mode.zone_index(ball.d),
            mode: session.mode,
            diameter_tenths: (ball.radius * 20.0).round_ties_even() as i32,
            boost: boost_badge(ball),
            avalanche: AvalancheStatus::new(ball),
            speed: ball.speed.round_ties_even() as i32,
        }
    }
}

pub fn update_hud(
    state: Res<State<AppState>>,
    session: Res<GameSession>,
    stats: Res<RunStats>,
    audio: Res<AudioSettings>,
    ball: Single<&Snowball>,
    mut hud: Hud,
    mut last: Local<Option<Readout>>,
) {
    let show = *state.get() == AppState::Playing;
    if let Ok(mut n) = hud.root.get_single_mut() {
        set_display(&mut n, if show { Display::Flex } else { Display::None });
    }
    if !show {
        *last = None;
        return;
    }
    let current = Readout::new(&stats, &session, &ball);
    if last.as_ref() != Some(&current) || audio.is_changed() {
        hud.display_stats(&stats, &current, &audio);
        *last = Some(current);
    }
    hud.display_bars(&stats, &ball, session.mode);
    hud.display_tiers(&ball);
}

impl Hud<'_, '_> {
    fn display_stats(&mut self, stats: &RunStats, values: &Readout, audio: &AudioSettings) {
        for (label, mut text) in &mut self.labels {
            let value = match label {
                HudLabel::Score => fmt_commas(values.score),
                HudLabel::Combo => format!("×{:.1}", stats.multiplier()),
                HudLabel::Lei => fmt_lei(values.lei),
                HudLabel::Guests => values.guests_label(),
                HudLabel::Status(status) => status.text(values, audio, &self.maps),
            };
            set_text(&mut text, &value);
        }
        for mut band in &mut self.boost_band {
            let display = if values.boost.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
            set_display(&mut band, display);
        }
    }

    fn display_bars(&mut self, stats: &RunStats, ball: &Snowball, mode: GameMode) {
        for (bar, mut node) in &mut self.bars {
            let fill = bar.fill(stats, ball, mode);
            if matches!(bar, HudBar::Diameter) {
                if node.height != fill {
                    node.height = fill;
                }
            } else if node.width != fill {
                node.width = fill;
            }
        }
    }

    fn display_tiers(&mut self, ball: &Snowball) {
        for (mut tier, mut node) in &mut self.tiers {
            let state = TierState::new(tier.spec.tier, ball);
            if tier.state != state {
                tier.state = state;
                node.height = state.fill();
            }
        }
    }
}

impl HudBar {
    fn fill(&self, stats: &RunStats, ball: &Snowball, mode: GameMode) -> Val {
        let fraction = match self {
            Self::Combo => stats.combo_timer / COMBO_TIMEOUT,
            Self::Zone => mode.progress(ball.d),
            Self::Diameter => ((ball.radius - 0.9) / (5.6 - 0.9)).max(0.05),
            Self::Ram => ball.ram_stamina / RAM_MAX_STAMINA,
            Self::Avalanche => AvalancheStatus::fraction(ball),
        };
        Val::Percent((fraction * 100.0).clamp(0.0, 100.0))
    }
}

impl PlayStatus {
    fn text(&self, values: &Readout, audio: &AudioSettings, maps: &MapBook) -> String {
        match self {
            Self::Zone => values.zone_label(maps),
            Self::Diameter => format!("{:.1} m", values.diameter_tenths as f32 * 0.1),
            Self::Boost => values.boost.to_string(),
            Self::AvalanchePhase => values.avalanche.phase().into(),
            Self::Avalanche => values.avalanche.label(),
            Self::Speed => format!("{} m/s", values.speed),
            Self::Music => Readout::music_label(audio),
        }
    }
}

fn boost_badge(ball: &Snowball) -> &'static str {
    if ball.avalanche().is_some() {
        "AVALANCHE: ALL TIERS"
    } else if ball.ramming {
        "RAM: +1 TIER"
    } else if ball.scooping {
        "SCOOP-DRIFT: WIDE"
    } else {
        ""
    }
}

#[cfg(test)]
#[test]
fn hud_updates_the_score_zone_and_stamina_independently() {
    let mut app = App::new();
    app.init_resource::<AudioSettings>()
        .insert_resource(State::new(AppState::Playing))
        .insert_resource(Time::<()>::default())
        .insert_resource(GameSession {
            mode: GameMode::Extended,
            ..default()
        })
        .insert_resource(RunStats {
            score: 1234,
            ..default()
        })
        .init_resource::<MapBook>()
        .add_systems(Startup, spawn_hud_ui)
        .add_systems(Update, update_hud);
    let mut ball = Snowball::default();
    ball.d = GameMode::Extended.distance() * 0.5;
    ball.ram_stamina = RAM_MAX_STAMINA * 0.25;
    app.world_mut().spawn(ball);
    app.update();

    let world = app.world_mut();
    let mut labels = world.query::<&Text>();
    assert!(labels.iter(world).any(|text| text.0 == "1,234"));
    assert!(
        labels
            .iter(world)
            .any(|text| text.0 == "EXTENDED   3/5   BULEVARDUL CRĂPAȚI")
    );
    let mut bars = world.query::<(&HudBar, &Node)>();
    assert!(
        bars.iter(world)
            .any(|(bar, node)| matches!(bar, HudBar::Zone) && node.width == Val::Percent(50.0))
    );
    assert!(
        bars.iter(world)
            .any(|(bar, node)| matches!(bar, HudBar::Ram) && node.width == Val::Percent(25.0))
    );
}

#[cfg(test)]
#[test]
fn tier_boxes_show_reached_ram_and_locked_tiers_without_color() {
    let mut app = App::new();
    app.init_resource::<AudioSettings>()
        .init_resource::<RunStats>()
        .init_resource::<GameSession>()
        .insert_resource(State::new(AppState::Playing))
        .init_resource::<MapBook>()
        .add_systems(Startup, spawn_hud_ui)
        .add_systems(Update, update_hud);
    let entity = app.world_mut().spawn(Snowball::default()).id();
    for (radius, ramming, expected) in [
        (
            CRUSH_TIERS[1].min_radius,
            false,
            [100.0, 100.0, 0.0, 0.0, 0.0],
        ),
        (
            CRUSH_TIERS[1].min_radius,
            true,
            [100.0, 100.0, 50.0, 0.0, 0.0],
        ),
        // The tiers lock again after the ball shrinks and the ram ends.
        (
            CRUSH_TIERS[0].min_radius,
            false,
            [100.0, 0.0, 0.0, 0.0, 0.0],
        ),
        (CRUSH_TIERS[4].min_radius, true, [100.0; 5]),
    ] {
        let world = app.world_mut();
        let mut ball = world.get_mut::<Snowball>(entity).unwrap();
        ball.radius = radius;
        ball.ramming = ramming;
        app.update();
        let world = app.world_mut();
        let mut boxes: Vec<_> = world
            .query::<(&TierBox, &Node)>()
            .iter(world)
            .map(|(tier, node)| (tier.spec.tier, node.height))
            .collect();
        boxes.sort_by_key(|(tier, _)| *tier);
        let fills: Vec<_> = boxes.into_iter().map(|(_, height)| height).collect();
        assert_eq!(fills, expected.map(Val::Percent));
    }
}

#[cfg(test)]
#[test]
fn unchanged_numbers_do_not_invalidate_text_layout() {
    #[derive(Resource, Default)]
    struct Updates(usize);

    let mut app = App::new();
    app.init_resource::<Updates>()
        .init_resource::<AudioSettings>()
        .init_resource::<RunStats>()
        .init_resource::<GameSession>()
        .insert_resource(State::new(AppState::Playing))
        .init_resource::<MapBook>()
        .add_systems(Startup, spawn_hud_ui)
        .add_systems(Update, update_hud)
        .add_systems(
            PostUpdate,
            |labels: Query<&Text, (With<HudLabel>, Changed<Text>)>,
             mut updates: ResMut<Updates>| {
                updates.0 = labels.iter().count();
            },
        );
    let entity = app.world_mut().spawn(Snowball::default()).id();
    app.update();
    assert!(app.world().resource::<Updates>().0 > 0);
    for _ in 0..60 {
        app.world_mut().get_mut::<Snowball>(entity).unwrap().d += 0.25;
        app.update();
        assert_eq!(app.world().resource::<Updates>().0, 0);
    }
    app.world_mut().resource_mut::<RunStats>().score = 200;
    app.update();
    assert_eq!(app.world().resource::<Updates>().0, 1);
}
