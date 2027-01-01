use super::{components::GridLayout, style::ItemGridMetrics};
use bevy::prelude::*;

/// On a grid: the places of its cells, in logical pixels from the top left of `GridCells`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tracks {
    pub(crate) columns: usize,
    pub(crate) rows: usize,
    pub(crate) cell: Vec2,
    pub(crate) gap: f32,
    pub(crate) padding: f32,
}

impl Tracks {
    pub(crate) fn new(layout: &GridLayout, items: usize, metrics: &ItemGridMetrics) -> Self {
        Self {
            columns: layout.columns,
            rows: layout.rows_for(items),
            cell: layout.cell_size.unwrap_or(metrics.cell_size),
            gap: layout.gap.unwrap_or(metrics.gap),
            padding: metrics.padding,
        }
    }

    pub(crate) fn size(&self) -> Vec2 {
        let count = Vec2::new(self.columns as f32, self.rows as f32);
        count * self.cell + (count - 1.0) * self.gap + 2.0 * self.padding
    }

    pub(crate) fn node(&self) -> Node {
        let size = self.size();
        Node {
            display: Display::Grid,
            width: px(size.x),
            height: px(size.y),
            // `GridCells` has to cover the area also when the frame is larger than the cells.
            min_width: percent(100),
            min_height: percent(100),
            flex_shrink: 0.0,
            padding: UiRect::all(px(self.padding)),
            column_gap: px(self.gap),
            row_gap: px(self.gap),
            grid_template_columns: RepeatedGridTrack::px(
                u16::try_from(self.columns).unwrap_or(u16::MAX),
                self.cell.x,
            ),
            grid_auto_rows: GridTrack::px(self.cell.y),
            ..default()
        }
    }

    /// How many whole rows fit in `height`: at least one, and at most all of them.
    pub(crate) fn rows_in(&self, height: f32) -> usize {
        let inside = height - 2.0 * self.padding + self.gap;
        let fitting = (inside / (self.cell.y + self.gap)).floor().max(1.0) as usize;
        fitting.min(self.rows)
    }

    /// The offset nearest to `offset` at which an area of the size `visible` shows the whole cell at `index`.
    pub(crate) fn reveal(&self, index: usize, visible: Vec2, offset: Vec2) -> Vec2 {
        let at = Vec2::new((index % self.columns) as f32, (index / self.columns) as f32);
        // With the padding around it, where the focus ring is drawn and the scroll indicators are.
        let start = at * (self.cell + self.gap);
        let end = start + self.cell + 2.0 * self.padding;
        // In an area that is too small, the top left of the cell goes first.
        offset.max(end - visible).min(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cells start at 3, 71, 139, ... from the left and at 3, 39, 75, ... from the top.
    const TRACKS: Tracks = Tracks {
        columns: 8,
        rows: 4,
        cell: Vec2::new(64.0, 32.0),
        gap: 4.0,
        padding: 3.0,
    };

    #[test]
    fn the_gap_is_only_between_cells() {
        assert_eq!(TRACKS.size(), Vec2::new(546.0, 146.0));
        let one = Tracks {
            columns: 1,
            rows: 1,
            ..TRACKS
        };
        assert_eq!(one.size(), Vec2::new(70.0, 38.0));
    }

    #[test]
    fn only_whole_rows_fit() {
        assert_eq!(TRACKS.rows_in(146.0), 4);
        assert_eq!(TRACKS.rows_in(145.0), 3);
        assert_eq!(TRACKS.rows_in(10.0), 1);
        assert_eq!(TRACKS.rows_in(0.0), 1);
        assert_eq!(TRACKS.rows_in(1000.0), 4);
    }

    #[test]
    fn a_cell_in_view_does_not_scroll() {
        let visible = Vec2::new(210.0, 110.0);
        let offset = Vec2::new(40.0, 30.0);
        assert_eq!(TRACKS.reveal(9, visible, offset), offset);
    }

    #[test]
    fn a_cell_out_of_view_comes_in_with_its_padding_and_no_further() {
        let visible = Vec2::new(210.0, 74.0);
        // The cell at column 7 and row 3 ends at 543 x 143.
        let end = TRACKS.reveal(31, visible, Vec2::ZERO);
        assert_eq!(end, Vec2::new(546.0, 146.0) - visible);
        // The cell at column 1 and row 1 starts at 71 x 39.
        assert_eq!(TRACKS.reveal(9, visible, end), Vec2::new(68.0, 36.0));
        assert_eq!(TRACKS.reveal(0, visible, end), Vec2::ZERO);
    }

    #[test]
    fn a_cell_larger_than_the_area_shows_its_top_left() {
        let visible = Vec2::splat(20.0);
        for offset in [Vec2::ZERO, Vec2::splat(500.0)] {
            assert_eq!(TRACKS.reveal(9, visible, offset), Vec2::new(68.0, 36.0));
        }
    }
}
