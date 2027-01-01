use super::{
    components::{CellExtras, GridArea, GridCells, GridLayout, ItemGrid},
    image::ImageFit,
    item::{GridItem, GridItems},
    navigate::GridNavigation,
    selection::{GridSelection, SelectionMode},
};
use crate::{
    common::{ValueKey, spawner::spawner},
    scroll_indicator::{horizontal_scroll_indicator, scroll_indicator},
};
use bevy::{
    ecs::{relationship::RelatedSpawner, spawn::SpawnWith},
    prelude::*,
};

/// Starts an [`ItemGrid`] of one cell.
pub fn item_grid<V: ValueKey>() -> ItemGridBuilder<V> {
    ItemGridBuilder {
        layout: GridLayout::default(),
        fit: ImageFit::default(),
        items: Vec::new(),
        mode: SelectionMode::default(),
        navigation: GridNavigation::default(),
        selected: Vec::new(),
        extras: CellExtras::default(),
    }
}

pub struct ItemGridBuilder<V: ValueKey> {
    layout: GridLayout,
    fit: ImageFit,
    items: Vec<GridItem<V>>,
    mode: SelectionMode,
    navigation: GridNavigation,
    selected: Vec<V>,
    extras: CellExtras,
}

impl<V: ValueKey> ItemGridBuilder<V> {
    /// How many cells there are, not how many are shown at once: that depends on the room the grid has.
    /// Items that do not fit add rows.
    pub fn grid(mut self, columns: usize, rows: usize) -> Self {
        // `RepeatedGridTrack` counts in `u16`.
        self.layout.columns = columns.clamp(1, u16::MAX.into());
        self.layout.rows = rows.max(1);
        self
    }

    /// In logical pixels, with the border of the cell. The theme's when not given.
    pub fn cell_size(mut self, width: f32, height: f32) -> Self {
        self.layout.cell_size = Some(Vec2::new(width.max(0.0), height.max(0.0)));
        self
    }

    /// In logical pixels. The theme's when not given.
    pub fn gap(mut self, gap: f32) -> Self {
        self.layout.gap = Some(gap.max(0.0));
        self
    }

    /// Replaces the width the cells need. The frame still stays within its parent.
    pub fn frame_width(mut self, width: Val) -> Self {
        self.layout.frame_width = Some(width);
        self
    }

    /// Replaces the height the cells need. The frame still stays within its parent.
    pub fn frame_height(mut self, height: Val) -> Self {
        self.layout.frame_height = Some(height);
        self
    }

    pub fn image_fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn item(mut self, item: GridItem<V>) -> Self {
        self.items.push(item);
        self
    }

    /// Adds to the items given so far. Once the grid is spawned, change them by inserting [`GridItems`].
    pub fn items(mut self, items: impl IntoIterator<Item = GridItem<V>>) -> Self {
        self.items.extend(items);
        self
    }

    /// One item can be chosen. This is the default.
    pub fn select_one(self) -> Self {
        self.mode(SelectionMode::Single { required: false })
    }

    /// Like [`select_one`](Self::select_one), but the chosen item cannot be taken out. Nothing is chosen at first
    /// unless [`selected`](Self::selected) says so.
    pub fn select_one_required(self) -> Self {
        self.mode(SelectionMode::Single { required: true })
    }

    /// `max` is at least one. At the limit, a press on another item sends [`SelectionRefused`](super::SelectionRefused).
    pub fn select_up_to(self, max: usize) -> Self {
        self.mode(SelectionMode::Multiple { max: Some(max) })
    }

    pub fn select_any(self) -> Self {
        self.mode(SelectionMode::Multiple { max: None })
    }

    /// A press on an item sends [`GridItemActivated`](super::GridItemActivated) instead of choosing it.
    pub fn no_selection(self) -> Self {
        self.mode(SelectionMode::None)
    }

    fn mode(mut self, mode: SelectionMode) -> Self {
        self.mode = mode;
        self
    }

    /// The items chosen at first. Later changes are the app's to apply.
    pub fn selected(mut self, keys: impl IntoIterator<Item = V>) -> Self {
        self.selected = keys.into_iter().collect();
        self
    }

    pub fn navigation(mut self, navigation: GridNavigation) -> Self {
        self.navigation = navigation;
        self
    }

    /// Adds `bundle` to the entity of every cell. Can be called more than once.
    /// The bundle must not change the hierarchy (e.g. `ChildOf`): the grid owns its cells.
    pub fn cell_bundle(mut self, bundle: impl Bundle + Clone) -> Self {
        self.extras.spawners.push(spawner(bundle));
        self
    }

    pub fn build(self) -> impl Bundle {
        (
            ItemGrid,
            self.layout,
            self.fit,
            self.extras,
            self.mode,
            self.navigation,
            GridItems(self.items),
            GridSelection {
                keys: self.selected,
            },
            Children::spawn(SpawnWith(|parent: &mut RelatedSpawner<ChildOf>| {
                parent.spawn(GridArea).with_children(|area| {
                    area.spawn(GridCells);
                });
                parent.spawn(scroll_indicator());
                parent.spawn(horizontal_scroll_indicator());
            })),
        )
    }
}
