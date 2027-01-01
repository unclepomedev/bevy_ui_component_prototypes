use super::{
    components::{CellsOf, GridArea, GridCell, ItemGrid},
    tracks::Tracks,
};
use bevy::{
    ecs::query::QueryData,
    input::{ButtonState, keyboard::KeyboardInput},
    input_focus::{FocusCause, FocusGained, FocusedInput, InputFocus, InputFocusVisible},
    prelude::*,
    ui::{InteractionDisabled, ScrollPosition},
};

/// The cell that Tab goes to: the one that had the focus last. The crate moves it; to move the focus with it, send
/// [`MoveGridCursor`].
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridCursor {
    pub(crate) index: usize,
}

impl GridCursor {
    /// See [`GridCell::index`].
    pub fn index(&self) -> usize {
        self.index
    }
}

/// Who moves the focus between the cells when an arrow key is pressed.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridNavigation {
    #[default]
    Grid,
    /// The app, with `AutoDirectionalNavigation`, which every cell gets.
    ///
    /// Needed when the app moves the focus with an observer of its own that is not limited to some entities: it sees
    /// the keys of the cells too, and the focus would move twice.
    App,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridMove {
    Left,
    Right,
    Up,
    Down,
    /// To the first cell of the row.
    RowStart,
    /// To the last cell of the row.
    RowEnd,
    /// By as many rows as the frame shows.
    PageUp,
    /// By as many rows as the frame shows.
    PageDown,
}

impl GridMove {
    fn from_key(key: KeyCode) -> Option<Self> {
        Some(match key {
            KeyCode::ArrowLeft => Self::Left,
            KeyCode::ArrowRight => Self::Right,
            KeyCode::ArrowUp => Self::Up,
            KeyCode::ArrowDown => Self::Down,
            KeyCode::Home => Self::RowStart,
            KeyCode::End => Self::RowEnd,
            KeyCode::PageUp => Self::PageUp,
            KeyCode::PageDown => Self::PageDown,
            _ => return None,
        })
    }

    fn is_arrow(self) -> bool {
        matches!(self, Self::Left | Self::Right | Self::Up | Self::Down)
    }

    /// Where the move leads from `index`, or `None` when it leads out of the grid. `page` is in rows.
    fn from(self, index: usize, tracks: &Tracks, page: usize) -> Option<usize> {
        let columns = tracks.columns;
        let (row, column) = (index / columns, index % columns);
        let last_row = tracks.rows - 1;
        let to_row = |row: usize| row * columns + column;
        match self {
            Self::Left => (column > 0).then(|| index - 1),
            Self::Right => (column + 1 < columns).then(|| index + 1),
            Self::Up => (row > 0).then(|| to_row(row - 1)),
            Self::Down => (row < last_row).then(|| to_row(row + 1)),
            Self::RowStart => Some(row * columns),
            Self::RowEnd => Some(row * columns + columns - 1),
            Self::PageUp => (row > 0).then(|| to_row(row.saturating_sub(page))),
            Self::PageDown => (row < last_row).then(|| to_row((row + page).min(last_row))),
        }
    }
}

/// Send this to a grid to move the focus as a key does, from a gamepad for example. While no cell of the grid has the
/// focus, the cell of its [`GridCursor`] gets it instead.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct MoveGridCursor {
    #[event_target]
    pub grid: Entity,
    pub to: GridMove,
}

/// A move led out of the grid, and the focus stayed. The place to turn a page, or to go on to another widget.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct GridEdgeReached {
    #[event_target]
    pub grid: Entity,
    pub to: GridMove,
}

type EnabledGrids<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static GridNavigation),
    (With<ItemGrid>, Without<InteractionDisabled>),
>;

pub(super) fn on_key(
    mut key: On<FocusedInput<KeyboardInput>>,
    cells: Query<(), With<GridCell>>,
    parents: Query<&ChildOf>,
    grids: EnabledGrids,
    mut commands: Commands,
) {
    if key.input.state != ButtonState::Pressed || !cells.contains(key.focused_entity) {
        return;
    }
    let Some(to) = GridMove::from_key(key.input.key_code) else {
        return;
    };
    let Some((grid, navigation)) = parents
        .iter_ancestors(key.focused_entity)
        .find_map(|ancestor| grids.get(ancestor).ok())
    else {
        return;
    };
    if to.is_arrow() && *navigation == GridNavigation::App {
        return;
    }
    key.propagate(false);
    commands.trigger(MoveGridCursor { grid, to });
}

#[derive(QueryData)]
pub(super) struct CursorRow {
    cursor: &'static GridCursor,
    tracks: &'static Tracks,
    children: &'static Children,
}

pub(super) fn on_move(
    request: On<MoveGridCursor>,
    grids: Query<CursorRow, Without<InteractionDisabled>>,
    areas: Query<&ComputedNode, With<GridArea>>,
    cells: CellsOf,
    focus: Option<ResMut<InputFocus>>,
    visible: Option<ResMut<InputFocusVisible>>,
    mut commands: Commands,
) {
    let MoveGridCursor { grid, to } = *request;
    let (Ok(row), Some(mut focus)) = (grids.get(grid), focus) else {
        return;
    };
    if let Some(mut visible) = visible {
        visible.0 = true;
    }
    let cells = cells.all(grid);
    let has_focus = focus.get().is_some_and(|focused| cells.contains(&focused));
    let page = row
        .children
        .iter()
        .find_map(|child| areas.get(child).ok())
        .map_or(1, |area| row.tracks.rows_in(visible_size(area).y));
    let target = if has_focus {
        to.from(row.cursor.index, row.tracks, page)
    } else {
        Some(row.cursor.index)
    };
    match target.and_then(|index| cells.get(index)) {
        Some(cell) => focus.set(*cell, FocusCause::Navigated),
        None => commands.trigger(GridEdgeReached { grid, to }),
    }
}

fn visible_size(area: &ComputedNode) -> Vec2 {
    area.size() * area.inverse_scale_factor
}

/// Moves the cursor to the cell that got the focus, and scrolls to it.
pub(super) fn follow_focus(
    gained: On<FocusGained>,
    cells: Query<&GridCell>,
    parents: Query<&ChildOf>,
    mut grids: Query<(&mut GridCursor, &Tracks, &Children), With<ItemGrid>>,
    mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<GridArea>>,
    visible: Option<Res<InputFocusVisible>>,
) {
    let Ok(&GridCell { index }) = cells.get(gained.entity) else {
        return;
    };
    let grid = parents
        .iter_ancestors(gained.entity)
        .find(|ancestor| grids.contains(*ancestor));
    let Some((mut cursor, tracks, children)) = grid.and_then(|grid| grids.get_mut(grid).ok())
    else {
        return;
    };
    cursor.set_if_neq(GridCursor { index });
    // A press gives the focus too. To scroll then would move the cell away from under the pointer before the release,
    // and there would be no click.
    if !visible.is_some_and(|visible| visible.0) {
        return;
    }
    for child in children {
        if let Ok((node, mut offset)) = areas.get_mut(*child) {
            offset.0 = tracks.reveal(index, visible_size(node), offset.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GridMove::*;

    /// 0  1  2  3
    /// 4  5  6  7
    /// 8  9 10 11
    fn go(to: GridMove, index: usize) -> Option<usize> {
        let tracks = Tracks {
            columns: 4,
            rows: 3,
            ..default()
        };
        to.from(index, &tracks, 2)
    }

    #[test]
    fn an_arrow_goes_to_the_next_cell_and_does_not_wrap() {
        assert_eq!((go(Left, 5), go(Left, 4)), (Some(4), None));
        assert_eq!((go(Right, 6), go(Right, 7)), (Some(7), None));
        assert_eq!((go(Up, 5), go(Up, 1)), (Some(1), None));
        assert_eq!((go(Down, 5), go(Down, 9)), (Some(9), None));
    }

    #[test]
    fn the_ends_of_a_row_never_lead_out() {
        assert_eq!((go(RowStart, 6), go(RowStart, 4)), (Some(4), Some(4)));
        assert_eq!((go(RowEnd, 5), go(RowEnd, 7)), (Some(7), Some(7)));
    }

    #[test]
    fn a_page_stays_in_the_column_and_leads_out_only_from_the_last_row() {
        assert_eq!((go(PageDown, 1), go(PageDown, 5)), (Some(9), Some(9)));
        assert_eq!(go(PageDown, 9), None);
        assert_eq!((go(PageUp, 9), go(PageUp, 5)), (Some(1), Some(1)));
        assert_eq!(go(PageUp, 1), None);
    }

    #[test]
    fn in_a_grid_of_one_cell_every_arrow_leads_out() {
        let tracks = Tracks {
            columns: 1,
            rows: 1,
            ..default()
        };
        for to in [Left, Right, Up, Down, PageUp, PageDown] {
            assert_eq!(to.from(0, &tracks, 1), None);
        }
    }
}
