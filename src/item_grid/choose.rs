use super::{
    components::{CellKind, GridCell},
    item::{GridItem, GridItems},
    selection::{ChosenCells, GridSelection, Press, SelectionMode},
};
use crate::common::ValueKey;
use bevy::{
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{Activate, ValueChange},
};

/// An item was pressed in a grid with [`SelectionMode::None`].
#[derive(EntityEvent, Clone, Debug)]
pub struct GridItemActivated<V: ValueKey> {
    #[event_target]
    pub grid: Entity,
    pub cell: Entity,
    pub key: V,
}

/// An item was pressed, but as many as [`SelectionMode::Multiple`] allows are chosen already.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct SelectionRefused {
    #[event_target]
    pub grid: Entity,
    pub cell: Entity,
}

/// Applies the selection that a grid with keys of type `V` asks for. Add it as an observer to let the grid update
/// itself, instead of applying the requests in the app.
pub fn item_grid_self_update<V: ValueKey>(
    change: On<ValueChange<GridSelection<V>>>,
    mut commands: Commands,
) {
    commands.entity(change.source).insert(change.value.clone());
}

/// Sends the events that carry keys. Plain functions, as the systems do not know the type of the keys.
#[derive(Component, Clone, Copy)]
pub(crate) struct GridRequests {
    select: fn(EntityWorldMut, Vec<usize>),
    activate: fn(EntityWorldMut, usize, Entity),
}

impl GridRequests {
    pub(super) fn of<V: ValueKey>() -> Self {
        Self {
            select: request_selection::<V>,
            activate: send_activated::<V>,
        }
    }

    fn select(self, commands: &mut Commands, grid: Entity, cells: Vec<usize>) {
        commands
            .entity(grid)
            .queue(move |grid: EntityWorldMut| (self.select)(grid, cells));
    }

    fn activate(self, commands: &mut Commands, grid: Entity, index: usize, cell: Entity) {
        commands
            .entity(grid)
            .queue(move |grid: EntityWorldMut| (self.activate)(grid, index, cell));
    }
}

fn key_at<V: ValueKey>(grid: &EntityWorldMut, index: usize) -> Option<V> {
    let GridItems(items) = grid.get::<GridItems<V>>()?;
    items.get(index).and_then(GridItem::key).cloned()
}

fn request_selection<V: ValueKey>(grid: EntityWorldMut, cells: Vec<usize>) {
    let keys = cells
        .into_iter()
        .filter_map(|index| key_at::<V>(&grid, index))
        .collect();
    let source = grid.id();
    grid.into_world_mut().trigger(ValueChange {
        source,
        value: GridSelection { keys },
        is_final: true,
    });
}

fn send_activated<V: ValueKey>(entity: EntityWorldMut, index: usize, cell: Entity) {
    let Some(key) = key_at::<V>(&entity, index) else {
        return;
    };
    let grid = entity.id();
    entity
        .into_world_mut()
        .trigger(GridItemActivated { grid, cell, key });
}

type Grids<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static SelectionMode,
        &'static ChosenCells,
        &'static GridRequests,
    ),
    // The cells of a grid that was just disabled are not disabled yet.
    Without<InteractionDisabled>,
>;

pub(super) fn on_activate(
    activate: On<Activate>,
    cells: Query<(&GridCell, &CellKind, Has<InteractionDisabled>)>,
    parents: Query<&ChildOf>,
    grids: Grids,
    mut commands: Commands,
) {
    let cell = activate.entity;
    let Ok((&GridCell { index }, CellKind::Item, false)) = cells.get(cell) else {
        return;
    };
    let Some((grid, mode, chosen, &requests)) = parents
        .iter_ancestors(cell)
        .find_map(|ancestor| grids.get(ancestor).ok())
    else {
        return;
    };
    match mode.press(&chosen.0, index) {
        Press::Nothing => {}
        Press::Refuse => commands.trigger(SelectionRefused { grid, cell }),
        Press::Select(cells) => requests.select(&mut commands, grid, cells),
        Press::Activate => requests.activate(&mut commands, grid, index, cell),
    }
}
