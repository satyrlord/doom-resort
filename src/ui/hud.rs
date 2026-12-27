//! In-game status, the Crush-O-Meter, and damage popups.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::audio::AudioEngine;
use crate::config::{
    COMBO_TIMEOUT, CRUSH_TIERS, RAM_MAX_STAMINA, TOUR_DISTANCE, ZONES, base_crush_tier,
    zone_for_distance,
};
use crate::snowball::Snowball;
use crate::state::{
    AppState, DestructionPopupEvent, GameMode, GameSession, RunStats, TierUpEvent, fmt_commas,
    fmt_lei,
};
use crate::ui::{COL_CREAM, COL_CRIMSON, COL_GOLD, COL_MUTED, COL_NAVY, COL_SNOW, COL_TEAL};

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
    Toast,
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

#[derive(Component)]
pub struct PopupContainer;

#[derive(Component)]
pub struct FloatingPopup {
    pub age: f32,
    pub max_age: f32,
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

                tc.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(COL_TEAL),
                    HudLabel::Status(PlayStatus::Toast),
                ));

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

pub fn update_hud(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut session: ResMut<GameSession>,
    stats: Res<RunStats>,
    audio: Res<AudioEngine>,
    ball_q: Query<&Snowball>,
    mut hud: Hud,
) {
    let show = matches!(*state.get(), AppState::Playing | AppState::FinaleClimax);
    if let Ok(mut n) = hud.root.get_single_mut() {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let ball = ball_q.get_single().ok();
    hud.display_stats(&stats, ball, &session, &audio);
    hud.display_bars(&stats, ball);
    if let Some(ball) = ball {
        hud.display_tiers(ball);
        super::tick_toast(&mut session, time.delta_secs());
    }
}

impl Hud<'_, '_> {
    fn display_stats(
        &mut self,
        stats: &RunStats,
        ball: Option<&Snowball>,
        session: &GameSession,
        audio: &AudioEngine,
    ) {
        for (label, mut text) in &mut self.labels {
            text.0 = match label {
                HudLabel::Score => fmt_commas(stats.score),
                HudLabel::Combo => format!("x{:.1}", stats.multiplier()),
                HudLabel::Lei => fmt_lei(stats.total_lei),
                HudLabel::Guests => {
                    let noun = if stats.bystanders_tumbled == 1 {
                        "guest"
                    } else {
                        "guests"
                    };
                    format!("{} {noun} tumbled", stats.bystanders_tumbled)
                }
                HudLabel::Status(status) => {
                    let Some(ball) = ball else { continue };
                    status.text(ball, session, audio)
                }
            };
        }
    }

    fn display_bars(&mut self, stats: &RunStats, ball: Option<&Snowball>) {
        for (bar, mut node) in &mut self.bars {
            match (bar, ball) {
                (HudBar::Combo, _) => {
                    node.width =
                        Val::Percent((stats.combo_timer / COMBO_TIMEOUT * 100.0).clamp(0.0, 100.0))
                }
                (HudBar::Zone, Some(ball)) => {
                    node.width = Val::Percent(
                        (ball.d.rem_euclid(TOUR_DISTANCE) / TOUR_DISTANCE * 100.0)
                            .clamp(0.0, 100.0),
                    )
                }
                (HudBar::Diameter, Some(ball)) => {
                    node.height =
                        Val::Percent(((ball.radius - 0.9) / (5.6 - 0.9) * 100.0).clamp(5.0, 100.0))
                }
                (HudBar::Ram, Some(ball)) => {
                    node.width =
                        Val::Percent((ball.ram_stamina / RAM_MAX_STAMINA * 100.0).clamp(0.0, 100.0))
                }
                (_, None) => {}
            }
        }
    }

    fn display_tiers(&mut self, ball: &Snowball) {
        let base_tier = base_crush_tier(ball.radius);
        let eff_tier = ball.effective_tier();
        for (row, mut col) in &mut self.tiers {
            col.0 = if row.0 <= base_tier {
                COL_CREAM
            } else if row.0 == eff_tier && ball.ramming {
                COL_GOLD
            } else {
                COL_MUTED.with_alpha(0.45)
            };
        }
    }
}

impl PlayStatus {
    fn text(&self, ball: &Snowball, session: &GameSession, audio: &AudioEngine) -> String {
        match self {
            Self::Zone => zone_title(ball.d, session),
            Self::Diameter => format!("{:.1}m", ball.radius * 2.0),
            Self::Ram => ram_badge(ball).to_string(),
            Self::Speed => format!("{:.0} m/s", ball.speed),
            Self::Music => music_status(session, audio),
            Self::Toast => session
                .status_toast
                .as_ref()
                .map(|(msg, _)| msg.clone())
                .unwrap_or_default(),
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

fn music_status(session: &GameSession, audio: &AudioEngine) -> String {
    if session.music_enabled {
        format!("{} [M]", audio.current_music_label(session.music_mode))
    } else {
        "Music off".to_string()
    }
}

fn zone_title(distance: f32, session: &GameSession) -> String {
    let name = zone_for_distance(distance).name;
    if session.mode == GameMode::EndlessCarnival {
        format!("{name}  (LAP {})", session.lap)
    } else {
        name.to_string()
    }
}

pub fn spawn_popups(
    mut commands: Commands,
    mut pop_r: EventReader<DestructionPopupEvent>,
    mut tier_r: EventReader<TierUpEvent>,
    container_q: Query<Entity, With<PopupContainer>>,
    existing_q: Query<(Entity, &FloatingPopup)>,
) {
    let Ok(container) = container_q.get_single() else {
        return;
    };

    const MAX_POPUPS: usize = 4;
    let mut queued = Vec::new();
    for ev in tier_r.read() {
        queued.push(DestructionPopupEvent {
            label: format!("TIER {} UNLOCKED!", ev.new_tier),
            detail: ev.unlocked_label.to_string(),
            big: true,
            gold: true,
        });
    }
    queued.extend(pop_r.read().cloned());
    if queued.is_empty() {
        return;
    }

    queued.sort_by_key(|popup| std::cmp::Reverse((popup.gold, popup.big)));
    let mut existing: Vec<_> = existing_q.iter().collect();
    let excess = (existing.len() + queued.len()).saturating_sub(MAX_POPUPS);
    existing.sort_by(|(_, a), (_, b)| b.age.total_cmp(&a.age));
    for (entity, _) in existing.into_iter().take(excess) {
        commands.entity(entity).despawn_recursive();
    }

    commands.entity(container).with_children(|parent| {
        for popup in queued.into_iter().take(MAX_POPUPS) {
            spawn_popup(parent, popup);
        }
    });
}

fn spawn_popup(p: &mut ChildBuilder, popup: DestructionPopupEvent) {
    let DestructionPopupEvent {
        label,
        detail,
        big,
        gold,
    } = popup;
    p.spawn((
        Node {
            padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
            border: UiRect::all(Val::Px(if big { 2.0 } else { 1.0 })),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor(if gold {
            COL_GOLD
        } else {
            COL_CRIMSON.with_alpha(0.7)
        }),
        BorderRadius::all(Val::Px(4.0)),
        BackgroundColor(COL_NAVY),
        FloatingPopup {
            age: 0.0,
            max_age: if big { 2.4 } else { 1.5 },
        },
    ))
    .with_children(|row| {
        row.spawn((
            Text::new(label),
            TextFont {
                font_size: if big { 21.0 } else { 15.0 },
                ..default()
            },
            TextColor(if gold { COL_GOLD } else { COL_SNOW }),
        ));
        if !detail.is_empty() {
            row.spawn((
                Text::new(detail),
                TextFont {
                    font_size: if big { 17.0 } else { 14.0 },
                    ..default()
                },
                TextColor(COL_CREAM),
            ));
        }
    });
}

pub fn tick_popups(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut q: Query<(Entity, &mut FloatingPopup)>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let dt = time.delta_secs();
    for (ent, mut p) in &mut q {
        p.age += dt;
        if p.age >= p.max_age {
            commands.entity(ent).despawn_recursive();
        }
    }
}

#[cfg(test)]
#[test]
fn popup_limit_preserves_priority_and_removes_the_oldest_first() {
    let mut app = App::new();
    app.add_event::<DestructionPopupEvent>()
        .add_event::<TierUpEvent>()
        .add_systems(Update, spawn_popups);
    let world = app.world_mut();
    let container = world.spawn(PopupContainer).id();
    world.send_event(TierUpEvent {
        new_tier: 2,
        unlocked_label: "Dacias & Kiosks",
    });
    for (name, big, gold) in [
        ("Bench", false, false),
        ("Fence", false, false),
        ("Hotel", true, false),
        ("Palace", true, true),
    ] {
        world.send_event(DestructionPopupEvent {
            label: name.into(),
            detail: String::new(),
            big,
            gold,
        });
    }
    app.update();
    let world = app.world_mut();
    let popups = world.get::<Children>(container).unwrap();
    let labels: Vec<_> = popups
        .iter()
        .map(|&e| {
            let label = world.get::<Children>(e).unwrap()[0];
            world.get::<Text>(label).unwrap().as_str()
        })
        .collect();
    assert_eq!(labels, ["TIER 2 UNLOCKED!", "Palace", "Hotel", "Bench"]);
    let oldest = popups[1];
    world.get_mut::<FloatingPopup>(oldest).unwrap().age = 1.0;
    world.send_event(TierUpEvent {
        new_tier: 3,
        unlocked_label: "Buses & Cabanas",
    });
    app.update();
    assert!(app.world().get_entity(oldest).is_err());
    assert_eq!(app.world().get::<Children>(container).unwrap().len(), 4);
}

#[cfg(test)]
#[test]
fn hud_updates_the_score_zone_and_stamina_independently() {
    let mut app = App::new();
    app.add_plugins(crate::audio::GameAudioPlugin { silent: true })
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
    ball.d = TOUR_DISTANCE * 1.5;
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
