//! In-game Retro 1980s HUD: Score/LEI/Combo, Zone Progress Bar, Floating Popups,
//! Vertical Crush-O-Meter (5 tiers + RT +1 Ram Tier badge), Speed & Ram Stamina, Music indicator.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::audio::AudioEngine;
use crate::config::{
    base_crush_tier, zone_for_distance, COMBO_TIMEOUT, CRUSH_TIERS, RAM_MAX_STAMINA, TOUR_DISTANCE,
};
use crate::snowball::Snowball;
use crate::state::{
    fmt_commas, fmt_lei, AppState, DestructionPopupEvent, GameMode, GameSession, RunStats,
    TierUpEvent,
};
use crate::ui::{COL_CREAM, COL_CRIMSON, COL_GOLD, COL_MUTED, COL_NAVY, COL_SNOW, COL_TEAL};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct ComboText;

#[derive(Component)]
pub struct ComboBarFill;

#[derive(Component)]
pub struct LeiText;

#[derive(Component)]
pub struct GuestsText;

#[derive(Component)]
pub struct ZoneTitleText;

#[derive(Component)]
pub struct ZoneBarFill;

#[derive(Component)]
pub struct DiameterText;

#[derive(Component)]
pub struct MeterFill;

#[derive(Component)]
pub struct TierRowLabel(pub u8);

#[derive(Component)]
pub struct RamBadge;

#[derive(Component)]
pub struct SpeedText;

#[derive(Component)]
pub struct RamBarFill;

#[derive(Component)]
pub struct MusicStatusText;

#[derive(Component)]
pub struct ToastBannerText;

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
                    ScoreText,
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
                        ComboText,
                    ));
                    r.spawn((
                        Node {
                            width: Val::Px(110.0),
                            height: Val::Px(7.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                        BorderRadius::all(Val::Px(3.0)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(COL_GOLD),
                            BorderRadius::all(Val::Px(3.0)),
                            ComboBarFill,
                        ));
                    });
                });
                tl.spawn((
                    Text::new("0 LEI"),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(COL_CREAM),
                    LeiText,
                ));
                tl.spawn((
                    Text::new("0 guests tumbled"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(COL_MUTED),
                    GuestsText,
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
                        Text::new("ZONE 1: VARFUL CETATII"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(COL_GOLD),
                        ZoneTitleText,
                    ));
                    z.spawn((
                        Node {
                            width: Val::Px(260.0),
                            height: Val::Px(6.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                        BorderRadius::all(Val::Px(3.0)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(COL_CRIMSON),
                            BorderRadius::all(Val::Px(3.0)),
                            ZoneBarFill,
                        ));
                    });
                });

                tc.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(COL_TEAL),
                    ToastBannerText,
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

            // Right Side: Retro Vertical CRUSH-O-METER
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
                    DiameterText,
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
                        MeterFill,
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
                    RamBadge,
                ));
            });

            // Bottom-Left: Speed, Ram Stamina, Music status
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
                    SpeedText,
                ));
                bl.spawn((
                    Node {
                        width: Val::Px(160.0),
                        height: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                    BorderRadius::all(Val::Px(3.0)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(COL_GOLD),
                        BorderRadius::all(Val::Px(3.0)),
                        RamBarFill,
                    ));
                });
                bl.spawn((
                    Text::new("Resort Soundtrack [M]"),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(COL_MUTED),
                    MusicStatusText,
                ));
            });
        });
}

#[derive(SystemParam)]
pub struct HudTextQueries<'w, 's> {
    score: Query<'w, 's, &'static mut Text, With<ScoreText>>,
    combo: Query<'w, 's, &'static mut Text, (With<ComboText>, Without<ScoreText>)>,
    lei: Query<'w, 's, &'static mut Text, (With<LeiText>, Without<ScoreText>, Without<ComboText>)>,
    guests: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<GuestsText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
        ),
    >,
    zone: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ZoneTitleText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
        ),
    >,
    diam: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<DiameterText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
            Without<ZoneTitleText>,
        ),
    >,
    ram_badge: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<RamBadge>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
            Without<ZoneTitleText>,
            Without<DiameterText>,
        ),
    >,
    speed: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<SpeedText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
            Without<ZoneTitleText>,
            Without<DiameterText>,
            Without<RamBadge>,
        ),
    >,
    music: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<MusicStatusText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
            Without<ZoneTitleText>,
            Without<DiameterText>,
            Without<RamBadge>,
            Without<SpeedText>,
        ),
    >,
    toast: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ToastBannerText>,
            Without<ScoreText>,
            Without<ComboText>,
            Without<LeiText>,
            Without<GuestsText>,
            Without<ZoneTitleText>,
            Without<DiameterText>,
            Without<RamBadge>,
            Without<SpeedText>,
            Without<MusicStatusText>,
        ),
    >,
}

#[derive(SystemParam)]
pub struct HudBarQueries<'w, 's> {
    root: Query<'w, 's, &'static mut Node, With<HudRoot>>,
    combo: Query<'w, 's, &'static mut Node, (With<ComboBarFill>, Without<HudRoot>)>,
    zone: Query<
        'w,
        's,
        &'static mut Node,
        (With<ZoneBarFill>, Without<HudRoot>, Without<ComboBarFill>),
    >,
    meter: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<MeterFill>,
            Without<HudRoot>,
            Without<ComboBarFill>,
            Without<ZoneBarFill>,
        ),
    >,
    ram: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<RamBarFill>,
            Without<HudRoot>,
            Without<ComboBarFill>,
            Without<ZoneBarFill>,
            Without<MeterFill>,
        ),
    >,
}

pub fn update_hud(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut session: ResMut<GameSession>,
    stats: Res<RunStats>,
    audio: Res<AudioEngine>,
    ball_q: Query<&Snowball>,
    mut bars: HudBarQueries,
    mut texts: HudTextQueries,
    mut tier_labels_q: Query<(&TierRowLabel, &mut TextColor)>,
) {
    let show = matches!(*state.get(), AppState::Playing | AppState::FinaleClimax);
    if let Ok(mut n) = bars.root.get_single_mut() {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }

    if let Ok(mut t) = texts.score.get_single_mut() {
        t.0 = fmt_commas(stats.score);
    }
    if let Ok(mut t) = texts.combo.get_single_mut() {
        t.0 = format!("x{:.1}", stats.multiplier());
    }
    if let Ok(mut n) = bars.combo.get_single_mut() {
        n.width = Val::Percent((stats.combo_timer / COMBO_TIMEOUT * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut t) = texts.lei.get_single_mut() {
        t.0 = fmt_lei(stats.total_lei);
    }
    if let Ok(mut t) = texts.guests.get_single_mut() {
        let noun = if stats.bystanders_tumbled == 1 {
            "guest"
        } else {
            "guests"
        };
        t.0 = format!("{} {noun} tumbled", stats.bystanders_tumbled);
    }

    let Ok(ball) = ball_q.get_single() else {
        return;
    };
    let z = zone_for_distance(ball.d);
    if let Ok(mut t) = texts.zone.get_single_mut() {
        t.0 = if session.mode == GameMode::EndlessCarnival {
            format!("{}  (LAP {})", z.name, session.lap)
        } else {
            z.name.to_string()
        };
    }
    if let Ok(mut n) = bars.zone.get_single_mut() {
        let frac = (ball.d.rem_euclid(TOUR_DISTANCE) / TOUR_DISTANCE * 100.0).clamp(0.0, 100.0);
        n.width = Val::Percent(frac);
    }
    if let Ok(mut t) = texts.diam.get_single_mut() {
        t.0 = format!("{:.1}m", ball.radius * 2.0);
    }
    if let Ok(mut n) = bars.meter.get_single_mut() {
        let frac = ((ball.radius - 0.9) / (5.6 - 0.9) * 100.0).clamp(5.0, 100.0);
        n.height = Val::Percent(frac);
    }

    let base_tier = base_crush_tier(ball.radius);
    let eff_tier = ball.effective_tier();
    for (row, mut col) in &mut tier_labels_q {
        col.0 = if row.0 <= base_tier {
            COL_CREAM
        } else if row.0 == eff_tier && ball.ramming {
            COL_GOLD
        } else {
            COL_MUTED.with_alpha(0.45)
        };
    }
    if let Ok(mut t) = texts.ram_badge.get_single_mut() {
        t.0 = if ball.ramming {
            "RT +1 RAM TIER!".to_string()
        } else if ball.scooping {
            "SCOOP-DRIFT WIDE!".to_string()
        } else {
            String::new()
        };
    }
    if let Ok(mut t) = texts.speed.get_single_mut() {
        t.0 = format!("{:.0} m/s", ball.speed);
    }
    if let Ok(mut n) = bars.ram.get_single_mut() {
        n.width = Val::Percent((ball.ram_stamina / RAM_MAX_STAMINA * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut t) = texts.music.get_single_mut() {
        t.0 = if session.music_enabled {
            format!("{} [M]", audio.current_music_label(session.music_mode))
        } else {
            "Music off".to_string()
        };
    }

    let mut clear_toast = false;
    if let Some((ref msg, ref mut rem)) = session.status_toast {
        *rem -= time.delta_secs();
        if let Ok(mut t) = texts.toast.get_single_mut() {
            t.0 = msg.clone();
        }
        if *rem <= 0.0 {
            clear_toast = true;
        }
    } else if let Ok(mut t) = texts.toast.get_single_mut() {
        t.0.clear();
    }
    if clear_toast {
        session.status_toast = None;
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

    let mut queued: Vec<(String, String, bool, bool)> = Vec::new();
    for ev in tier_r.read() {
        queued.push((
            format!("TIER {} UNLOCKED!", ev.new_tier),
            ev.unlocked_label.to_string(),
            true,
            true,
        ));
    }
    for ev in pop_r.read() {
        queued.push((ev.label.clone(), ev.detail.clone(), ev.big, ev.gold));
    }
    if queued.is_empty() {
        return;
    }

    // Keep stack tidy (max 4 visible popups). Drop the oldest first and keep big news.
    queued.sort_by_key(|(_, _, big, gold)| std::cmp::Reverse((*gold, *big)));
    let mut existing: Vec<(Entity, f32)> = existing_q.iter().map(|(e, p)| (e, p.age)).collect();
    existing.sort_by(|a, b| b.1.total_cmp(&a.1));
    if existing.len() + queued.len() > 4 {
        let drop_n = (existing.len() + queued.len() - 4).min(existing.len());
        for &(e, _) in existing.iter().take(drop_n) {
            commands.entity(e).despawn_recursive();
        }
    }

    for (label, detail, big, gold) in queued.into_iter().take(4) {
        commands.entity(container).with_children(|p| {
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
        });
    }
}

pub fn tick_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FloatingPopup)>,
) {
    let dt = time.delta_secs();
    for (ent, mut p) in &mut q {
        p.age += dt;
        if p.age >= p.max_age {
            commands.entity(ent).despawn_recursive();
        }
    }
}
