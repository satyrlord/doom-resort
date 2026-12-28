//! Format simulation notices and limit the number of visible popups.

use super::{COL_CREAM, COL_CRIMSON, COL_GOLD, COL_NAVY, COL_SNOW, format::fmt_lei};
use bevy::prelude::*;
use doom_resort::{
    config::CRUSH_TIERS,
    state::{AppState, DamageKind, RunNotice, TierUpEvent},
};

#[derive(Component)]
pub struct PopupContainer;

#[derive(Component)]
pub struct FloatingPopup {
    pub age: f32,
    pub max_age: f32,
}

struct Popup {
    label: String,
    detail: String,
    big: bool,
    gold: bool,
}

impl From<&RunNotice> for Popup {
    fn from(notice: &RunNotice) -> Self {
        match *notice {
            RunNotice::Damage {
                name,
                lei,
                points,
                kind,
            } => Self {
                label: if kind == DamageKind::Palace {
                    "PALATUL DEMOLAT!"
                } else {
                    name
                }
                .to_string(),
                detail: format!("+{} (+{} pts)", fmt_lei(lei), points),
                big: kind != DamageKind::Normal,
                gold: matches!(kind, DamageKind::Palace | DamageKind::Landmark),
            },
            RunNotice::Bounce { name, tier } => Self {
                label: format!("{name} (Tier {tier})"),
                detail: "Grow bigger or hold RT / W to Ram!".into(),
                big: false,
                gold: false,
            },
            RunNotice::Lap(lap) => Self::special(
                format!("ENDLESS LAP {lap}!"),
                "Keep rolling downhill!".into(),
            ),
            RunNotice::SchoolBonus(lei) => Self::special(
                "SCOALA DE SCHI ANULATA!".into(),
                format!("+{}", fmt_lei(lei)),
            ),
            RunNotice::Slam => Self::special("SEISMIC SLAM!".into(), "SHOCKWAVE!".into()),
        }
    }
}

impl Popup {
    fn special(label: String, detail: String) -> Self {
        Self {
            label,
            detail,
            big: true,
            gold: true,
        }
    }
}

pub fn clear_popups(mut commands: Commands, popups: Query<Entity, With<FloatingPopup>>) {
    for entity in &popups {
        commands.entity(entity).despawn_recursive();
    }
}

pub fn spawn_popups(
    mut commands: Commands,
    mut pop_r: EventReader<RunNotice>,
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
        let tier = ev.new_tier;
        queued.push(Popup::special(
            format!("TIER {tier} UNLOCKED!"),
            CRUSH_TIERS[usize::from(tier - 1)].label.into(),
        ));
    }
    queued.extend(pop_r.read().map(Popup::from));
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

fn spawn_popup(p: &mut ChildBuilder, popup: Popup) {
    let Popup {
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
    app.add_event::<RunNotice>()
        .add_event::<TierUpEvent>()
        .add_systems(Update, spawn_popups);
    let world = app.world_mut();
    let container = world.spawn(PopupContainer).id();
    world.send_event(TierUpEvent { new_tier: 2 });
    for (name, kind) in [
        ("Bench", DamageKind::Normal),
        ("Fence", DamageKind::Normal),
        ("Hotel", DamageKind::Major),
        ("Palace", DamageKind::Palace),
    ] {
        world.send_event(RunNotice::Damage {
            name,
            kind,
            lei: 1,
            points: 2,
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
    assert_eq!(
        labels,
        ["TIER 2 UNLOCKED!", "PALATUL DEMOLAT!", "Hotel", "Bench"]
    );
    let oldest = popups[1];
    world.get_mut::<FloatingPopup>(oldest).unwrap().age = 1.0;
    world.send_event(TierUpEvent { new_tier: 3 });
    app.update();
    assert!(app.world().get_entity(oldest).is_err());
    assert_eq!(app.world().get::<Children>(container).unwrap().len(), 4);
}
