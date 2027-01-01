use super::{
    components::{
        Blocked, CellExtras, CellsOf, GridCell, GridCellContent, GridContents, GridLayout, ItemGrid,
    },
    content::fill_cell,
    image::ImageFit,
    navigate::GridCursor,
    selection::{ChosenCells, SelectionMode},
};
use bevy::{
    ecs::query::QueryData,
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    ui::Selected,
};

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct GridRow {
    entity: Entity,
    contents: &'static GridContents,
    layout: &'static GridLayout,
    fit: &'static ImageFit,
    extras: &'static CellExtras,
    cursor: &'static mut GridCursor,
}

/// Brings the cells of each grid whose items changed in line with them. The cells that are there already are kept, so
/// that the focus, the hover and what the app put on them stay.
pub(super) fn sync_cells(
    mut grids: Query<GridRow, (With<ItemGrid>, Changed<GridContents>)>,
    cells: CellsOf,
    mut focus: Option<ResMut<InputFocus>>,
    mut commands: Commands,
) {
    for mut grid in &mut grids {
        let Some(holder) = cells.holder(grid.entity) else {
            continue;
        };
        let cells = cells.all(grid.entity);
        let items = &grid.contents.items;
        let count = grid.layout.rows_for(items.len()) * grid.layout.columns;

        for index in 0..count {
            let cell = cells
                .get(index)
                .copied()
                .unwrap_or_else(|| spawn_cell(&mut commands, holder, index, grid.extras));
            let content = items.get(index).cloned().unwrap_or_default();
            commands.entity(cell).queue(fill_cell(content, *grid.fit));
        }
        let last = count - 1;
        if grid.cursor.index > last {
            grid.cursor.index = last;
        }
        let surplus = cells.get(count..).unwrap_or_default();
        if let Some(focus) = &mut focus {
            leave_surplus(focus, surplus, cells.get(last));
        }
        for cell in surplus {
            commands.entity(*cell).despawn();
        }
    }
}

fn leave_surplus(focus: &mut InputFocus, surplus: &[Entity], last: Option<&Entity>) {
    if focus
        .get()
        .is_some_and(|focused| surplus.contains(&focused))
        && let Some(last) = last
    {
        focus.set(*last, FocusCause::Navigated);
    }
}

fn spawn_cell(
    commands: &mut Commands,
    holder: Entity,
    index: usize,
    extras: &CellExtras,
) -> Entity {
    let mut cell = commands.spawn((
        GridCell { index },
        ChildOf(holder),
        children![GridCellContent],
    ));
    for extra in extras.spawners.iter().cloned() {
        cell.queue(move |mut cell: EntityWorldMut| extra(&mut cell));
    }
    cell.id()
}

type ChangedSelections<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static SelectionMode, &'static ChosenCells),
    (
        With<ItemGrid>,
        Or<(Changed<SelectionMode>, Changed<ChosenCells>)>,
    ),
>;

/// Marks the cells as `Selected` or [`Blocked`]. A change of the items is a change of [`ChosenCells`] too, so new cells
/// are marked as well.
pub(super) fn sync_selection(grids: ChangedSelections, cells: CellsOf, mut commands: Commands) {
    for (grid, mode, chosen) in &grids {
        let full = mode.is_full(chosen.0.len());
        for (index, cell) in cells.all(grid).iter().enumerate() {
            let mut cell = commands.entity(*cell);
            if chosen.0.contains(&index) {
                cell.insert_if_new(Selected).remove::<Blocked>();
            } else if full {
                cell.insert_if_new(Blocked).remove::<Selected>();
            } else {
                cell.remove::<(Selected, Blocked)>();
            }
        }
    }
}
