//! A printed poster covers the live resort while the first view is prepared.
use super::{
    COL_INK, COL_PAPER, COL_RED, COL_YELLOW, set_text,
    type_face::slogan,
    widgets::{notice, spawn_meter},
};
use crate::{
    input::MenuInput,
    loading::{Loading, UntilReady},
};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    ui::FocusPolicy,
};

#[derive(Component)]
pub(crate) struct Fill;

#[derive(Component)]
pub(crate) enum Label {
    Stage,
    Count,
}

pub(crate) fn spawn(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Keep the poster independent of the files whose progress it reports.
    let art = Image::from_buffer(
        include_bytes!("loading.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        default(),
    )
    .expect("the embedded poster is a valid PNG");
    let image = images.add(art);
    commands
        .spawn((
            UntilReady,
            GlobalZIndex(70),
            FocusPolicy::Block,
            BackgroundColor(COL_RED),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn(Node {
                    width: Val::Px(1028.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                })
                .with_children(|heading| {
                    heading.spawn((
                        Text::new("DOOM RESORT"),
                        slogan(116.0),
                        TextColor(COL_YELLOW),
                    ));
                    heading.spawn((
                        Text::new("STAȚIUNEA PISCU ROȘU ’84"),
                        slogan(34.0),
                        TextColor(COL_PAPER),
                        Node {
                            margin: UiRect::bottom(Val::Px(23.0)),
                            ..default()
                        },
                    ));
                });
            screen
                .spawn(notice(Node {
                    width: Val::Px(1028.0),
                    ..default()
                }))
                .with_children(|paper| {
                    paper.spawn((
                        ImageNode::new(image),
                        Node {
                            width: Val::Px(1024.0),
                            height: Val::Px(384.0),
                            ..default()
                        },
                    ));
                    paper
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(status);
                });
        });
}

fn status(footer: &mut ChildBuilder) {
    footer
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|row| {
            for label in [Label::Stage, Label::Count] {
                row.spawn((label, Text::new(""), slogan(28.0), TextColor(COL_INK)));
            }
        });
    spawn_meter(footer, Val::Percent(100.0), 12.0, COL_RED, Fill);
}

pub(crate) fn update(
    loading: Res<Loading>,
    clock: Res<Time<Real>>,
    input: Res<MenuInput>,
    mut exit: EventWriter<AppExit>,
    mut labels: Query<(&Label, &mut Text)>,
    mut bar: Single<&mut Node, With<Fill>>,
) {
    let (stage, done, total) = loading.label();
    // The count can stay still while a single pipeline compiles.
    let dots = ["", ".", "..", "..."][(clock.elapsed().as_millis() / 400 % 4) as usize];
    let activity = format!("{stage}{dots}");
    let count = if loading.failure.is_some() {
        if input.menu_back {
            exit.send(AppExit::error());
        }
        "Esc / B to quit".to_owned()
    } else if total > 0 {
        format!("{done} / {total}")
    } else {
        String::new()
    };
    for (label, mut text) in &mut labels {
        set_text(
            &mut text,
            match label {
                Label::Stage => loading.failure.unwrap_or(&activity),
                Label::Count => &count,
            },
        );
    }
    bar.width = Val::Percent(100.0 * done as f32 / total.max(1) as f32);
}
