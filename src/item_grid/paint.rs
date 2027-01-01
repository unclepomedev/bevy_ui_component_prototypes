use super::{
    components::{Blocked, CellKind, GridCell, GridCount, ImageTint, ItemGrid},
    image::GridImage,
    style::ItemGridMetrics,
};
use crate::{
    button::{ButtonIcon, ButtonParts, ButtonShape, write_button_colors},
    common::{
        focus::FocusRingTracker,
        layout::write_changed,
        state::VisualState,
        style_targets::{drain_removed, pick_targets},
        theme_lookup::ThemeLookup,
    },
};
use bevy::{
    ecs::{query::QueryData, system::SystemParam},
    picking::hover::PickingInteraction,
    prelude::*,
    ui::{InteractionDisabled, Selected},
};

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct CellRow {
    kind: &'static CellKind,
    selected: Has<Selected>,
    blocked: Has<Blocked>,
    interaction: &'static PickingInteraction,
    disabled: Has<InteractionDisabled>,
    bg: &'static mut BackgroundColor,
    border: &'static mut BorderColor,
    outline: &'static mut Outline,
    node: &'static mut Node,
    tint: &'static mut ImageTint,
}

pub(super) fn paint_cells(
    mut lookup: ThemeLookup,
    mut focus: CellFocus,
    mut targets: CellTargets,
    // Without the icon, which `ButtonParts` writes a `Node` of its own to.
    mut cells: Query<CellRow, (With<GridCell>, Without<ButtonIcon>)>,
    mut parts: ButtonParts,
) {
    let (focused, moved) = focus.update();
    for entity in targets.collect(lookup.needs_resync(), moved) {
        let Ok(mut cell) = cells.get_mut(entity) else {
            continue;
        };
        let theme = lookup.for_entity(entity);
        let style = theme
            .item_grid
            .cell(*cell.kind, cell.selected, cell.blocked);
        let is_focused = focused == Some(entity);
        let state = VisualState::resolve(cell.interaction, is_focused, cell.disabled);
        let mut look = style.frame.look(state, is_focused);
        if is_focused {
            // `look` leaves the ring out for a disabled button. But the arrows stop on a disabled cell.
            look.ring = style.frame.focus_ring;
        }

        write_button_colors(&look, &mut cell.bg, &mut cell.border, &mut cell.outline);
        let want = cell_part(&style.frame.shape, &theme.item_grid_metrics);
        write_changed!(cell.node, want, padding, border, border_radius);
        cell.tint.set_if_neq(ImageTint(style.image.pick(state)));
        // No metrics: the texts and the icons of the app keep their sizes.
        parts.paint(entity, &style.frame, &look, None, theme);
    }
}

#[derive(SystemParam)]
pub(super) struct CellFocus<'w, 's> {
    ring: FocusRingTracker<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    disabled_grids: Query<'w, 's, (), (With<ItemGrid>, With<InteractionDisabled>)>,
    last: Local<'s, Option<Entity>>,
}

impl CellFocus<'_, '_> {
    /// Like [`FocusRingTracker::update`], without a cell of a disabled grid.
    fn update(&mut self) -> (Option<Entity>, Vec<Entity>) {
        let (focused, _) = self.ring.update();
        let focused = focused.filter(|cell| {
            !self
                .parents
                .iter_ancestors(*cell)
                .any(|ancestor| self.disabled_grids.contains(ancestor))
        });
        let previous = std::mem::replace(&mut *self.last, focused);
        if previous == focused {
            return (focused, Vec::new());
        }
        (focused, previous.into_iter().chain(focused).collect())
    }
}

fn cell_part(shape: &ButtonShape, metrics: &ItemGridMetrics) -> Node {
    Node {
        padding: UiRect::all(px(metrics.cell_padding)),
        border: UiRect::all(px(shape.border_width)),
        border_radius: BorderRadius::all(px(shape.radius)),
        ..default()
    }
}

#[derive(SystemParam)]
pub(super) struct CellTargets<'w, 's> {
    changed: ChangedCells<'w, 's>,
    all: Query<'w, 's, Entity, With<GridCell>>,
    enabled: RemovedComponents<'w, 's, InteractionDisabled>,
    deselected: RemovedComponents<'w, 's, Selected>,
    unblocked: RemovedComponents<'w, 's, Blocked>,
}

impl CellTargets<'_, '_> {
    fn collect(&mut self, resync: bool, focus_moved: Vec<Entity>) -> Vec<Entity> {
        let mut removed = drain_removed(&mut self.enabled);
        removed.extend(drain_removed(&mut self.deselected));
        removed.extend(drain_removed(&mut self.unblocked));
        pick_targets(
            resync,
            self.all.iter(),
            self.changed.iter(),
            removed,
            focus_moved,
        )
    }
}

type ChangedCells<'w, 's> = Query<
    'w,
    's,
    Entity,
    (
        With<GridCell>,
        Or<(
            Changed<CellKind>,
            Changed<PickingInteraction>,
            Added<InteractionDisabled>,
            Added<Selected>,
            Added<Blocked>,
        )>,
    ),
>;

pub(super) fn tint_images(
    mut images: Query<(Entity, &GridImage, &mut ImageNode)>,
    parents: Query<&ChildOf>,
    tints: Query<&ImageTint>,
) {
    for (entity, image, mut node) in &mut images {
        let Some(tint) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| tints.get(ancestor).ok())
        else {
            continue;
        };
        let color = multiply(image.color, tint.0);
        if node.color != color {
            node.color = color;
        }
    }
}

pub(super) fn paint_counts(
    mut lookup: ThemeLookup,
    added: Query<Entity, Added<GridCount>>,
    all: Query<Entity, With<GridCount>>,
    mut counts: Query<(&mut TextFont, &mut TextShadow), With<GridCount>>,
) {
    for entity in pick_targets(lookup.needs_resync(), all.iter(), added.iter(), [], []) {
        let Ok((mut font, mut shadow)) = counts.get_mut(entity) else {
            continue;
        };
        let theme = lookup.for_entity(entity);
        let size = theme.item_grid_metrics.count_font_size;
        if font.font_size != size {
            font.font_size = size;
        }
        shadow.set_if_neq(theme.item_grid.count_shadow);
    }
}

/// White gives the other color back as it is, without a round trip through the linear space.
fn multiply(color: Color, tint: Color) -> Color {
    if tint == Color::WHITE {
        return color;
    }
    if color == Color::WHITE {
        return tint;
    }
    let (a, b) = (color.to_linear(), tint.to_linear());
    Color::LinearRgba(LinearRgba::new(
        a.red * b.red,
        a.green * b.green,
        a.blue * b.blue,
        a.alpha * b.alpha,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_leaves_the_other_color_as_it_is() {
        let red = Color::srgb(0.9, 0.1, 0.1);
        assert_eq!(multiply(red, Color::WHITE), red);
        assert_eq!(multiply(Color::WHITE, red), red);
    }

    #[test]
    fn two_colors_are_multiplied_with_their_alpha() {
        let half = Color::linear_rgba(1.0, 0.5, 0.0, 0.5);
        assert_eq!(
            multiply(half, half),
            Color::linear_rgba(1.0, 0.25, 0.0, 0.25)
        );
    }
}
