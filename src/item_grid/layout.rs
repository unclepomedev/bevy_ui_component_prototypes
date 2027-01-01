use super::{
    components::{GridCells, GridContents, GridLayout, ItemGrid},
    style::{GridFrameStyle, ItemGridMetrics},
};
use crate::common::{
    layout::write_changed, style_targets::pick_targets, theme_lookup::ThemeLookup,
};
use bevy::{ecs::query::QueryData, prelude::*};

/// The places of the cells, in logical pixels.
struct Tracks {
    columns: usize,
    rows: usize,
    cell: Vec2,
    gap: f32,
    padding: f32,
}

impl Tracks {
    fn new(layout: &GridLayout, items: usize, metrics: &ItemGridMetrics) -> Self {
        Self {
            columns: layout.columns,
            rows: layout.rows_for(items),
            cell: layout.cell_size.unwrap_or(metrics.cell_size),
            gap: layout.gap.unwrap_or(metrics.gap),
            padding: metrics.padding,
        }
    }

    fn size(&self) -> Vec2 {
        let count = Vec2::new(self.columns as f32, self.rows as f32);
        count * self.cell + (count - 1.0) * self.gap + 2.0 * self.padding
    }

    fn node(&self) -> Node {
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
}

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct FrameRow {
    layout: &'static GridLayout,
    contents: &'static GridContents,
    bg: &'static mut BackgroundColor,
    border: &'static mut BorderColor,
    node: &'static mut Node,
}

pub(super) fn sync_grid_layout(
    mut lookup: ThemeLookup,
    changed: Query<Entity, (With<ItemGrid>, Changed<GridContents>)>,
    all: Query<Entity, With<ItemGrid>>,
    mut frames: Query<FrameRow, With<ItemGrid>>,
    children: Query<&Children>,
    mut holders: Query<&mut Node, (With<GridCells>, Without<ItemGrid>)>,
) {
    let targets = pick_targets(lookup.needs_resync(), all.iter(), changed.iter(), [], []);
    for entity in targets {
        let Ok(mut frame) = frames.get_mut(entity) else {
            continue;
        };
        let theme = lookup.for_entity(entity);
        let items = frame.contents.items.len();
        let tracks = Tracks::new(frame.layout, items, &theme.item_grid_metrics);

        write_frame(&mut frame, tracks.size(), &theme.item_grid.frame);
        let holder = children
            .iter_descendants(entity)
            .find(|part| holders.contains(*part));
        if let Some(mut node) = holder.and_then(|holder| holders.get_mut(holder).ok()) {
            node.set_if_neq(tracks.node());
        }
    }
}

fn write_frame(frame: &mut FrameRowItem, inside: Vec2, style: &GridFrameStyle) {
    let border = style.shape.border_width;
    let size = inside + 2.0 * border;
    let want = Node {
        width: frame.layout.frame_width.unwrap_or(px(size.x)),
        height: frame.layout.frame_height.unwrap_or(px(size.y)),
        border: UiRect::all(px(border)),
        border_radius: BorderRadius::all(px(style.shape.radius)),
        ..default()
    };
    write_changed!(frame.node, want, width, height, border, border_radius);
    frame.bg.set_if_neq(BackgroundColor(style.bg));
    frame.border.set_if_neq(BorderColor::all(style.border));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_is_only_between_cells() {
        let mut tracks = Tracks {
            columns: 8,
            rows: 4,
            cell: Vec2::new(64.0, 32.0),
            gap: 4.0,
            padding: 3.0,
        };
        assert_eq!(tracks.size(), Vec2::new(546.0, 146.0));
        (tracks.columns, tracks.rows) = (1, 1);
        assert_eq!(tracks.size(), Vec2::new(70.0, 38.0));
    }
}
