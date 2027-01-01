//! Tests of what a press on a cell asks for, and of how the selection is shown.

use super::{cells, icon, image_color, set_items, spawn};
use crate::{
    probe::probe_theme,
    support::{bg, test_app},
};
use bevy::{
    prelude::*,
    ui::Selected,
    ui_widgets::{Activate, ValueChange},
};
use bevy_ui_component_prototypes::{
    GlobalTheme,
    item_grid::{
        GridItem, GridItemActivated, GridSelection, ItemGridBuilder, SelectionMode,
        SelectionRefused, item_grid, item_grid_self_update,
    },
};

/// What the grids sent, with the grid and, where the event has one, the cell.
#[derive(Resource, Default)]
struct Sent {
    requests: Vec<(Entity, Vec<u32>)>,
    activated: Vec<(Entity, Entity, u32)>,
    refused: Vec<(Entity, Entity)>,
}

fn watched_app() -> App {
    let mut app = test_app();
    app.init_resource::<Sent>()
        .add_observer(
            |change: On<ValueChange<GridSelection<u32>>>, mut sent: ResMut<Sent>| {
                assert!(change.is_final);
                sent.requests
                    .push((change.source, change.value.keys.clone()));
            },
        )
        .add_observer(
            |activated: On<GridItemActivated<u32>>, mut sent: ResMut<Sent>| {
                sent.activated
                    .push((activated.grid, activated.cell, activated.key));
            },
        )
        .add_observer(|refused: On<SelectionRefused>, mut sent: ResMut<Sent>| {
            sent.refused.push((refused.grid, refused.cell));
        });
    app
}

/// An app in which the grids update themselves.
fn updating_app() -> App {
    let mut app = watched_app();
    app.add_observer(item_grid_self_update::<u32>);
    app
}

/// Four items with the keys 10 to 13.
fn four() -> ItemGridBuilder<u32> {
    item_grid().grid(4, 1).items((10..14).map(icon))
}

fn press(app: &mut App, grid: Entity, index: usize) {
    let entity = cells(app, grid)[index];
    app.world_mut().trigger(Activate { entity });
    app.update();
}

fn select(app: &mut App, grid: Entity, keys: &[u32]) {
    app.world_mut().entity_mut(grid).insert(GridSelection {
        keys: keys.to_vec(),
    });
    app.update();
}

fn keys(app: &App, grid: Entity) -> Vec<u32> {
    app.world()
        .get::<GridSelection<u32>>(grid)
        .unwrap()
        .keys
        .clone()
}

/// The indices of the cells that are shown as chosen.
fn shown(app: &App, grid: Entity) -> Vec<usize> {
    cells(app, grid)
        .into_iter()
        .enumerate()
        .filter(|(_, cell)| app.world().get::<Selected>(*cell).is_some())
        .map(|(index, _)| index)
        .collect()
}

fn sent(app: &App) -> &Sent {
    app.world().resource::<Sent>()
}

// ---------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------

#[test]
fn a_press_asks_for_a_selection_and_does_not_make_it() {
    let mut app = watched_app();
    let grid = spawn(&mut app, four());

    press(&mut app, grid, 1);

    assert_eq!(sent(&app).requests, [(grid, vec![11])]);
    assert!(keys(&app, grid).is_empty());
    assert!(shown(&app, grid).is_empty());
}

#[test]
fn one_item_is_chosen_at_a_time_and_a_second_press_lets_it_go() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four());

    press(&mut app, grid, 1);
    press(&mut app, grid, 2);
    assert_eq!(keys(&app, grid), [12]);
    assert_eq!(shown(&app, grid), [2]);

    press(&mut app, grid, 2);
    assert!(keys(&app, grid).is_empty());
    assert!(shown(&app, grid).is_empty());
}

#[test]
fn a_required_choice_can_be_replaced_but_not_let_go() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().select_one_required().selected([10]));

    press(&mut app, grid, 0);
    assert!(sent(&app).requests.is_empty());

    press(&mut app, grid, 3);
    assert_eq!(keys(&app, grid), [13]);
}

#[test]
fn at_the_limit_a_press_is_refused_until_an_item_is_let_go() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().select_up_to(2));
    press(&mut app, grid, 2);
    press(&mut app, grid, 0);

    press(&mut app, grid, 1);
    let cell = cells(&app, grid)[1];
    assert_eq!(sent(&app).refused, [(grid, cell)]);
    assert_eq!(keys(&app, grid), [12, 10]);

    press(&mut app, grid, 2);
    press(&mut app, grid, 1);
    assert_eq!(keys(&app, grid), [10, 11]);
    assert_eq!(sent(&app).refused.len(), 1);
}

#[test]
fn without_a_limit_every_item_can_be_chosen() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().select_any());

    for index in 0..4 {
        press(&mut app, grid, index);
    }

    assert_eq!(keys(&app, grid), [10, 11, 12, 13]);
    assert!(sent(&app).refused.is_empty());
}

#[test]
fn without_a_selection_a_press_tells_which_item_it_was() {
    let mut app = watched_app();
    let grid = spawn(&mut app, four().no_selection());

    press(&mut app, grid, 3);

    let cell = cells(&app, grid)[3];
    assert_eq!(sent(&app).activated, [(grid, cell, 13)]);
    assert!(sent(&app).requests.is_empty());
}

#[test]
fn empty_and_disabled_cells_ask_for_nothing_in_any_mode() {
    let item = || [icon(1).disabled(true), GridItem::empty()];
    for builder in [
        item_grid().select_one(),
        item_grid().select_any(),
        item_grid().no_selection(),
    ] {
        let mut app = watched_app();
        let grid = spawn(&mut app, builder.grid(3, 1).items(item()));

        for index in 0..3 {
            press(&mut app, grid, index);
        }

        assert!(sent(&app).requests.is_empty());
        assert!(sent(&app).activated.is_empty());
        assert!(sent(&app).refused.is_empty());
    }
}

#[test]
fn each_grid_has_a_selection_of_its_own() {
    let mut app = updating_app();
    let first = spawn(&mut app, four());
    let second = spawn(&mut app, four());

    press(&mut app, first, 1);
    press(&mut app, second, 2);

    assert_eq!(shown(&app, first), [1]);
    assert_eq!(shown(&app, second), [2]);
}

#[test]
fn another_mode_takes_over_with_the_selection_as_it_is() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().select_any().selected([10, 11]));

    app.world_mut()
        .entity_mut(grid)
        .insert(SelectionMode::Multiple { max: Some(2) });
    app.update();
    assert_eq!(shown(&app, grid), [0, 1]);

    press(&mut app, grid, 2);
    assert_eq!(sent(&app).refused.len(), 1);
}

// ---------------------------------------------------------------------------
// The selection of the app
// ---------------------------------------------------------------------------

#[test]
fn the_app_sets_and_clears_the_selection() {
    let mut app = test_app();
    let grid = spawn(&mut app, four().selected([13]));
    assert_eq!(shown(&app, grid), [3]);

    select(&mut app, grid, &[12, 10]);
    assert_eq!(shown(&app, grid), [0, 2]);

    app.world_mut()
        .entity_mut(grid)
        .remove::<GridSelection<u32>>();
    app.update();
    assert!(shown(&app, grid).is_empty());
}

#[test]
fn the_selection_goes_with_the_items_when_they_are_sorted() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().selected([10]));

    set_items(&mut app, grid, (10..14).rev().map(icon));

    assert_eq!(shown(&app, grid), [3]);
    press(&mut app, grid, 3);
    assert!(keys(&app, grid).is_empty());
}

#[test]
fn a_chosen_item_in_a_new_row_is_shown() {
    let mut app = test_app();
    let grid = spawn(&mut app, four().selected([17]));
    assert!(shown(&app, grid).is_empty());

    set_items(&mut app, grid, (10..18).map(icon));

    assert_eq!(shown(&app, grid), [7]);
}

#[test]
fn a_chosen_item_that_is_gone_does_not_count_and_is_dropped_by_the_next_request() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().select_up_to(2).selected([10, 11]));

    set_items(&mut app, grid, (11..14).map(icon));
    assert_eq!(keys(&app, grid), [10, 11]);
    assert_eq!(shown(&app, grid), [0]);

    press(&mut app, grid, 2);
    assert!(sent(&app).refused.is_empty());
    assert_eq!(keys(&app, grid), [11, 13]);
}

// ---------------------------------------------------------------------------
// Look
// ---------------------------------------------------------------------------

#[test]
fn a_chosen_cell_has_a_look_of_its_own_until_it_is_let_go() {
    let mut app = updating_app();
    let grid = spawn(&mut app, four().selected([10]));
    let style = probe_theme().item_grid;
    let cell = cells(&app, grid)[0];
    assert_eq!(bg(&app, cell), style.selected.frame.bg.normal);
    assert_eq!(image_color(&app, cell), style.selected.image.normal);

    press(&mut app, grid, 0);

    assert_eq!(bg(&app, cell), style.item.frame.bg.normal);
    assert_eq!(image_color(&app, cell), style.item.image.normal);
}

#[test]
fn a_full_selection_changes_the_look_of_the_other_items() {
    let mut app = updating_app();
    let builder = item_grid()
        .grid(4, 1)
        .items((10..13).map(icon))
        .select_up_to(1);
    let grid = spawn(&mut app, builder.selected([10]));
    let style = probe_theme().item_grid;
    let colors = |app: &App| -> Vec<Color> {
        cells(app, grid)
            .into_iter()
            .map(|cell| bg(app, cell))
            .collect()
    };
    let blocked = style.blocked.unwrap().frame.bg.normal;
    let empty = style.empty.frame.bg.normal;
    assert_eq!(
        colors(&app),
        [style.selected.frame.bg.normal, blocked, blocked, empty]
    );

    press(&mut app, grid, 0);

    let item = style.item.frame.bg.normal;
    assert_eq!(colors(&app), [item, item, item, empty]);
}

#[test]
fn a_theme_without_a_blocked_look_shows_the_items_as_usual() {
    let mut app = test_app();
    let mut theme = probe_theme();
    theme.item_grid.blocked = None;
    app.insert_resource(GlobalTheme(theme));
    let grid = spawn(&mut app, four().select_up_to(1).selected([10]));

    let style = probe_theme().item_grid.item;
    assert_eq!(bg(&app, cells(&app, grid)[1]), style.frame.bg.normal);
}
