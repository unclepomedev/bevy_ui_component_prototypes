use super::{
    components::{CellsOf, GridCells, GridContents, GridLayout, ItemGrid},
    style::GridFrameStyle,
    tracks::Tracks,
};
use crate::common::{
    layout::write_changed, style_targets::pick_targets, theme_lookup::ThemeLookup,
};
use bevy::{ecs::query::QueryData, prelude::*};

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct FrameRow {
    layout: &'static GridLayout,
    contents: &'static GridContents,
    tracks: &'static mut Tracks,
    bg: &'static mut BackgroundColor,
    border: &'static mut BorderColor,
    node: &'static mut Node,
}

pub(super) fn sync_grid_layout(
    mut lookup: ThemeLookup,
    changed: Query<Entity, (With<ItemGrid>, Changed<GridContents>)>,
    all: Query<Entity, With<ItemGrid>>,
    mut frames: Query<FrameRow, With<ItemGrid>>,
    cells: CellsOf,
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

        frame.tracks.set_if_neq(tracks);
        write_frame(&mut frame, tracks.size(), &theme.item_grid.frame);
        if let Some(mut node) = cells
            .holder(entity)
            .and_then(|holder| holders.get_mut(holder).ok())
        {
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
