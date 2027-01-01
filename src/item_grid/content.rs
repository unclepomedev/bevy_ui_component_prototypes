//! What is inside one cell.

use super::{
    components::{CellKind, GridCellContent, GridCount, ManagedTooltip},
    image::{GridImage, GridImageBox, ImageFit, box_node, image_node},
    item::{CellBody, CellContent},
};
use crate::{
    button::ButtonLabel,
    common::{picking::pass_through, spawner::BundleSpawner},
    tooltip::Tooltip,
};
use bevy::{ecs::relationship::RelatedSpawner, prelude::*, ui::InteractionDisabled};

type Parent<'w> = RelatedSpawner<'w, ChildOf>;

/// Replaces what a cell holds with `content`.
pub(super) fn fill_cell(
    content: CellContent,
    fit: ImageFit,
) -> impl FnOnce(EntityWorldMut) + Send + 'static {
    move |mut cell| {
        write_state(&mut cell, &content);
        let Some(slot) = slot_of(&cell) else {
            return;
        };
        cell.world_scope(|world| {
            world
                .entity_mut(slot)
                .despawn_children()
                .with_children(|slot| spawn_content(slot, content, fit));
        });
    }
}

fn slot_of(cell: &EntityWorldMut) -> Option<Entity> {
    let children = cell.get::<Children>()?;
    children
        .iter()
        .find(|child| cell.world().get::<GridCellContent>(*child).is_some())
}

fn write_state(cell: &mut EntityWorldMut, content: &CellContent) {
    cell.insert(match content.body {
        CellBody::Empty => CellKind::Empty,
        CellBody::Image(_) | CellBody::Bundle(_) => CellKind::Item,
    });
    if content.disabled {
        cell.insert(InteractionDisabled);
    } else {
        cell.remove::<InteractionDisabled>();
    }
    if let Some(tooltip) = content.tooltip.clone() {
        cell.insert((tooltip, ManagedTooltip));
    } else if cell.contains::<ManagedTooltip>() {
        cell.remove::<(Tooltip, ManagedTooltip)>();
    }
}

/// From back to front.
fn spawn_content(slot: &mut Parent, content: CellContent, fit: ImageFit) {
    match content.body {
        CellBody::Empty => {}
        CellBody::Image(image) => spawn_image(slot, image, fit),
        CellBody::Bundle(bundle) => spawn_part(slot, &bundle),
    }
    for overlay in &content.overlays {
        slot.spawn((cover_node(), pass_through()))
            .with_children(|cover| spawn_part(cover, overlay));
    }
    if let Some(count) = content.count {
        spawn_count(slot, count);
    }
}

fn spawn_image(slot: &mut Parent, image: ImageNode, fit: ImageFit) {
    let color = image.color;
    slot.spawn((GridImageBox, box_node(fit, None), pass_through()))
        .with_children(|around| {
            around.spawn((
                GridImage { fit, color },
                image_node(fit, None),
                // Unseen until the cell is painted.
                image.with_color(Color::NONE),
                pass_through(),
            ));
        });
}

/// Lets the pointer through unless the app's bundle says otherwise.
fn spawn_part(parent: &mut Parent, bundle: &BundleSpawner) {
    let mut part = parent.spawn_empty();
    bundle(&mut part);
    part.insert_if_new(pass_through());
}

fn spawn_count(slot: &mut Parent, count: u32) {
    slot.spawn((
        GridCount,
        ButtonLabel,
        Text::new(count.to_string()),
        TextColor(Color::NONE),
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            bottom: px(0),
            ..default()
        },
        pass_through(),
    ));
}

fn cover_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}
