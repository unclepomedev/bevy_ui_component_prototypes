use crate::common::picking::pass_through;
use bevy::{
    ecs::spawn::{Spawn, SpawnRelated},
    picking::Pickable,
    prelude::*,
};

/// The mark at an edge of a scroll area that shows where the visible part is among the content.
///
/// Spawn it with [`scroll_indicator`] or [`horizontal_scroll_indicator`] as a sibling of the entity that has
/// `ScrollArea`, in a node that is as large as the area. An area that scrolls both ways takes one of each.
/// It is shown only while there is something to scroll, and lets the pointer through.
#[derive(Component, Clone, Copy, Default)]
#[require(
    ScrollIndicatorAxis,
    Pickable = pass_through(),
    BackgroundColor = BackgroundColor(Color::NONE),
    Node = Node { display: Display::None, ..default() }
)]
pub struct ScrollIndicator;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollIndicatorAxis {
    /// At the right edge.
    #[default]
    Vertical,
    /// At the bottom edge.
    Horizontal,
}

impl ScrollIndicatorAxis {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Vertical => Self::Horizontal,
            Self::Horizontal => Self::Vertical,
        }
    }

    pub(crate) fn along(self, size: Vec2) -> f32 {
        match self {
            Self::Vertical => size.y,
            Self::Horizontal => size.x,
        }
    }
}

#[derive(Component, Clone, Copy, Default)]
#[require(
    Node,
    Pickable = pass_through(),
    BackgroundColor = BackgroundColor(Color::NONE)
)]
pub(crate) struct ScrollIndicatorThumb;

/// A vertical [`ScrollIndicator`].
pub fn scroll_indicator() -> impl Bundle {
    indicator(ScrollIndicatorAxis::Vertical)
}

/// A horizontal [`ScrollIndicator`].
pub fn horizontal_scroll_indicator() -> impl Bundle {
    indicator(ScrollIndicatorAxis::Horizontal)
}

fn indicator(axis: ScrollIndicatorAxis) -> impl Bundle {
    (
        ScrollIndicator,
        axis,
        Children::spawn(Spawn(ScrollIndicatorThumb)),
    )
}
