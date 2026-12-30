//! Format simulation notices and limit the number of visible popups.

use super::{
    COL_INK, COL_PAPER, COL_RED, COL_YELLOW,
    format::{fmt_commas, fmt_lei},
    type_face::{BODY, slab, slogan, text},
};
use bevy::prelude::*;
use doom_resort::{
    config::CRUSH_TIERS,
    snowball::Snowball,
    state::{AppState, DamageKind, RunNotice, TierUpEvent},
};

#[derive(Component)]
pub struct PopupContainer;

/// Keep the central aisle and service windows clear during the reveal.
/// The parent column spans the middle half of the screen.
pub(super) fn position_notices(
    camera: Option<Res<crate::view::camera::CameraRig>>,
    mut stack: Single<&mut Node, With<PopupContainer>>,
) {
    let side = camera.is_some_and(|rig| rig.showing_hall);
    if side == (stack.position_type == PositionType::Absolute) {
        return;
    }
    if side {
        stack.position_type = PositionType::Absolute;
        stack.left = Val::Percent(-50.0);
        stack.top = Val::Px(194.0);
        stack.width = Val::Px(354.0);
        stack.margin = UiRect::left(Val::Px(20.0));
        stack.align_items = AlignItems::FlexStart;
    } else {
        stack.position_type = PositionType::Relative;
        stack.left = Val::Auto;
        stack.top = Val::Auto;
        stack.width = Val::Auto;
        stack.margin = UiRect::top(Val::Px(14.0));
        stack.align_items = AlignItems::Center;
    }
}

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
                label: if kind == DamageKind::TownHall {
                    "PRIMĂRIA DEMOLATĂ!"
                } else {
                    name
                }
                .to_string(),
                detail: format!("+{} (+{} pts)", fmt_lei(lei), fmt_commas(points)),
                big: kind != DamageKind::Normal,
                gold: matches!(kind, DamageKind::TownHall | DamageKind::Landmark),
            },
            RunNotice::Bounce { name, tier } => Self {
                label: format!("{name} (Tier {tier})"),
                detail: "Too solid. Grow, or ram with W / RT.".into(),
                big: false,
                gold: false,
            },
            RunNotice::SchoolBonus(lei) => Self::special(
                "ȘCOALA DE SCHI ANULATĂ!".into(),
                format!("+{}", fmt_lei(lei)),
            ),
            RunNotice::Slam => Self::special("SEISMIC SLAM!".into(), String::new()),
        }
    }
}

impl Popup {
    fn tier_up(event: &TierUpEvent) -> Self {
        let tier = event.new_tier;
        Self::special(
            format!("TIER {tier} UNLOCKED!"),
            CRUSH_TIERS[usize::from(tier - 1)].label.into(),
        )
    }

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
    player: Query<&Snowball>,
) {
    let Ok(container) = container_q.get_single() else {
        return;
    };

    let mut queued: Vec<_> = tier_r
        .read()
        .map(Popup::tier_up)
        .chain(pop_r.read().map(Popup::from))
        .collect();
    if queued.is_empty() {
        return;
    }

    // A wave can clear an entire street. Leave the downhill view open.
    let limit = if player
        .get_single()
        .is_ok_and(|ball| ball.avalanche().is_some())
    {
        2
    } else {
        4
    };
    queued.sort_by_key(|popup| std::cmp::Reverse((popup.gold, popup.big)));
    let mut existing: Vec<_> = existing_q.iter().collect();
    let excess = (existing.len() + queued.len()).saturating_sub(limit);
    existing.sort_by(|(_, a), (_, b)| b.age.total_cmp(&a.age));
    for (entity, _) in existing.into_iter().take(excess) {
        commands.entity(entity).despawn_recursive();
    }

    commands.entity(container).with_children(|parent| {
        for popup in queued.into_iter().take(limit) {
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
    // An event prints on a color band. An ordinary object prints on paper.
    let (ground, label_ink, detail_ink) = if gold {
        (COL_YELLOW, COL_INK, COL_INK)
    } else if big {
        (COL_RED, COL_PAPER, COL_PAPER)
    } else {
        (COL_PAPER, COL_INK, COL_RED)
    };
    p.spawn((
        Node {
            padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(2.0)),
            column_gap: Val::Px(12.0),
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor(COL_INK),
        BackgroundColor(ground),
        FloatingPopup {
            age: 0.0,
            max_age: if big { 2.4 } else { 1.5 },
        },
    ))
    .with_children(|row| {
        row.spawn((
            Text::new(label),
            if big { slab(24.0) } else { text(BODY) },
            TextColor(label_ink),
        ));
        if !detail.is_empty() {
            row.spawn((
                Text::new(detail),
                if big { slogan(24.0) } else { text(BODY) },
                TextColor(detail_ink),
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
        ("Town Hall", DamageKind::TownHall),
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
        ["TIER 2 UNLOCKED!", "PRIMĂRIA DEMOLATĂ!", "Hotel", "Bench"]
    );
    let oldest = popups[1];
    world.get_mut::<FloatingPopup>(oldest).unwrap().age = 1.0;
    world.send_event(TierUpEvent { new_tier: 3 });
    app.update();
    assert!(app.world().get_entity(oldest).is_err());
    assert_eq!(app.world().get::<Children>(container).unwrap().len(), 4);
}
