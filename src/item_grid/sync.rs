use super::{
    components::{
        CellExtras, GridCell, GridCellContent, GridCells, GridContents, GridLayout, ItemGrid,
    },
    content::fill_cell,
    image::ImageFit,
};
use bevy::{ecs::query::QueryData, prelude::*};

#[derive(QueryData)]
pub(super) struct GridRow {
    entity: Entity,
    contents: &'static GridContents,
    layout: &'static GridLayout,
    fit: &'static ImageFit,
    extras: &'static CellExtras,
}

/// Brings the cells of each grid whose items changed in line with them. The cells that are there already are kept, so
/// that the hover and what the app put on them stay.
pub(super) fn sync_cells(
    grids: Query<GridRow, (With<ItemGrid>, Changed<GridContents>)>,
    children: Query<&Children>,
    holders: Query<(), With<GridCells>>,
    mut commands: Commands,
) {
    for grid in &grids {
        let Some(holder) = children
            .iter_descendants(grid.entity)
            .find(|part| holders.contains(*part))
        else {
            continue;
        };
        let cells = children.get(holder).map_or(&[][..], |cells| cells);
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
        for surplus in cells.iter().skip(count) {
            commands.entity(*surplus).despawn();
        }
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
