use super::components::{RunSpan, Speaker, TextBox, TextBoxBody, TextBoxName};
use crate::{
    Theme,
    common::{layout::write_changed, picking::pass_through, theme_lookup::ThemeLookup},
    playback::PlaybackClock,
    typewriter::{Passage, Typewriter},
};
use bevy::prelude::*;

type Replaced<'w, 's> =
    Query<'w, 's, (Entity, &'static Passage, &'static Children), (With<TextBox>, Changed<Passage>)>;

/// Replaces the spans of each box that was given another passage.
pub(super) fn rebuild_spans(
    boxes: Replaced,
    bodies: Query<(), With<TextBoxBody>>,
    mut commands: Commands,
) {
    for (text_box, passage, children) in &boxes {
        for body in children.iter().filter(|child| bodies.contains(*child)) {
            commands.entity(body).despawn_children();
            commands.entity(body).with_children(|body| {
                for run in 0..passage.runs().count() {
                    for shown in [true, false] {
                        body.spawn((
                            RunSpan {
                                text_box,
                                run,
                                shown,
                            },
                            TextSpan::default(),
                            TextColor(Color::NONE),
                            pass_through(),
                        ));
                    }
                }
            });
        }
    }
}

/// Writes how far each passage is typed, in the colors and fonts of its theme.
pub(super) fn sync_spans(
    lookup: ThemeLookup,
    boxes: Query<(&Passage, &Typewriter, &PlaybackClock), With<TextBox>>,
    mut spans: Query<(&RunSpan, &mut TextSpan, &mut TextColor, &mut TextFont)>,
) {
    for (part, mut text, mut color, mut font) in &mut spans {
        let Ok((passage, typewriter, clock)) = boxes.get(part.text_box) else {
            continue;
        };
        let Some((run, tone)) = passage.runs().nth(part.run) else {
            continue;
        };
        let Some(&length) = typewriter.shown_lengths(clock).get(part.run) else {
            continue;
        };
        let theme = lookup.for_entity(part.text_box);

        let (shown, hidden) = run.split_at(length);
        let want = if part.shown { shown } else { hidden };
        if text.0 != want {
            text.0 = want.to_owned();
        }
        write_font(
            &mut font,
            theme,
            theme.text_box_metrics.tone_font_size(tone),
        );
        // The unseen rest is laid out too, so it is transparent.
        color.set_if_neq(TextColor(if part.shown {
            theme.text_box.tone_color(tone)
        } else {
            Color::NONE
        }));
    }
}

/// Shown in the name line when nobody speaks, so that the line is as high as with a name.
const NO_NAME: &str = "\u{00A0}";

/// Writes the name of the speaker, in the color and font of its theme.
pub(super) fn sync_name(
    lookup: ThemeLookup,
    speakers: Query<&Speaker, With<TextBox>>,
    mut names: Query<(&ChildOf, &mut Text, &mut TextColor, &mut TextFont), With<TextBoxName>>,
) {
    for (child_of, mut text, mut color, mut font) in &mut names {
        let owner = child_of.parent();
        let Ok(speaker) = speakers.get(owner) else {
            continue;
        };
        let theme = lookup.for_entity(owner);
        // An empty text has no height, so the name line keeps its place with a blank.
        let name = speaker.name.as_deref().unwrap_or(NO_NAME);
        if text.0 != name {
            text.0 = name.to_owned();
        }
        color.set_if_neq(TextColor(theme.text_box.speaker));
        write_font(&mut font, theme, theme.text_box_metrics.small_font_size);
    }
}

/// Writes the font of the text that holds the spans of the passage.
pub(super) fn sync_body_font(
    lookup: ThemeLookup,
    boxes: Query<(), With<TextBox>>,
    mut bodies: Query<(&ChildOf, &mut TextFont), With<TextBoxBody>>,
) {
    for (child_of, mut font) in &mut bodies {
        let owner = child_of.parent();
        if !boxes.contains(owner) {
            continue;
        }
        let theme = lookup.for_entity(owner);
        write_font(&mut font, theme, theme.text_box_metrics.font_size);
    }
}

/// Writes the frame of each box.
pub(super) fn sync_frame(
    lookup: ThemeLookup,
    mut boxes: Query<(Entity, &mut BackgroundColor, &mut BorderColor, &mut Node), With<TextBox>>,
) {
    for (entity, mut bg, mut border, mut node) in &mut boxes {
        let theme = lookup.for_entity(entity);
        let style = &theme.text_box;
        let metrics = &theme.text_box_metrics;
        bg.set_if_neq(BackgroundColor(style.bg));
        border.set_if_neq(BorderColor::all(style.border));
        let want = Node {
            flex_direction: FlexDirection::Column,
            min_height: metrics.min_height,
            padding: metrics.padding,
            row_gap: metrics.row_gap,
            border: UiRect::all(px(metrics.border_width)),
            border_radius: BorderRadius::all(px(metrics.radius)),
            ..default()
        };
        // The width and the place are the app's.
        write_changed!(
            node,
            want,
            flex_direction,
            min_height,
            padding,
            row_gap,
            border,
            border_radius
        );
    }
}

fn write_font(font: &mut Mut<TextFont>, theme: &Theme, size: FontSize) {
    if font.font != theme.font {
        font.font = theme.font.clone();
    }
    if font.font_smoothing != theme.font_smoothing {
        font.font_smoothing = theme.font_smoothing;
    }
    if font.font_size != size {
        font.font_size = size;
    }
}
