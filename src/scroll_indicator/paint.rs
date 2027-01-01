use super::{
    components::{ScrollIndicator, ScrollIndicatorAxis, ScrollIndicatorThumb},
    style::ScrollIndicatorMetrics,
    thumb::ThumbSpan,
};
use crate::Theme;
use bevy::{ecs::system::SystemParam, prelude::*};

type Tracks<'w, 's> = Query<
    'w,
    's,
    (
        &'static ScrollIndicatorAxis,
        &'static Children,
        &'static mut Node,
        &'static mut BackgroundColor,
    ),
    (With<ScrollIndicator>, Without<ScrollIndicatorThumb>),
>;
type Thumbs<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut BackgroundColor),
    (With<ScrollIndicatorThumb>, Without<ScrollIndicator>),
>;

/// Draws an indicator for whoever knows what is scrolled.
#[derive(SystemParam)]
pub(crate) struct IndicatorPainter<'w, 's> {
    tracks: Tracks<'w, 's>,
    thumbs: Thumbs<'w, 's>,
}

impl IndicatorPainter<'_, '_> {
    /// `end` is the space left free after the track. Without a `span` the indicator is hidden.
    pub(crate) fn paint(
        &mut self,
        indicator: Entity,
        theme: &Theme,
        end: f32,
        span: Option<ThumbSpan>,
    ) {
        let Ok((&axis, children, mut node, mut bg)) = self.tracks.get_mut(indicator) else {
            return;
        };
        let (style, metrics) = (&theme.scroll_indicator, &theme.scroll_indicator_metrics);
        node.set_if_neq(Node {
            display: span.map_or(Display::None, |_| Display::Flex),
            ..track_node(metrics, axis, end)
        });
        bg.set_if_neq(BackgroundColor(style.track));

        for child in children {
            let Ok((mut node, mut bg)) = self.thumbs.get_mut(*child) else {
                continue;
            };
            bg.set_if_neq(BackgroundColor(style.thumb));
            if let Some(span) = span {
                node.set_if_neq(thumb_node(metrics, axis, span));
            }
        }
    }
}

fn track_node(metrics: &ScrollIndicatorMetrics, axis: ScrollIndicatorAxis, end: f32) -> Node {
    let (width, inset, end) = (px(metrics.width), px(metrics.inset), px(end));
    let node = Node {
        position_type: PositionType::Absolute,
        border_radius: BorderRadius::all(px(metrics.width / 2.0)),
        ..default()
    };
    match axis {
        ScrollIndicatorAxis::Vertical => Node {
            width,
            right: inset,
            top: inset,
            bottom: end,
            ..node
        },
        ScrollIndicatorAxis::Horizontal => Node {
            height: width,
            bottom: inset,
            left: inset,
            right: end,
            ..node
        },
    }
}

fn thumb_node(
    metrics: &ScrollIndicatorMetrics,
    axis: ScrollIndicatorAxis,
    span: ThumbSpan,
) -> Node {
    let (start, length) = (px(span.start), px(span.length));
    let node = Node {
        position_type: PositionType::Absolute,
        border_radius: BorderRadius::all(px(metrics.width / 2.0)),
        ..default()
    };
    match axis {
        ScrollIndicatorAxis::Vertical => Node {
            left: px(0),
            width: percent(100),
            top: start,
            height: length,
            ..node
        },
        ScrollIndicatorAxis::Horizontal => Node {
            top: px(0),
            height: percent(100),
            left: start,
            width: length,
            ..node
        },
    }
}
