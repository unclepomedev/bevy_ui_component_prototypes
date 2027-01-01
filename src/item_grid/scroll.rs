use super::components::{GridArea, GridCells, ItemGrid};
use bevy::{picking::events::PointerScroll, prelude::*, ui::ScrollPosition};
use std::mem::take;

/// Decides what a wheel turn does before the scroll area sees it.
///
/// - With Shift, a wheel that only turns up and down scrolls left and right.
/// - A turn that cannot move the cells goes on to what is behind the grid, such as a page that scrolls. `ScrollArea`
///   would take it all the same.
pub(super) fn route_wheel(
    mut scroll: On<PointerScroll>,
    holders: Query<&ChildOf, With<GridCells>>,
    areas: Query<(&ChildOf, &ComputedNode, &ScrollPosition), With<GridArea>>,
    grids: Query<&ChildOf, With<ItemGrid>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut commands: Commands,
) {
    let Ok((area, node, offset)) = holders
        .get(scroll.entity)
        .and_then(|holder| areas.get(holder.parent()))
    else {
        return;
    };
    if keys.is_some_and(|keys| keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])) {
        turn_sideways(scroll.event_mut());
    }
    if can_scroll(Vec2::new(scroll.x, scroll.y), offset.0, range(node)) {
        return;
    }
    scroll.propagate(false);
    if let Ok(grid) = grids.get(area.parent()) {
        commands.trigger(PointerScroll {
            entity: grid.parent(),
            ..scroll.event().clone()
        });
    }
}

fn turn_sideways(scroll: &mut PointerScroll) {
    // Some systems do it themselves while Shift is held.
    if scroll.x == 0.0 {
        scroll.x = take(&mut scroll.y);
    }
}

fn range(area: &ComputedNode) -> Vec2 {
    (area.content_size() - area.size()).max(Vec2::ZERO) * area.inverse_scale_factor
}

/// In `wheel`, up and left are positive.
fn can_scroll(wheel: Vec2, offset: Vec2, range: Vec2) -> bool {
    let forward = wheel.cmplt(Vec2::ZERO) & offset.cmplt(range);
    let back = wheel.cmpgt(Vec2::ZERO) & offset.cmpgt(Vec2::ZERO);
    (forward | back).any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wheel_moves_the_cells_only_where_there_are_more() {
        let down =
            |offset, range| can_scroll(Vec2::NEG_Y, Vec2::new(0.0, offset), Vec2::new(0.0, range));
        let up = |offset, range| can_scroll(Vec2::Y, Vec2::new(0.0, offset), Vec2::new(0.0, range));
        assert!(down(0.0, 50.0) && !down(50.0, 50.0) && !down(0.0, 0.0));
        assert!(up(20.0, 50.0) && !up(0.0, 50.0));
    }

    #[test]
    fn room_in_one_direction_does_not_count_for_the_other() {
        let sideways = Vec2::new(50.0, 0.0);
        assert!(can_scroll(Vec2::NEG_X, Vec2::ZERO, sideways));
        assert!(!can_scroll(Vec2::NEG_Y, Vec2::ZERO, sideways));
        assert!(!can_scroll(Vec2::ZERO, Vec2::ZERO, sideways));
    }
}
