use super::{
    image::ImageFit,
    item::CellContent,
    navigate::{GridCursor, GridNavigation},
    selection::{ChosenCells, SelectionMode},
    tracks::Tracks,
};
use crate::common::{
    focus::{FocusTarget, hidden_outline},
    picking::pass_through,
    spawner::BundleSpawner,
};
use bevy::{
    ecs::system::SystemParam,
    input_focus::tab_navigation::TabIndex,
    picking::hover::PickingInteraction,
    prelude::*,
    ui::Selectable,
    ui_widgets::{Button, ScrollArea},
};

/// A themed grid of cells of one size, such as an item box.
///
/// To change the items, insert [`GridItems`](super::GridItems) on this entity.
///
/// A press on an item emits `ValueChange<GridSelection<V>>` (`V` is the type of the keys) with this entity as
/// `source`, and the app applies it by inserting the [`GridSelection`](super::GridSelection) it carries. What can be
/// chosen is up to the [`SelectionMode`]. Empty and disabled cells cannot.
///
/// Tab goes to one cell, and the arrow keys, Home, End, PageUp and PageDown go on from there: see [`GridNavigation`].
///
/// Insert `InteractionDisabled` on this entity to disable the whole grid. The wheel still scrolls it.
///
/// **Size.** The frame is as large as its cells need. Where its parent has less room it gets smaller, and the cells
/// scroll; they never change their size. A parent that grows with its content sets no limit: give that parent a size,
/// or the grid a [`frame_height`](super::ItemGridBuilder::frame_height).
///
/// The crate writes the size, the border and the corners of this node, so place the grid through its parent.
#[derive(Component)]
#[require(
    GridContents,
    GridLayout,
    ImageFit,
    CellExtras,
    SelectionMode,
    ChosenCells,
    GridCursor,
    GridNavigation,
    Tracks,
    BackgroundColor = BackgroundColor(Color::NONE),
    BorderColor = BorderColor::all(Color::NONE),
    Node = frame_node()
)]
pub struct ItemGrid;

/// `None` takes the theme's size.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct GridLayout {
    pub(crate) columns: usize,
    /// At least; items that do not fit add rows.
    pub(crate) rows: usize,
    pub(crate) cell_size: Option<Vec2>,
    pub(crate) gap: Option<f32>,
    pub(crate) frame_width: Option<Val>,
    pub(crate) frame_height: Option<Val>,
}

impl Default for GridLayout {
    fn default() -> Self {
        Self {
            columns: 1,
            rows: 1,
            cell_size: None,
            gap: None,
            frame_width: None,
            frame_height: None,
        }
    }
}

impl GridLayout {
    pub(crate) fn rows_for(&self, items: usize) -> usize {
        items.div_ceil(self.columns).max(self.rows)
    }
}

/// [`GridItems`](super::GridItems) without the keys, so that the systems do not depend on their type.
#[derive(Component, Default)]
pub(crate) struct GridContents {
    pub(crate) items: Vec<CellContent>,
}

#[derive(Component, Default)]
pub(crate) struct CellExtras {
    pub(crate) spawners: Vec<BundleSpawner>,
}

#[derive(Component, Clone, Copy, Default)]
#[require(ScrollArea, Node = area_node())]
pub(crate) struct GridArea;

/// The parent of the cells, in their order. It covers the whole [`GridArea`], so that no wheel turn reaches the area
/// without passing here first (see `route_wheel`).
#[derive(Component, Clone, Copy, Default)]
#[require(Node)]
pub(crate) struct GridCells;

/// One cell of an [`ItemGrid`]. It stays when the items change; only what is in it is replaced.
#[derive(Component, Clone, Copy, Debug)]
#[require(
    Button,
    Selectable,
    CellKind,
    ImageTint,
    FocusTarget,
    TabIndex(-1),
    PickingInteraction,
    Outline = hidden_outline(),
    BackgroundColor = BackgroundColor(Color::NONE),
    BorderColor = BorderColor::all(Color::NONE),
    Node = cell_node()
)]
pub struct GridCell {
    pub(crate) index: usize,
}

impl GridCell {
    /// Counted row by row from the top left.
    pub fn index(&self) -> usize {
        self.index
    }
}

/// Inserted again with every new content, also when it is the same: that has the content painted.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CellKind {
    #[default]
    Empty,
    Item,
}

/// On a cell that is not chosen while the selection is full.
#[derive(Component)]
pub(crate) struct Blocked;

/// On a cell: the color for the image in it, as the theme has it for the state of the cell.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ImageTint(pub(crate) Color);

/// Holds what is replaced when the items change. Other children of the cell (a tooltip on screen, what the app added)
/// stay.
#[derive(Component, Clone, Copy, Default)]
#[require(Pickable = pass_through(), Node = content_node())]
pub(crate) struct GridCellContent;

#[derive(Component, Clone, Copy, Default)]
#[require(TextShadow)]
pub(crate) struct GridCount;

/// On a cell: its `Tooltip` came with the item and goes with it, unlike one the app added.
#[derive(Component)]
pub(crate) struct ManagedTooltip;

#[derive(SystemParam)]
pub(crate) struct CellsOf<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    holders: Query<'w, 's, (), With<GridCells>>,
}

impl CellsOf<'_, '_> {
    /// The [`GridCells`] of `grid`.
    pub(crate) fn holder(&self, grid: Entity) -> Option<Entity> {
        self.children
            .iter_descendants(grid)
            .find(|part| self.holders.contains(*part))
    }

    /// By index.
    pub(crate) fn all(&self, grid: Entity) -> &[Entity] {
        self.holder(grid)
            .and_then(|holder| self.children.get(holder).ok())
            .map_or(&[], |cells| cells)
    }
}

fn frame_node() -> Node {
    Node {
        max_width: percent(100),
        max_height: percent(100),
        min_width: px(0),
        min_height: px(0),
        flex_shrink: 1.0,
        ..default()
    }
}

fn area_node() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        min_width: px(0),
        min_height: px(0),
        overflow: Overflow::scroll(),
        ..default()
    }
}

fn cell_node() -> Node {
    Node {
        // Content that is too large must not make the cell larger.
        min_width: px(0),
        min_height: px(0),
        ..default()
    }
}

fn content_node() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_those_asked_for_until_the_items_need_more() {
        let layout = GridLayout {
            columns: 8,
            rows: 4,
            ..default()
        };
        assert_eq!(layout.rows_for(0), 4);
        assert_eq!(layout.rows_for(32), 4);
        assert_eq!(layout.rows_for(33), 5);
        assert_eq!(layout.rows_for(50), 7);
    }
}
