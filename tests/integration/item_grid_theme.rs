//! Behavior tests for the item grid without a layout: its cells, what is in them, and how they are painted.

mod selection;

use crate::{
    probe::probe_theme,
    support::{bg, border_color, node, passes_through, red, test_app},
};
use bevy::{picking::hover::PickingInteraction, prelude::*, ui::InteractionDisabled};
use bevy_ui_component_prototypes::{
    GlobalTheme,
    button::{ButtonLabel, SlicedImage},
    item_grid::{GridCell, GridItem, GridItems, ItemGridBuilder, item_grid},
    tooltip::Tooltip,
};

#[derive(Component, Clone, Debug, PartialEq)]
struct Tag(u32);

fn icon(key: u32) -> GridItem<u32> {
    GridItem::new(key, Handle::<Image>::default())
}

/// An item that can be told from the others by what it spawns.
fn tagged(key: u32) -> GridItem<u32> {
    GridItem::content(key, Tag(key))
}

fn spawn(app: &mut App, builder: ItemGridBuilder<u32>) -> Entity {
    let grid = app.world_mut().spawn(builder.build()).id();
    app.update();
    grid
}

fn set_items(app: &mut App, grid: Entity, items: impl IntoIterator<Item = GridItem<u32>>) {
    app.world_mut()
        .entity_mut(grid)
        .insert(GridItems(items.into_iter().collect()));
    app.update();
}

fn descendants(app: &App, root: Entity) -> Vec<Entity> {
    let mut found = Vec::new();
    let mut waiting = vec![root];
    while let Some(entity) = waiting.pop() {
        if let Some(children) = app.world().get::<Children>(entity) {
            found.extend(children.iter());
            waiting.extend(children.iter());
        }
    }
    found
}

/// The cells in the order of their index.
fn cells(app: &App, grid: Entity) -> Vec<Entity> {
    let mut cells: Vec<_> = descendants(app, grid)
        .into_iter()
        .filter_map(|entity| Some((app.world().get::<GridCell>(entity)?.index(), entity)))
        .collect();
    cells.sort();
    cells.into_iter().map(|(_, cell)| cell).collect()
}

fn find<C: Component + Clone>(app: &App, root: Entity) -> Vec<C> {
    descendants(app, root)
        .into_iter()
        .filter_map(|entity| app.world().get::<C>(entity).cloned())
        .collect()
}

/// The tags that the cells hold, `None` for a cell without one.
fn tags(app: &App, grid: Entity) -> Vec<Option<u32>> {
    cells(app, grid)
        .into_iter()
        .map(|cell| find::<Tag>(app, cell).first().map(|tag| tag.0))
        .collect()
}

fn image_color(app: &App, cell: Entity) -> Color {
    find::<ImageNode>(app, cell)[0].color
}

// ---------------------------------------------------------------------------
// Cells
// ---------------------------------------------------------------------------

#[test]
fn places_without_an_item_are_empty_cells() {
    let mut app = test_app();
    let grid = spawn(
        &mut app,
        item_grid().grid(3, 2).items([tagged(1), tagged(2)]),
    );

    assert_eq!(tags(&app, grid), [Some(1), Some(2), None, None, None, None]);
}

#[test]
fn more_items_than_cells_add_whole_rows() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().grid(3, 1).items((0..4).map(tagged)));

    assert_eq!(cells(&app, grid).len(), 6);
}

#[test]
fn an_empty_item_leaves_a_cell_between_others() {
    let mut app = test_app();
    let items = [tagged(1), GridItem::empty(), tagged(2)];
    let grid = spawn(&mut app, item_grid().grid(3, 1).items(items));

    assert_eq!(tags(&app, grid), [Some(1), None, Some(2)]);
}

#[test]
fn a_grid_has_at_least_one_cell() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().grid(0, 0));

    assert_eq!(cells(&app, grid).len(), 1);
}

#[test]
fn new_items_are_shown_in_the_cells_that_are_there() {
    let mut app = test_app();
    let grid = spawn(
        &mut app,
        item_grid().grid(2, 1).items([tagged(1), tagged(2)]),
    );
    let before = cells(&app, grid);

    set_items(&mut app, grid, [tagged(2)]);

    assert_eq!(cells(&app, grid), before);
    assert_eq!(tags(&app, grid), [Some(2), None]);
}

#[test]
fn the_rows_come_and_go_with_the_items() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().grid(2, 1));
    let before = cells(&app, grid);

    set_items(&mut app, grid, (0..5).map(tagged));
    assert_eq!(
        tags(&app, grid),
        [Some(0), Some(1), Some(2), Some(3), Some(4), None]
    );

    set_items(&mut app, grid, []);
    assert_eq!(cells(&app, grid), before);
    assert_eq!(tags(&app, grid), [None, None]);
}

#[test]
fn a_cell_bundle_is_on_every_cell_also_on_the_ones_that_come_later() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().grid(2, 1).cell_bundle(Tag(9)));
    set_items(&mut app, grid, (0..3).map(icon));

    let cells = cells(&app, grid);
    assert_eq!(cells.len(), 4);
    for cell in cells {
        assert_eq!(app.world().get::<Tag>(cell), Some(&Tag(9)));
    }
}

// ---------------------------------------------------------------------------
// What is in a cell
// ---------------------------------------------------------------------------

#[test]
fn an_item_shows_its_count_and_its_overlays() {
    let mut app = test_app();
    let item = icon(1).count(12).overlay(Tag(3)).overlay(Tag(4));
    let grid = spawn(&mut app, item_grid().item(item));

    let cell = cells(&app, grid)[0];
    assert_eq!(find::<Text>(&app, cell)[0].0, "12");
    let mut overlays: Vec<_> = find::<Tag>(&app, cell).iter().map(|tag| tag.0).collect();
    overlays.sort();
    assert_eq!(overlays, [3, 4]);
}

#[test]
fn everything_in_a_cell_lets_the_pointer_through() {
    let mut app = test_app();
    let item = icon(1).count(12).overlay(Tag(3));
    let grid = spawn(&mut app, item_grid().items([item, tagged(2)]).grid(2, 1));

    for cell in cells(&app, grid) {
        assert!(app.world().get::<Pickable>(cell).is_none());
        for part in descendants(&app, cell) {
            assert!(passes_through(app.world().get::<Pickable>(part).unwrap()));
        }
    }
}

// The app decides when a part of its own takes the pointer.
#[test]
fn a_part_of_the_app_keeps_its_own_pickable() {
    let mut app = test_app();
    let item = icon(1).overlay((Tag(3), Pickable::default()));
    let grid = spawn(&mut app, item_grid().item(item));

    let part = descendants(&app, grid)
        .into_iter()
        .find(|entity| app.world().get::<Tag>(*entity).is_some())
        .unwrap();
    assert_eq!(
        app.world().get::<Pickable>(part),
        Some(&Pickable::default())
    );
}

#[test]
fn a_disabled_item_disables_its_cell_until_another_takes_its_place() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().item(icon(1).disabled(true)));
    let cell = cells(&app, grid)[0];
    assert!(app.world().get::<InteractionDisabled>(cell).is_some());

    set_items(&mut app, grid, [icon(2)]);

    assert!(app.world().get::<InteractionDisabled>(cell).is_none());
    let style = probe_theme().item_grid.item;
    assert_eq!(bg(&app, cell), style.frame.bg.normal);
}

#[test]
fn the_tooltip_of_an_item_goes_with_it() {
    let mut app = test_app();
    let item = icon(1).tooltip(Tooltip::new("Sword"));
    let grid = spawn(&mut app, item_grid().item(item));
    let cell = cells(&app, grid)[0];
    assert_eq!(app.world().get::<Tooltip>(cell).unwrap().text, "Sword");

    set_items(&mut app, grid, [icon(2)]);
    assert!(app.world().get::<Tooltip>(cell).is_none());
}

#[test]
fn a_tooltip_of_the_app_stays_when_the_items_change() {
    let mut app = test_app();
    let builder = item_grid().cell_bundle(Tooltip::new("A cell"));
    let grid = spawn(&mut app, builder.item(icon(1)));

    set_items(&mut app, grid, [icon(2)]);

    let cell = cells(&app, grid)[0];
    assert_eq!(app.world().get::<Tooltip>(cell).unwrap().text, "A cell");
}

// ---------------------------------------------------------------------------
// Look
// ---------------------------------------------------------------------------

#[test]
fn a_cell_is_painted_by_whether_it_holds_an_item() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().grid(2, 1).item(icon(1)));

    let cells = cells(&app, grid);
    let style = probe_theme().item_grid;
    for (cell, style) in cells.into_iter().zip([style.item, style.empty]) {
        assert_eq!(bg(&app, cell), style.frame.bg.normal);
        assert_eq!(
            border_color(&app, cell),
            BorderColor::all(style.frame.border.normal)
        );
        let node = node(&app, cell);
        assert_eq!(node.border, UiRect::all(Val::Px(3.0)));
        assert_eq!(node.border_radius, BorderRadius::all(Val::Px(5.0)));
        assert_eq!(node.padding, UiRect::all(Val::Px(2.0)));
    }
}

#[test]
fn a_cell_that_gets_an_item_changes_its_look() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid());
    let cell = cells(&app, grid)[0];

    set_items(&mut app, grid, [icon(1)]);

    let style = probe_theme().item_grid.item;
    assert_eq!(bg(&app, cell), style.frame.bg.normal);
    assert_eq!(image_color(&app, cell), style.image.normal);
}

#[test]
fn the_image_and_the_count_follow_the_state_of_the_cell() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().item(icon(1).count(2)));
    let cell = cells(&app, grid)[0];
    let style = probe_theme().item_grid.item;

    app.world_mut()
        .entity_mut(cell)
        .insert(PickingInteraction::Hovered);
    app.update();
    assert_eq!(bg(&app, cell), style.frame.bg.hovered);
    assert_eq!(image_color(&app, cell), style.image.hovered);
    assert_eq!(find::<TextColor>(&app, cell)[0].0, style.frame.fg.hovered);

    app.world_mut().entity_mut(cell).insert(InteractionDisabled);
    app.update();
    assert_eq!(image_color(&app, cell), style.image.disabled);
}

#[test]
fn the_count_has_the_font_and_the_shadow_of_the_theme() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().item(icon(1).count(2)));

    let font = &find::<TextFont>(&app, grid)[0];
    assert_eq!(font.font_size, FontSize::Px(13.0));
    assert_eq!(font.font, probe_theme().font);
    let shadow = find::<TextShadow>(&app, grid)[0];
    assert_eq!(shadow, probe_theme().item_grid.count_shadow);
}

// A label of the app takes the color and the font, and keeps the size it was given.
#[test]
fn a_label_of_the_app_keeps_its_size() {
    let mut app = test_app();
    let label = (
        Text::new("E"),
        ButtonLabel,
        TextFont {
            font_size: FontSize::Px(31.0),
            ..default()
        },
    );
    let grid = spawn(&mut app, item_grid().item(GridItem::content(1, label)));

    assert_eq!(
        find::<TextFont>(&app, grid)[0].font_size,
        FontSize::Px(31.0)
    );
    let style = probe_theme().item_grid.item;
    assert_eq!(find::<TextColor>(&app, grid)[0].0, style.frame.fg.normal);
}

#[test]
fn a_sliced_surface_is_drawn_on_the_cell_and_not_on_the_item() {
    let mut app = test_app();
    let mut theme = probe_theme();
    theme.item_grid.item.frame.surface = Some(SlicedImage::tiled(Handle::default(), 4.0));
    app.insert_resource(GlobalTheme(theme));
    let grid = spawn(&mut app, item_grid().item(icon(1)));

    let cell = cells(&app, grid)[0];
    let surface = app.world().get::<ImageNode>(cell).unwrap();
    assert!(matches!(surface.image_mode, NodeImageMode::Sliced(_)));
    let item = &find::<ImageNode>(&app, cell)[0];
    assert!(matches!(item.image_mode, NodeImageMode::Auto));
}

#[test]
fn the_frame_and_the_cells_follow_the_global_theme_but_not_a_scoped_one() {
    let mut app = test_app();
    let grid = spawn(&mut app, item_grid().item(icon(1).count(1)));
    let scope = app.world_mut().spawn(probe_theme()).id();
    let scoped = app
        .world_mut()
        .spawn((item_grid().item(icon(1)).build(), ChildOf(scope)))
        .id();
    app.update();

    let mut changed = probe_theme();
    changed.item_grid.frame.bg = red();
    changed.item_grid.item.frame.bg.normal = red();
    changed.item_grid.item.image.normal = red();
    changed.item_grid_metrics.count_font_size = FontSize::Px(29.0);
    changed.item_grid.count_shadow.color = red();
    app.insert_resource(GlobalTheme(changed));
    app.update();

    let cell = cells(&app, grid)[0];
    assert_eq!(bg(&app, grid), red());
    assert_eq!(bg(&app, cell), red());
    assert_eq!(image_color(&app, cell), red());
    assert_eq!(
        find::<TextFont>(&app, cell)[0].font_size,
        FontSize::Px(29.0)
    );
    assert_eq!(find::<TextShadow>(&app, cell)[0].color, red());
    let style = probe_theme().item_grid;
    assert_eq!(bg(&app, scoped), style.frame.bg);
    assert_eq!(bg(&app, cells(&app, scoped)[0]), style.item.frame.bg.normal);
}
