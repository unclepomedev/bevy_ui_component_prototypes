use super::item::{GridItem, GridItems};
use crate::common::ValueKey;
use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

/// What a press on an item does. Insert another one on the grid to change it; the selection stays as it is.
///
/// A press on a chosen item takes it out of the selection, unless `required` says otherwise.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode {
    /// Nothing is chosen: a press sends [`GridItemActivated`](super::GridItemActivated).
    None,
    Single {
        /// The chosen item can be replaced, but not taken out.
        required: bool,
    },
    Multiple {
        /// At least one; `None` for no limit. It holds for presses, not for what the app inserts.
        max: Option<usize>,
    },
}

impl Default for SelectionMode {
    fn default() -> Self {
        Self::Single { required: false }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Press {
    Activate,
    Select(Vec<usize>),
    Refuse,
    Nothing,
}

impl SelectionMode {
    /// What a press on `cell` asks for while the cells `chosen` are chosen.
    pub(crate) fn press(self, chosen: &[usize], cell: usize) -> Press {
        let is_chosen = chosen.contains(&cell);
        match self {
            Self::None => Press::Activate,
            Self::Single { required: true } if is_chosen => Press::Nothing,
            Self::Single { .. } if !is_chosen => Press::Select(vec![cell]),
            Self::Single { .. } | Self::Multiple { .. } if is_chosen => {
                Press::Select(chosen.iter().copied().filter(|at| *at != cell).collect())
            }
            _ if self.is_full(chosen.len()) => Press::Refuse,
            _ => Press::Select(chosen.iter().copied().chain([cell]).collect()),
        }
    }

    /// Whether no other item can be chosen on top of `count`. A single choice is replaced instead, so it never is.
    pub(crate) fn is_full(self, count: usize) -> bool {
        matches!(self, Self::Multiple { max: Some(max) } if count >= max.max(1))
    }
}

/// The keys of the chosen items, in the order they were chosen. Insert it on the grid to change the selection.
///
/// A key that no item has is not shown and does not count towards the limit. It is left out of the next
/// `ValueChange`, but stays here until then.
#[derive(Component, Clone, Debug, PartialEq)]
#[component(immutable, on_insert = show_selection::<V>, on_remove = clear_selection)]
pub struct GridSelection<V: ValueKey> {
    pub keys: Vec<V>,
}

/// [`GridSelection`] as positions, without the keys that no item has.
#[derive(Component, Default)]
pub(crate) struct ChosenCells(pub(crate) Vec<usize>);

/// Derives [`ChosenCells`]. Needed when either the selection or the items change.
pub(super) fn update_chosen_cells<V: ValueKey>(world: &mut DeferredWorld, grid: Entity) {
    let (Some(items), Some(selection)) = (
        world.get::<GridItems<V>>(grid),
        world.get::<GridSelection<V>>(grid),
    ) else {
        return;
    };
    let cells = positions(&items.0, &selection.keys);
    world.commands().entity(grid).try_insert(ChosenCells(cells));
}

fn positions<V: ValueKey>(items: &[GridItem<V>], keys: &[V]) -> Vec<usize> {
    let mut cells = Vec::new();
    for key in keys {
        let cell = items.iter().position(|item| item.key() == Some(key));
        cells.extend(cell.filter(|cell| !cells.contains(cell)));
    }
    cells
}

fn show_selection<V: ValueKey>(mut world: DeferredWorld, context: HookContext) {
    update_chosen_cells::<V>(&mut world, context.entity);
}

fn clear_selection(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .try_insert(ChosenCells::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: SelectionMode = SelectionMode::Single { required: false };
    const ONE_REQUIRED: SelectionMode = SelectionMode::Single { required: true };
    const ANY: SelectionMode = SelectionMode::Multiple { max: None };

    fn up_to(max: usize) -> SelectionMode {
        SelectionMode::Multiple { max: Some(max) }
    }

    fn select<const N: usize>(cells: [usize; N]) -> Press {
        Press::Select(cells.to_vec())
    }

    #[test]
    fn a_single_choice_is_replaced() {
        for mode in [ONE, ONE_REQUIRED] {
            assert_eq!(mode.press(&[], 2), select([2]));
            assert_eq!(mode.press(&[1], 2), select([2]));
        }
    }

    #[test]
    fn a_chosen_item_is_taken_out_unless_one_is_required() {
        assert_eq!(ONE.press(&[1], 1), select([]));
        assert_eq!(ONE_REQUIRED.press(&[1], 1), Press::Nothing);
        for mode in [up_to(3), ANY] {
            assert_eq!(mode.press(&[4, 1, 2], 1), select([4, 2]));
        }
    }

    #[test]
    fn several_choices_keep_the_order_they_were_made_in() {
        assert_eq!(ANY.press(&[4, 1], 2), select([4, 1, 2]));
    }

    #[test]
    fn a_full_selection_refuses_more_but_lets_go() {
        assert_eq!(up_to(2).press(&[4], 1), select([4, 1]));
        assert_eq!(up_to(2).press(&[4, 1], 2), Press::Refuse);
        assert_eq!(up_to(2).press(&[4, 1], 4), select([1]));
    }

    #[test]
    fn a_limit_of_zero_still_lets_one_be_chosen() {
        assert_eq!(up_to(0).press(&[], 1), select([1]));
        assert_eq!(up_to(0).press(&[1], 2), Press::Refuse);
    }

    // The app may have inserted more than a press could.
    #[test]
    fn a_selection_over_the_limit_can_still_be_reduced() {
        assert_eq!(up_to(1).press(&[1, 2, 3], 2), select([1, 3]));
        assert_eq!(ONE.press(&[1, 2, 3], 2), select([1, 3]));
        assert_eq!(ONE.press(&[1, 2, 3], 4), select([4]));
    }

    #[test]
    fn without_a_selection_every_press_activates() {
        assert_eq!(SelectionMode::None.press(&[], 1), Press::Activate);
        assert_eq!(SelectionMode::None.press(&[1], 1), Press::Activate);
    }

    #[test]
    fn keys_become_positions_in_their_own_order() {
        let image = Handle::<Image>::default();
        let items = [
            GridItem::new(5, image.clone()),
            GridItem::empty(),
            GridItem::new(7, image),
        ];
        assert_eq!(positions(&items, &[7, 5]), [2, 0]);
        assert_eq!(positions(&items, &[9, 7, 7]), [2]);
    }
}
