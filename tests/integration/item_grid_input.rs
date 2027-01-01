//! Tests of the focus and the keys in an item grid: the tab stop, the moves, the scrolling that follows them, and what
//! a disabled grid does. They run with the real layout, which the scrolling needs.

use crate::support::{focus, layout_app, outline, tab_index};
use bevy::{
    ecs::system::RunSystemOnce,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    input_focus::{
        FocusedInput, InputFocus, InputFocusVisible,
        directional_navigation::DirectionalNavigationPlugin,
    },
    math::CompassOctant,
    prelude::*,
    ui::{
        ComputedNode, InteractionDisabled, ScrollPosition, UiGlobalTransform,
        auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator},
    },
    ui_widgets::{Activate, ScrollArea, ValueChange},
};
use bevy_ui_component_prototypes::{
    GlobalTheme,
    common::ShowsFocus,
    item_grid::{
        GridCell, GridCursor, GridEdgeReached, GridItem, GridItems, GridMove, GridNavigation,
        GridSelection, ItemGridBuilder, MoveGridCursor, item_grid,
    },
};

#[derive(Resource, Default)]
struct Sent {
    edges: Vec<(Entity, GridMove)>,
    /// The keys that got past the grid.
    passed: Vec<KeyCode>,
    requests: Vec<Vec<u32>>,
}

struct Rig {
    app: App,
    grid: Entity,
}

fn icon(key: u32) -> GridItem<u32> {
    GridItem::new(key, Handle::<Image>::default())
}

/// 8 x 6 cells of 50 with the default padding of 12 and gap of 4, full of items. Together they are 452 x 344, and the
/// parent is 400 x 300.
fn eight_by_six() -> ItemGridBuilder<u32> {
    item_grid()
        .grid(8, 6)
        .cell_size(50.0, 50.0)
        .items((0..48).map(icon))
}

fn rig(builder: ItemGridBuilder<u32>) -> Rig {
    let (mut app, column) = layout_app();
    app.init_resource::<Sent>()
        .add_observer(|edge: On<GridEdgeReached>, mut sent: ResMut<Sent>| {
            sent.edges.push((edge.grid, edge.to));
        })
        .add_observer(
            |change: On<ValueChange<GridSelection<u32>>>, mut sent: ResMut<Sent>| {
                sent.requests.push(change.value.keys.clone());
            },
        );
    app.world_mut().entity_mut(column).observe(
        |key: On<FocusedInput<KeyboardInput>>, mut sent: ResMut<Sent>| {
            sent.passed.push(key.input.key_code);
        },
    );
    let grid = app
        .world_mut()
        .spawn((builder.build(), ChildOf(column)))
        .id();
    let mut rig = Rig { app, grid };
    rig.settle();
    rig
}

impl Rig {
    fn settle(&mut self) {
        for _ in 0..4 {
            self.app.update();
        }
    }

    fn cells(&mut self) -> Vec<Entity> {
        let mut query = self.app.world_mut().query::<(&GridCell, Entity)>();
        let mut cells: Vec<_> = query
            .iter(self.app.world())
            .map(|(cell, entity)| (cell.index(), entity))
            .collect();
        cells.sort();
        cells.into_iter().map(|(_, cell)| cell).collect()
    }

    /// Gives the focus to a cell, the way the keyboard (`visible`) or the pointer does.
    fn focus(&mut self, index: usize, visible: bool) {
        let cell = self.cells()[index];
        focus(&mut self.app, cell, visible);
        self.settle();
    }

    /// The index of the cell that has the focus.
    fn focused(&mut self) -> Option<usize> {
        let focused = self.app.world().resource::<InputFocus>().get();
        self.cells()
            .into_iter()
            .position(|cell| Some(cell) == focused)
    }

    fn press(&mut self, key_code: KeyCode) {
        let Some(at) = self.app.world().resource::<InputFocus>().get() else {
            panic!("a key needs something with the focus");
        };
        let window = Entity::PLACEHOLDER;
        let key = KeyboardInput {
            key_code,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        };
        self.app
            .world_mut()
            .trigger(FocusedInput::new(at, key, window));
        self.settle();
    }

    fn go(&mut self, to: GridMove) {
        let grid = self.grid;
        self.app.world_mut().trigger(MoveGridCursor { grid, to });
        self.settle();
    }

    fn set_items(&mut self, items: impl IntoIterator<Item = GridItem<u32>>) {
        let items = GridItems(items.into_iter().collect());
        self.app.world_mut().entity_mut(self.grid).insert(items);
        self.settle();
    }

    fn disable(&mut self, disabled: bool) {
        let mut grid = self.app.world_mut().entity_mut(self.grid);
        if disabled {
            grid.insert(InteractionDisabled);
        } else {
            grid.remove::<InteractionDisabled>();
        }
        self.settle();
    }

    /// The indices of the cells that Tab goes to.
    fn stops(&mut self) -> Vec<usize> {
        let cells = self.cells();
        (0..cells.len())
            .filter(|index| tab_index(&self.app, cells[*index]) >= 0)
            .collect()
    }

    fn with<C: Component>(&mut self) -> Vec<usize> {
        let cells = self.cells();
        (0..cells.len())
            .filter(|index| self.app.world().get::<C>(cells[*index]).is_some())
            .collect()
    }

    fn area(&mut self) -> Entity {
        self.app
            .world_mut()
            .query_filtered::<Entity, With<ScrollArea>>()
            .single(self.app.world())
            .unwrap()
    }

    fn offset(&mut self) -> Vec2 {
        let area = self.area();
        self.app.world().get::<ScrollPosition>(area).unwrap().0
    }

    /// Whether a cell is inside the frame, with the room that its focus ring takes.
    fn in_view(&mut self, index: usize) -> bool {
        let cell = self.cells()[index];
        let area = self.area();
        let ring = outline(&self.app, cell);
        let (Val::Px(width), Val::Px(offset)) = (ring.width, ring.offset) else {
            panic!("the ring is in pixels");
        };
        let rect = |entity: Entity| {
            let world = self.app.world();
            Rect::from_center_size(
                world.get::<UiGlobalTransform>(entity).unwrap().translation,
                world.get::<ComputedNode>(entity).unwrap().size(),
            )
        };
        let (cell, area) = (rect(cell).inflate(width + offset), rect(area));
        area.contains(cell.min) && area.contains(cell.max)
    }

    fn sent(&self) -> &Sent {
        self.app.world().resource::<Sent>()
    }
}

// ---------------------------------------------------------------------------
// Tab
// ---------------------------------------------------------------------------

#[test]
fn a_grid_is_one_tab_stop_which_follows_the_focus() {
    let mut rig = rig(eight_by_six());
    assert_eq!(rig.stops(), [0]);

    rig.focus(13, true);
    assert_eq!(rig.stops(), [13]);

    // A click moves it too.
    rig.focus(20, false);
    assert_eq!(rig.stops(), [20]);
    let cursor = rig.app.world().get::<GridCursor>(rig.grid).unwrap();
    assert_eq!(cursor.index(), 20);
}

#[test]
fn a_disabled_cell_can_be_the_tab_stop() {
    let items = [icon(0).disabled(true), icon(1)];
    let mut rig = rig(item_grid().grid(2, 1).items(items));
    assert_eq!(rig.stops(), [0]);

    // To disable and enable an item leaves one stop.
    rig.set_items([icon(0), icon(1)]);
    rig.focus(1, true);
    rig.set_items([icon(0), icon(1).disabled(true)]);
    rig.set_items([icon(0), icon(1)]);
    assert_eq!(rig.stops(), [1]);
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

#[test]
fn the_keys_move_the_focus_and_stay_in_the_grid() {
    let mut rig = rig(eight_by_six());
    rig.focus(0, true);

    for (key, index) in [
        (KeyCode::ArrowDown, 8),
        (KeyCode::ArrowRight, 9),
        (KeyCode::ArrowUp, 1),
        (KeyCode::End, 7),
        (KeyCode::ArrowLeft, 6),
        (KeyCode::Home, 0),
    ] {
        rig.press(key);
        assert_eq!(rig.focused(), Some(index), "{key:?}");
    }
    assert!(rig.sent().passed.is_empty());
    assert!(rig.sent().edges.is_empty());
}

// The frame is 300 high: 272 inside it after the border and the padding, which is 5 rows of 50 with their gaps.
#[test]
fn a_page_is_as_many_rows_as_the_frame_shows() {
    let mut rig = rig(eight_by_six());
    rig.focus(2, true);

    rig.press(KeyCode::PageDown);
    assert_eq!(rig.focused(), Some(42));
    rig.press(KeyCode::PageUp);
    assert_eq!(rig.focused(), Some(2));
}

#[test]
fn a_page_of_rows_without_a_height_goes_to_the_last_row() {
    let mut rig = rig(eight_by_six()
        .cell_size(50.0, 0.0)
        .gap(0.0)
        .frame_height(px(200)));
    rig.focus(10, true);

    rig.press(KeyCode::PageDown);

    assert_eq!(rig.focused(), Some(42));
}

#[test]
fn other_keys_go_on() {
    let mut rig = rig(eight_by_six());
    rig.focus(0, true);

    rig.press(KeyCode::KeyA);

    assert_eq!(rig.sent().passed, [KeyCode::KeyA]);
}

#[test]
fn enter_chooses_the_focused_item() {
    let mut rig = rig(eight_by_six());
    rig.focus(5, true);

    rig.press(KeyCode::Enter);

    assert_eq!(rig.sent().requests, [[5]]);
}

#[test]
fn the_arrows_stop_on_empty_and_disabled_cells() {
    let items = [icon(0), icon(1).disabled(true)];
    let mut rig = rig(item_grid().grid(3, 1).items(items));
    rig.focus(0, true);

    rig.press(KeyCode::ArrowRight);
    assert_eq!(rig.focused(), Some(1));
    rig.press(KeyCode::ArrowRight);
    assert_eq!(rig.focused(), Some(2));

    rig.press(KeyCode::Enter);
    assert!(rig.sent().requests.is_empty());
}

#[test]
fn a_move_out_of_the_grid_is_reported_and_the_focus_stays() {
    let mut rig = rig(eight_by_six());
    rig.focus(7, true);

    rig.press(KeyCode::ArrowRight);
    rig.press(KeyCode::ArrowUp);

    assert_eq!(rig.focused(), Some(7));
    let grid = rig.grid;
    assert_eq!(
        rig.sent().edges,
        [(grid, GridMove::Right), (grid, GridMove::Up)]
    );
}

#[test]
fn the_app_moves_the_focus_like_a_key_does() {
    let mut rig = rig(eight_by_six());
    // Nothing has the focus: the cursor gets it first.
    rig.go(GridMove::Down);
    assert_eq!(rig.focused(), Some(0));
    assert!(rig.app.world().resource::<InputFocusVisible>().0);

    rig.go(GridMove::Down);
    assert_eq!(rig.focused(), Some(8));
}

#[test]
fn the_arrows_are_left_to_an_app_that_wants_them() {
    let mut rig = rig(eight_by_six().navigation(GridNavigation::App));
    rig.focus(9, true);
    assert_eq!(rig.with::<AutoDirectionalNavigation>().len(), 48);

    rig.press(KeyCode::ArrowRight);
    assert_eq!(rig.focused(), Some(9));
    assert_eq!(rig.sent().passed, [KeyCode::ArrowRight]);

    rig.press(KeyCode::End);
    assert_eq!(rig.focused(), Some(15));

    let grid = rig.grid;
    rig.app
        .world_mut()
        .entity_mut(grid)
        .insert(GridNavigation::Grid);
    rig.settle();
    assert!(rig.with::<AutoDirectionalNavigation>().is_empty());
}

// The cells that are scrolled out of view are reached as well.
#[test]
fn the_navigation_of_bevy_gets_from_cell_to_cell() {
    let mut rig = rig(eight_by_six().navigation(GridNavigation::App));
    rig.app.add_plugins(DirectionalNavigationPlugin);
    rig.focus(6, true);

    for (direction, index) in [(CompassOctant::East, 7), (CompassOctant::South, 15)] {
        rig.app
            .world_mut()
            .run_system_once(move |mut navigator: AutoDirectionalNavigator| {
                navigator.navigate(direction).unwrap();
            })
            .unwrap();
        rig.settle();
        assert_eq!(rig.focused(), Some(index));
        assert!(rig.in_view(index));
    }
}

// ---------------------------------------------------------------------------
// Scrolling
// ---------------------------------------------------------------------------

#[test]
fn the_cell_that_the_keys_reach_is_shown_whole() {
    let mut rig = rig(eight_by_six());
    rig.focus(0, true);
    assert_eq!(rig.offset(), Vec2::ZERO);

    for key in [
        KeyCode::End,
        KeyCode::PageDown,
        KeyCode::Home,
        KeyCode::PageUp,
    ] {
        rig.press(key);
        let index = rig.focused().unwrap();
        assert!(rig.in_view(index), "{key:?}");
    }
    assert_eq!(rig.offset(), Vec2::ZERO);
}

// The press gives the focus before the release. If the cell moved in between, there would be no click.
#[test]
fn a_cell_that_is_pressed_does_not_move() {
    let mut rig = rig(eight_by_six());

    rig.focus(7, false);

    assert_eq!(rig.offset(), Vec2::ZERO);
}

// ---------------------------------------------------------------------------
// Ring
// ---------------------------------------------------------------------------

#[test]
fn the_ring_is_on_the_focused_cell_also_when_it_is_disabled() {
    let items = [icon(0), icon(1).disabled(true)];
    let mut rig = rig(item_grid().grid(2, 1).items(items));
    let cells = rig.cells();
    let ring = GlobalTheme::default().item_grid.item.frame.focus_ring;

    rig.focus(0, true);
    assert_eq!(outline(&rig.app, cells[0]).color, ring.color);
    assert_eq!(rig.with::<ShowsFocus>(), [0]);

    rig.press(KeyCode::ArrowRight);
    assert_eq!(outline(&rig.app, cells[0]).color, Color::NONE);
    assert_eq!(outline(&rig.app, cells[1]).color, ring.color);
}

// ---------------------------------------------------------------------------
// Items that change
// ---------------------------------------------------------------------------

#[test]
fn the_focus_keeps_its_place_when_the_items_change() {
    let mut rig = rig(eight_by_six());
    rig.focus(10, true);

    rig.set_items((0..48).rev().map(icon));

    assert_eq!(rig.focused(), Some(10));
}

#[test]
fn the_focus_moves_to_the_last_cell_when_its_own_is_gone() {
    let mut rig = rig(item_grid().grid(4, 1).items((0..12).map(icon)));
    rig.focus(10, true);

    rig.set_items([icon(0)]);

    assert_eq!(rig.focused(), Some(3));
    assert_eq!(rig.stops(), [3]);
}

#[test]
fn a_cursor_without_the_focus_stays_in_the_grid_too() {
    let mut rig = rig(item_grid().grid(4, 1).items((0..12).map(icon)));
    rig.focus(10, true);
    rig.app.insert_resource(InputFocus::default());
    rig.settle();

    rig.set_items([icon(0)]);

    assert_eq!(rig.focused(), None);
    assert_eq!(rig.stops(), [3]);
}

// ---------------------------------------------------------------------------
// Disabled grid
// ---------------------------------------------------------------------------

#[test]
fn a_disabled_grid_takes_no_press_no_key_and_no_tab() {
    let mut rig = rig(eight_by_six().navigation(GridNavigation::App));
    rig.disable(true);
    assert_eq!(rig.with::<InteractionDisabled>().len(), 48);
    assert!(rig.with::<AutoDirectionalNavigation>().is_empty());
    assert!(rig.stops().is_empty());

    let entity = rig.cells()[3];
    rig.app.world_mut().trigger(Activate { entity });
    rig.focus(3, true);
    rig.press(KeyCode::Enter);
    rig.press(KeyCode::End);
    rig.go(GridMove::Right);

    assert!(rig.sent().requests.is_empty());
    assert!(rig.sent().edges.is_empty());
    assert_eq!(rig.focused(), Some(3));
    assert_eq!(outline(&rig.app, entity).color, Color::NONE);
}

// The cells follow the grid at the end of the frame, and a press may come before that.
#[test]
fn a_grid_disabled_in_this_frame_takes_no_press() {
    let mut rig = rig(eight_by_six());
    let entity = rig.cells()[3];

    let grid = rig.grid;
    rig.app
        .world_mut()
        .entity_mut(grid)
        .insert(InteractionDisabled);
    rig.app.world_mut().trigger(Activate { entity });
    rig.settle();

    assert!(rig.sent().requests.is_empty());
}

// The cell is disabled all along, so nothing but the ring changes on it.
#[test]
fn the_ring_on_a_disabled_item_goes_and_comes_back_with_the_grid() {
    let mut rig = rig(item_grid().item(icon(0).disabled(true)));
    rig.focus(0, true);
    let cell = rig.cells()[0];
    let ring = outline(&rig.app, cell);

    rig.disable(true);
    assert_eq!(outline(&rig.app, cell).color, Color::NONE);

    rig.disable(false);
    assert_eq!(outline(&rig.app, cell), ring);
}

#[test]
fn an_enabled_grid_has_its_tab_stop_and_its_disabled_items_back() {
    let items = [icon(0), icon(1).disabled(true), icon(2)];
    let mut rig = rig(item_grid().grid(3, 1).items(items));
    rig.focus(2, true);

    rig.disable(true);
    rig.disable(false);

    assert_eq!(rig.stops(), [2]);
    assert_eq!(rig.with::<InteractionDisabled>(), [1]);
}

#[test]
fn a_grid_can_be_disabled_from_the_start_and_keeps_new_items_disabled() {
    let mut rig = rig(item_grid().grid(2, 1));
    rig.disable(true);

    rig.set_items((0..4).map(icon));

    assert_eq!(rig.with::<InteractionDisabled>(), [0, 1, 2, 3]);
    assert!(rig.stops().is_empty());
}
