//! Which cells can be used, and how the keyboard gets to them.

use super::{
    components::{CellsOf, GridContents, ItemGrid},
    navigate::{GridCursor, GridNavigation},
};
use crate::common::style_targets::{drain_removed, pick_targets};
use bevy::{
    ecs::{query::QueryData, system::SystemParam},
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui::{InteractionDisabled, auto_directional_navigation::AutoDirectionalNavigation},
};

/// The grids whose cells have to be looked at again.
#[derive(SystemParam)]
pub(super) struct ChangedGrids<'w, 's> {
    changed: ChangedAccess<'w, 's>,
    grids: Query<'w, 's, (), With<ItemGrid>>,
    enabled: RemovedComponents<'w, 's, InteractionDisabled>,
}

type ChangedAccess<'w, 's> = Query<
    'w,
    's,
    Entity,
    (
        With<ItemGrid>,
        Or<(
            Changed<GridContents>,
            Changed<GridCursor>,
            Changed<GridNavigation>,
            Added<InteractionDisabled>,
        )>,
    ),
>;

impl ChangedGrids<'_, '_> {
    fn collect(&mut self) -> Vec<Entity> {
        let enabled = drain_removed(&mut self.enabled)
            .into_iter()
            .filter(|entity| self.grids.contains(*entity));
        pick_targets(false, [], self.changed.iter(), enabled, [])
    }
}

#[derive(QueryData)]
pub(super) struct AccessRow {
    contents: &'static GridContents,
    cursor: &'static GridCursor,
    navigation: &'static GridNavigation,
    disabled: Has<InteractionDisabled>,
}

/// A cell is disabled with its item or with the whole grid. An enabled grid has one tab stop, the cell of its cursor.
/// Disabled cells can still get the focus there, so that the arrows do not skip places and their tooltips can be read.
pub(super) fn sync_access(
    mut changed: ChangedGrids,
    grids: Query<AccessRow>,
    cells: CellsOf,
    mut commands: Commands,
) {
    for entity in changed.collect() {
        let Ok(grid) = grids.get(entity) else {
            continue;
        };
        let by_app = *grid.navigation == GridNavigation::App && !grid.disabled;
        for (index, cell) in cells.all(entity).iter().enumerate() {
            let item = grid.contents.items.get(index);
            let disabled = grid.disabled || item.is_some_and(|item| item.disabled);
            let is_stop = index == grid.cursor.index && !grid.disabled;

            let mut cell = commands.entity(*cell);
            cell.insert(TabIndex(if is_stop { 0 } else { -1 }));
            if disabled {
                cell.insert_if_new(InteractionDisabled);
            } else {
                cell.remove::<InteractionDisabled>();
            }
            if by_app {
                cell.insert_if_new(AutoDirectionalNavigation::default());
            } else {
                cell.remove::<AutoDirectionalNavigation>();
            }
        }
    }
}
