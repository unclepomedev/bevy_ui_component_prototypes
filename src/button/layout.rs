use super::style::{ButtonMetrics, ButtonShape};
use crate::common::layout::{self, write_changed};
use bevy::prelude::*;

/// The layout of a button: what the size and the shape decide.
pub(crate) fn button_node(metrics: &ButtonMetrics, shape: &ButtonShape) -> Node {
    Node {
        width: metrics.width,
        height: metrics.height,
        padding: metrics.padding,
        column_gap: metrics.column_gap,
        border: UiRect::all(Val::Px(shape.border_width)),
        border_radius: BorderRadius::all(Val::Px(shape.radius)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..layout::row_center()
    }
}

/// Writes the width that `button_node` decides, only where it changed; `Val::Auto` means no say.
///
/// Apart from `write_button_layout` because the select trigger shares that one and keeps a width of its own.
pub(crate) fn write_button_width(node: &mut Mut<Node>, want: &Node) {
    if want.width != Val::Auto {
        write_changed!(node, want, width);
    }
}

/// Writes what `button_node` decides, only where it changed.
pub(crate) fn write_button_layout(node: &mut Mut<Node>, want: &Node) {
    write_changed!(
        node,
        want,
        height,
        padding,
        column_gap,
        border,
        border_radius
    );
}
