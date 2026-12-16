use super::{
    components::{RunSpan, Speaker, TextBox, TextBoxBody, TextBoxName},
    style::TextBoxStyle,
};
use crate::{
    Theme,
    common::{layout::write_changed, picking::pass_through, theme_lookup::ThemeLookup},
    playback::PlaybackClock,
    typewriter::{Passage, TextTone, Typewriter},
};
use bevy::prelude::*;

type Replaced<'w, 's> =
    Query<'w, 's, (&'static Passage, &'static Children), (With<TextBox>, Changed<Passage>)>;
type Bodies<'w, 's> = Query<
    'w,
    's,
    (&'static mut TextFont, Option<&'static Children>),
    (With<TextBoxBody>, Without<RunSpan>),
>;

/// Replaces the spans of each box that was given another passage.
pub(super) fn rebuild_spans(
    boxes: Replaced,
    bodies: Query<(), With<TextBoxBody>>,
    mut commands: Commands,
) {
    for (passage, children) in &boxes {
        for body in children.iter().filter(|child| bodies.contains(*child)) {
            commands.entity(body).despawn_children();
            commands.entity(body).with_children(|body| {
                for run in 0..passage.runs().count() {
                    for shown in [true, false] {
                        body.spawn((
                            RunSpan { run, shown },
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

fn tone_color(style: &TextBoxStyle, tone: TextTone) -> Color {
    match tone {
        TextTone::Normal => style.fg,
        TextTone::Muted => style.muted,
        TextTone::Emphasis => style.emphasis,
    }
}

type Spans<'w, 's> = Query<
    'w,
    's,
    (
        &'static RunSpan,
        &'static mut TextSpan,
        &'static mut TextColor,
        &'static mut TextFont,
    ),
>;

/// Writes how far each passage is typed, in the colors and fonts of its theme.
pub(super) fn sync_text(
    lookup: ThemeLookup,
    boxes: Query<(Entity, &Passage, &Typewriter, &PlaybackClock, &Children), With<TextBox>>,
    mut bodies: Bodies,
    mut spans: Spans,
) {
    for (entity, passage, typewriter, clock, children) in &boxes {
        let theme = lookup.for_entity(entity);
        let metrics = &theme.text_box_metrics;
        let runs: Vec<(&str, TextTone)> = passage.runs().collect();
        let lengths = typewriter.shown_lengths(clock);

        for child in children.iter() {
            let Ok((mut font, body_spans)) = bodies.get_mut(child) else {
                continue;
            };
            write_font(&mut font, theme, metrics.font_size);
            for span in body_spans.into_iter().flat_map(|c| c.iter()) {
                let Ok((part, mut text, mut color, mut font)) = spans.get_mut(span) else {
                    continue;
                };
                let (Some(&(run, tone)), Some(&length)) =
                    (runs.get(part.run), lengths.get(part.run))
                else {
                    continue;
                };
                let (shown, hidden) = run.split_at(length);
                let want = if part.shown { shown } else { hidden };
                if text.0 != want {
                    text.0 = want.to_owned();
                }
                let size = if tone == TextTone::Muted {
                    metrics.small_font_size
                } else {
                    metrics.font_size
                };
                write_font(&mut font, theme, size);
                color.set_if_neq(TextColor(if part.shown {
                    tone_color(&theme.text_box, tone)
                } else {
                    Color::NONE
                }));
            }
        }
    }
}

type Boxes<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Speaker,
        &'static Children,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut Node,
    ),
    (With<TextBox>, Without<TextBoxName>),
>;
type Names<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        &'static mut TextFont,
        &'static mut Node,
    ),
    With<TextBoxName>,
>;

/// Shown in the name line when nobody speaks, so that the line is as high as with a name.
const NO_NAME: &str = "\u{00A0}";

/// Writes the frame of each box and the name of its speaker.
pub(super) fn sync_box(lookup: ThemeLookup, mut boxes: Boxes, mut names: Names) {
    for (entity, speaker, children, mut bg, mut border, mut node) in &mut boxes {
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

        for child in children.iter() {
            let Ok((mut text, mut color, mut font, mut node)) = names.get_mut(child) else {
                continue;
            };
            let name = speaker.name.as_deref().unwrap_or(NO_NAME);
            if text.0 != name {
                text.0 = name.to_owned();
            }
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            color.set_if_neq(TextColor(style.speaker));
            write_font(&mut font, theme, metrics.small_font_size);
        }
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
