use super::{
    components::{ScrollIndicator, ScrollIndicatorAxis},
    paint::IndicatorPainter,
    style::ScrollIndicatorMetrics,
    thumb::{ThumbSpan, thumb},
};
use crate::common::theme_lookup::ThemeLookup;
use bevy::{
    prelude::*,
    ui::{ScrollPosition, UiSystems},
    ui_widgets::ScrollArea,
};

pub(crate) struct ScrollIndicatorStylePlugin;
impl Plugin for ScrollIndicatorStylePlugin {
    fn build(&self, app: &mut App) {
        // Before the layout: the offset is the current one, and the sizes are those of the last layout.
        app.add_systems(PostUpdate, sync_scroll_indicator.before(UiSystems::Prepare));
    }
}

type Areas<'w, 's> =
    Query<'w, 's, (&'static ComputedNode, Option<&'static ScrollPosition>), With<ScrollArea>>;

fn sync_scroll_indicator(
    lookup: ThemeLookup,
    indicators: Query<(Entity, &ChildOf), With<ScrollIndicator>>,
    axes: Query<&ScrollIndicatorAxis>,
    children: Query<&Children>,
    areas: Areas,
    mut painter: IndicatorPainter,
) {
    for (indicator, parent) in &indicators {
        let (Ok(&axis), Ok(siblings)) = (axes.get(indicator), children.get(parent.parent())) else {
            continue;
        };
        let Some(view) = siblings.iter().find_map(|entity| areas.get(entity).ok()) else {
            continue;
        };
        let view = View::new(view);
        let other = axis.other();
        let crossing =
            view.overflows(other) && siblings.iter().any(|entity| axes.get(entity) == Ok(&other));

        let theme = lookup.for_entity(indicator);
        let metrics = &theme.scroll_indicator_metrics;
        let end = end_of_track(metrics, crossing);
        let span = view.thumb(axis, metrics.inset + end);
        painter.paint(indicator, theme, end, span);
    }
}

/// Two indicators that are both shown stop short of the corner, where they would cross.
fn end_of_track(metrics: &ScrollIndicatorMetrics, crossing: bool) -> f32 {
    if crossing {
        2.0 * metrics.inset + metrics.width
    } else {
        metrics.inset
    }
}

/// What a scroll area shows of its content, in logical pixels.
struct View {
    visible: Vec2,
    content: Vec2,
    offset: Vec2,
}

impl View {
    fn new((node, scroll): (&ComputedNode, Option<&ScrollPosition>)) -> Self {
        Self {
            visible: node.size() * node.inverse_scale_factor,
            content: node.content_size() * node.inverse_scale_factor,
            offset: scroll.map_or(Vec2::ZERO, |scroll| scroll.0),
        }
    }

    fn overflows(&self, axis: ScrollIndicatorAxis) -> bool {
        axis.along(self.content) > axis.along(self.visible)
    }

    /// The thumb on a track that is `margins` shorter than the area.
    fn thumb(&self, axis: ScrollIndicatorAxis, margins: f32) -> Option<ThumbSpan> {
        let visible = axis.along(self.visible);
        thumb(
            visible - margins,
            visible,
            axis.along(self.content),
            axis.along(self.offset),
        )
    }
}
