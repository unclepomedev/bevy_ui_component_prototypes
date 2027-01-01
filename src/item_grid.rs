mod access;
mod builder;
mod choose;
mod components;
mod content;
mod image;
mod item;
mod layout;
mod navigate;
mod paint;
mod scroll;
mod selection;
mod style;
mod sync;
mod tracks;

pub use self::{
    builder::{ItemGridBuilder, item_grid},
    choose::{GridItemActivated, SelectionRefused, item_grid_self_update},
    components::{GridCell, ItemGrid},
    image::ImageFit,
    item::{GridItem, GridItems},
    navigate::{GridCursor, GridEdgeReached, GridMove, GridNavigation, MoveGridCursor},
    selection::{GridSelection, SelectionMode},
    style::{GridCellStyle, GridFrameShape, GridFrameStyle, ItemGridMetrics, ItemGridStyle},
};

use self::{
    access::sync_access,
    choose::on_activate,
    image::fit_images,
    layout::sync_grid_layout,
    navigate::{follow_focus, on_key, on_move},
    paint::{paint_cells, paint_counts, tint_images},
    scroll::route_wheel,
    sync::{sync_cells, sync_selection},
};
use bevy::{prelude::*, ui::UiSystems};

pub(crate) struct ItemGridPlugin;
impl Plugin for ItemGridPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(route_wheel)
            .add_observer(on_activate)
            .add_observer(on_key)
            .add_observer(on_move)
            .add_observer(follow_focus)
            .add_systems(
                PostUpdate,
                (
                    // The cells come first, so that the new ones are laid out and painted in the same frame.
                    (
                        sync_cells,
                        (sync_selection, sync_access),
                        (sync_grid_layout, paint_cells, paint_counts),
                        tint_images,
                    )
                        .chain()
                        .before(UiSystems::Prepare)
                        .before(UiSystems::Content),
                    // `Content` is what finds out the size of an image.
                    fit_images
                        .after(UiSystems::Content)
                        .before(UiSystems::Layout),
                ),
            );
    }
}
