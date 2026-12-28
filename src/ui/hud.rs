//! In-game status, the Crush-O-Meter, and damage popups.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{
    format::{fmt_commas, fmt_lei},
    popups::PopupContainer,
    set_display, set_text,
    widgets::spawn_music_toast,
};
use crate::audio::AudioSettings;
use crate::ui::{COL_CREAM, COL_CRIMSON, COL_GOLD, COL_MUTED, COL_NAVY, COL_SNOW};
use doom_resort::config::{COMBO_TIMEOUT, CRUSH_TIERS, RAM_MAX_STAMINA, ZONES, base_crush_tier};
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
    Ram,
    Speed,
    Music,
}

#[derive(Component)]
enum HudBar {
    Combo,
    Zone,
    Diameter,
    Ram,
}

#[derive(Component)]
struct TierRowLabel(u8);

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
            // Top-Left: Score, Combo Multiplier, LEI Damage, Bystanders
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(22.0),
                    top: Val::Px(18.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    border: UiRect::left(Val::Px(5.0)),
                    row_gap: Val::Px(2.0),
                    ..default()
                },
                BorderColor(COL_CRIMSON),
                BorderRadius::all(Val::Px(4.0)),
                BackgroundColor(COL_NAVY),
            ))
            .with_children(|tl| {
                tl.spawn((
                    Text::new("0"),
                    TextFont {
                        font_size: 42.0,
                        ..default()
                    },
                    TextColor(COL_SNOW),
                    HudLabel::Score,
                ));
                tl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|r| {
                    r.spawn((
                        Text::new("x1.0"),
                        TextFont {
                            font_size: 22.0,
                            ..default()
                        },
                        TextColor(COL_GOLD),
                        HudLabel::Combo,
                    ));
                    spawn_bar(r, HudBar::Combo, 110.0, 7.0, COL_GOLD, 0.0);
                });
                tl.spawn((
                    Text::new("0 LEI"),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(COL_CREAM),
                    HudLabel::Lei,
                ));
                tl.spawn((
                    Text::new("0 guests tumbled"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(COL_MUTED),
                    HudLabel::Guests,
                ));
            });

            // Top-Center: Zone label + progress bar + stacked destruction popups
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
            .with_children(|tc| {
                tc.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    BorderColor(COL_GOLD.with_alpha(0.5)),
                    BorderRadius::all(Val::Px(4.0)),
                    BackgroundColor(COL_NAVY),
                ))
                .with_children(|z| {
                    z.spawn((
                        Text::new(ZONES[0].name),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(COL_GOLD),
                        HudLabel::Status(PlayStatus::Zone),
                    ));
                    spawn_bar(z, HudBar::Zone, 260.0, 6.0, COL_CRIMSON, 0.0);
                });

                spawn_music_toast(tc);

                tc.spawn((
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

            spawn_crush_meter(root);
            spawn_speed_panel(root);
        });
}

fn spawn_bar(
    parent: &mut ChildBuilder,
    marker: HudBar,
    width: f32,
    height: f32,
    color: Color,
    fill: f32,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.2)),
            BorderRadius::all(Val::Px(3.0)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(fill),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(color),
                BorderRadius::all(Val::Px(3.0)),
                marker,
            ));
        });
}

fn spawn_crush_meter(root: &mut ChildBuilder) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(22.0),
            top: Val::Percent(22.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            padding: UiRect::all(Val::Px(14.0)),
            border: UiRect::right(Val::Px(4.0)),
            row_gap: Val::Px(6.0),
            ..default()
        },
        BorderColor(COL_GOLD),
        BorderRadius::all(Val::Px(4.0)),
        BackgroundColor(COL_NAVY),
    ))
    .with_children(|rt| {
        rt.spawn((
            Text::new("CRUSH-O-METER"),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(COL_GOLD),
        ));
        rt.spawn((
            Text::new("2.0m"),
            TextFont {
                font_size: 24.0,
                ..default()
            },
            TextColor(COL_SNOW),
            HudLabel::Status(PlayStatus::Diameter),
        ));
        rt.spawn((
            Node {
                width: Val::Px(14.0),
                height: Val::Px(140.0),
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.2)),
            BorderRadius::all(Val::Px(4.0)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(10.0),
                    ..default()
                },
                BackgroundColor(COL_CRIMSON),
                BorderRadius::all(Val::Px(4.0)),
                HudBar::Diameter,
            ));
        });

        for spec in CRUSH_TIERS.iter().rev() {
            rt.spawn((
                Text::new(format!("{}: {}", spec.tier, spec.label)),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(COL_MUTED),
                TierRowLabel(spec.tier),
            ));
        }

        rt.spawn((
            Text::new(""),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(COL_GOLD),
            HudLabel::Status(PlayStatus::Ram),
        ));
    });
}

fn spawn_speed_panel(root: &mut ChildBuilder) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0),
            bottom: Val::Px(20.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
            row_gap: Val::Px(4.0),
            ..default()
        },
        BorderRadius::all(Val::Px(4.0)),
        BackgroundColor(COL_NAVY),
    ))
    .with_children(|bl| {
        bl.spawn((
            Text::new("14 m/s"),
            TextFont {
                font_size: 20.0,
                ..default()
            },
            TextColor(COL_SNOW),
            HudLabel::Status(PlayStatus::Speed),
        ));
        spawn_bar(bl, HudBar::Ram, 160.0, 8.0, COL_GOLD, 100.0);
        bl.spawn((
            Text::new("Resort Soundtrack [M]"),
            TextFont {
                font_size: 12.0,
                ..default()
            },
            TextColor(COL_MUTED),
            HudLabel::Status(PlayStatus::Music),
        ));
    });
}

#[derive(SystemParam)]
pub struct Hud<'w, 's> {
    root: Query<'w, 's, &'static mut Node, With<HudRoot>>,
    bars: Query<'w, 's, (&'static HudBar, &'static mut Node), Without<HudRoot>>,
    labels: Query<'w, 's, (&'static HudLabel, &'static mut Text)>,
    tiers: Query<'w, 's, (&'static TierRowLabel, &'static mut TextColor)>,
}

/// Only the rounded numbers and badges can change the visible text.
#[derive(PartialEq)]
pub struct Readout {
    score: u64,
    combo: u32,
    lei: u64,
    guests: u32,
    zone: u8,
    lap: Option<u32>,
    diameter_tenths: i32,
    ram: &'static str,
    speed: i32,
}

impl Readout {
    fn zone_label(&self) -> String {
        let name = ZONES[usize::from(self.zone - 1)].name;
        match self.lap {
            Some(lap) => format!("{name}  (LAP {lap})"),
            None => name.to_string(),
        }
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
            zone: session.mode.zone(ball.d).index,
            lap: (session.mode == GameMode::EndlessCarnival).then_some(session.lap),
            diameter_tenths: (ball.radius * 20.0).round_ties_even() as i32,
            ram: ram_badge(ball),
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
    let show = state.get().in_run();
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
                HudLabel::Combo => format!("x{:.1}", stats.multiplier()),
                HudLabel::Lei => fmt_lei(values.lei),
                HudLabel::Guests => {
                    let noun = if values.guests == 1 {
                        "guest"
                    } else {
                        "guests"
                    };
                    format!("{} {noun} tumbled", values.guests)
                }
                HudLabel::Status(status) => status.text(values, audio),
            };
            set_text(&mut text, &value);
        }
    }

    fn display_bars(&mut self, stats: &RunStats, ball: &Snowball, mode: GameMode) {
        for (bar, mut node) in &mut self.bars {
            let percent = match bar {
                HudBar::Combo => stats.combo_timer / COMBO_TIMEOUT,
                HudBar::Zone => mode.lap_progress(ball.d),
                HudBar::Diameter => ((ball.radius - 0.9) / (5.6 - 0.9)).max(0.05),
                HudBar::Ram => ball.ram_stamina / RAM_MAX_STAMINA,
            };
            let fill = Val::Percent((percent * 100.0).clamp(0.0, 100.0));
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
        let base_tier = base_crush_tier(ball.radius);
        let eff_tier = ball.effective_tier();
        for (row, mut col) in &mut self.tiers {
            let color = if row.0 <= base_tier {
                COL_CREAM
            } else if row.0 == eff_tier && ball.ramming {
                COL_GOLD
            } else {
                COL_MUTED.with_alpha(0.45)
            };
            if col.0 != color {
                col.0 = color;
            }
        }
    }
}

impl PlayStatus {
    fn text(&self, values: &Readout, audio: &AudioSettings) -> String {
        match self {
            Self::Zone => values.zone_label(),
            Self::Diameter => format!("{:.1}m", values.diameter_tenths as f32 * 0.1),
            Self::Ram => values.ram.to_string(),
            Self::Speed => format!("{} m/s", values.speed),
            Self::Music => Readout::music_label(audio),
        }
    }
}

fn ram_badge(ball: &Snowball) -> &'static str {
    if ball.ramming {
        "RT +1 RAM TIER!"
    } else if ball.scooping {
        "SCOOP-DRIFT WIDE!"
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
            mode: GameMode::EndlessCarnival,
            lap: 2,
            ..default()
        })
        .insert_resource(RunStats {
            score: 1234,
            ..default()
        })
        .add_systems(Startup, spawn_hud_ui)
        .add_systems(Update, update_hud);
    let mut ball = Snowball::default();
    ball.d = doom_resort::config::TOUR_DISTANCE * 1.5;
    ball.ram_stamina = RAM_MAX_STAMINA * 0.25;
    app.world_mut().spawn(ball);
    app.update();

    let world = app.world_mut();
    let mut labels = world.query::<&Text>();
    assert!(labels.iter(world).any(|text| text.0 == "1,234"));
    assert!(labels.iter(world).any(|text| text.0.ends_with("  (LAP 2)")));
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
fn unchanged_numbers_do_not_invalidate_text_layout() {
    #[derive(Resource, Default)]
    struct Updates(usize);

    let mut app = App::new();
    app.init_resource::<Updates>()
        .init_resource::<AudioSettings>()
        .init_resource::<RunStats>()
        .init_resource::<GameSession>()
        .insert_resource(State::new(AppState::Playing))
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
