use crate::{common::picking::pass_through, typewriter::Passage};
use bevy::{picking::Pickable, prelude::*};
use serde::Deserialize;

/// The root of a text box. Build one with [`text_box`](super::text_box).
/// Clicks pass through the box, so that they reach the [`TextBoxClickArea`] behind it.
#[derive(Component)]
#[require(
    Speaker,
    Passage,
    Node,
    BackgroundColor,
    BorderColor,
    Pickable = pass_through()
)]
pub struct TextBox;

/// Who is speaking. `None` leaves the name line blank.
#[derive(Component, Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(transparent)]
pub struct Speaker {
    pub name: Option<String>,
}

impl Speaker {
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
        }
    }
}

/// A click on this advances the text box. See [`text_box_click_area`].
#[derive(Component, Clone, Copy, Default)]
pub struct TextBoxClickArea;

/// An unseen node that covers its parent and advances the text box when clicked.
/// Spawn it before the text box and the other widgets, so that it is behind them: a button in front of it takes its own clicks.
pub fn text_box_click_area() -> impl Bundle {
    (
        TextBoxClickArea,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
    )
}

/// The name of the speaker.
#[derive(Component)]
pub(crate) struct TextBoxName;

/// The text that holds the spans of the passage.
#[derive(Component)]
pub(crate) struct TextBoxBody;

/// Half of a run: what is shown of it, or the unseen rest. The rest is laid out too, so that
/// lines do not rewrap while the passage is typed.
#[derive(Component, Clone, Copy)]
pub(crate) struct RunSpan {
    /// The [`TextBox`] this span belongs to.
    pub(crate) text_box: Entity,
    pub(crate) run: usize,
    pub(crate) shown: bool,
}
