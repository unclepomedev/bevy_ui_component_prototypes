//! Layout tests for the item grid, with the real layout of `bevy_ui` and no window or renderer: the size of the
//! frame, the place of the cells, the proportions of the images, and the wheel.

use crate::support::layout_app;
use bevy::{
    asset::RenderAssetUsages,
    camera::NormalizedRenderTarget,
    input::{mouse::MouseScrollUnit, touch::TouchPhase},
    picking::{
        backend::HitData,
        events::{Pointer, PointerScroll},
        pointer::{Location, PointerId},
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::{ComputedNode, ScrollPosition, UiGlobalTransform},
    ui_widgets::ScrollArea,
};
use bevy_ui_component_prototypes::{
    GlobalTheme,
    item_grid::{GridCell, GridItem, ImageFit, ItemGridBuilder, item_grid},
    scroll_indicator::ScrollIndicator,
};

/// An app with a theme of round numbers: a frame border of 1, a padding and a gap of 4, and cells whose border and
/// padding are 0.
fn grid_app() -> (App, Entity) {
    let (mut app, column) = layout_app();
    let mut theme = GlobalTheme::default();
    theme.item_grid.frame.shape.border_width = 1.0;
    theme.item_grid.item.frame.shape.border_width = 0.0;
    theme.item_grid.empty.frame.shape.border_width = 0.0;
    theme.item_grid_metrics.padding = 4.0;
    theme.item_grid_metrics.gap = 4.0;
    theme.item_grid_metrics.cell_padding = 0.0;
    app.insert_resource(theme);
    (app, column)
}

/// 8 x 4 cells of 64: with the padding and the border of `grid_app`, 550 x 278.
fn eight_by_four() -> ItemGridBuilder<u32> {
    item_grid().grid(8, 4).cell_size(64.0, 64.0)
}

const WHOLE: Vec2 = Vec2::new(550.0, 278.0);

fn settle(app: &mut App) {
    for _ in 0..6 {
        app.update();
    }
}

/// A grid in a column that has `room` for it.
fn spawn_in(
    app: &mut App,
    column: Entity,
    room: Vec2,
    builder: ItemGridBuilder<u32>,
) -> (Entity, Entity) {
    let mut node = app.world_mut().get_mut::<Node>(column).unwrap();
    (node.width, node.height) = (px(room.x), px(room.y));
    let grid = app
        .world_mut()
        .spawn((builder.build(), ChildOf(column)))
        .id();
    settle(app);
    let area = app
        .world()
        .get::<Children>(grid)
        .unwrap()
        .iter()
        .find(|child| app.world().get::<ScrollArea>(*child).is_some())
        .unwrap();
    (grid, area)
}

fn size(app: &App, entity: Entity) -> Vec2 {
    app.world().get::<ComputedNode>(entity).unwrap().size()
}

fn top_left(app: &App, entity: Entity) -> Vec2 {
    app.world()
        .get::<UiGlobalTransform>(entity)
        .unwrap()
        .translation
        - size(app, entity) / 2.0
}

/// How far the cells can be scrolled.
fn range(app: &App, area: Entity) -> Vec2 {
    let node = app.world().get::<ComputedNode>(area).unwrap();
    (node.content_size() - node.size()).max(Vec2::ZERO)
}

fn cells(app: &mut App) -> Vec<Entity> {
    let mut query = app.world_mut().query::<(&GridCell, Entity)>();
    let mut cells: Vec<_> = query
        .iter(app.world())
        .map(|(cell, entity)| (cell.index(), entity))
        .collect();
    cells.sort();
    cells.into_iter().map(|(_, cell)| cell).collect()
}

// ---------------------------------------------------------------------------
// Frame and cells
// ---------------------------------------------------------------------------

#[test]
fn with_room_the_frame_is_as_large_as_its_cells_need() {
    let (mut app, column) = grid_app();
    let (grid, area) = spawn_in(&mut app, column, Vec2::new(700.0, 500.0), eight_by_four());

    assert_eq!(size(&app, grid), WHOLE);
    assert_eq!(range(&app, area), Vec2::ZERO);
}

#[test]
fn without_room_the_frame_gives_way_and_the_cells_scroll() {
    let cases = [
        (Vec2::new(700.0, 200.0), Vec2::new(550.0, 200.0)),
        (Vec2::new(300.0, 500.0), Vec2::new(300.0, 278.0)),
        (Vec2::new(260.0, 200.0), Vec2::new(260.0, 200.0)),
    ];
    for (room, frame) in cases {
        let (mut app, column) = grid_app();
        let (grid, area) = spawn_in(&mut app, column, room, eight_by_four());

        assert_eq!(size(&app, grid), frame);
        assert_eq!(range(&app, area), WHOLE - frame);
        for cell in cells(&mut app) {
            assert_eq!(size(&app, cell), Vec2::splat(64.0));
        }
    }
}

#[test]
fn the_cells_are_in_rows_with_the_gap_between_them() {
    let (mut app, column) = grid_app();
    let builder = item_grid().grid(3, 2).cell_size(50.0, 30.0).gap(6.0);
    let (grid, _) = spawn_in(&mut app, column, Vec2::splat(500.0), builder);

    let origin = top_left(&app, grid) + Vec2::splat(5.0);
    for (index, cell) in cells(&mut app).into_iter().enumerate() {
        let place = Vec2::new((index % 3) as f32 * 56.0, (index / 3) as f32 * 36.0);
        assert_eq!(top_left(&app, cell), origin + place);
        assert_eq!(size(&app, cell), Vec2::new(50.0, 30.0));
    }
}

#[test]
fn a_frame_size_of_the_app_does_not_change_the_cells() {
    let (mut app, column) = grid_app();
    let builder = eight_by_four()
        .frame_width(percent(100))
        .frame_height(px(150));
    let (grid, area) = spawn_in(&mut app, column, Vec2::new(700.0, 500.0), builder);

    assert_eq!(size(&app, grid), Vec2::new(700.0, 150.0));
    assert_eq!(range(&app, area), Vec2::new(0.0, 128.0));
    for cell in cells(&mut app) {
        assert_eq!(size(&app, cell), Vec2::splat(64.0));
    }
}

#[test]
fn each_direction_that_scrolls_has_an_indicator() {
    let cases = [
        (Vec2::new(700.0, 500.0), 0),
        (Vec2::new(700.0, 200.0), 1),
        (Vec2::new(300.0, 500.0), 1),
        (Vec2::new(300.0, 200.0), 2),
    ];
    for (room, shown) in cases {
        let (mut app, column) = grid_app();
        spawn_in(&mut app, column, room, eight_by_four());

        let mut tracks = app
            .world_mut()
            .query_filtered::<&Node, With<ScrollIndicator>>();
        let count = tracks
            .iter(app.world())
            .filter(|node| node.display != Display::None)
            .count();
        assert_eq!(count, shown, "{room:?}");
    }
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

/// The size at which an image of `image` is shown in a cell of `cell`.
fn shown(image: UVec2, cell: Vec2, fit: ImageFit) -> Vec2 {
    let (mut app, column) = grid_app();
    let pixels = Image::new_fill(
        Extent3d {
            width: image.x,
            height: image.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[255; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::all(),
    );
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(pixels);
    let builder = item_grid()
        .cell_size(cell.x, cell.y)
        .image_fit(fit)
        .item(GridItem::new(1, handle));
    spawn_in(&mut app, column, Vec2::splat(500.0), builder);
    let mut images = app.world_mut().query::<(&ImageNode, &ComputedNode)>();
    images.single(app.world()).unwrap().1.size()
}

#[test]
fn a_contained_image_is_as_large_as_fits_with_its_own_proportions() {
    let square = Vec2::splat(64.0);
    for (image, cell, size) in [
        (UVec2::new(16, 16), square, Vec2::new(64.0, 64.0)),
        (UVec2::new(16, 32), square, Vec2::new(32.0, 64.0)),
        (UVec2::new(32, 16), square, Vec2::new(64.0, 32.0)),
        (UVec2::new(128, 256), square, Vec2::new(32.0, 64.0)),
        (UVec2::new(256, 128), square, Vec2::new(64.0, 32.0)),
        (UVec2::new(16, 16), Vec2::new(96.0, 48.0), Vec2::splat(48.0)),
        (UVec2::new(16, 16), Vec2::new(48.0, 96.0), Vec2::splat(48.0)),
    ] {
        assert_eq!(
            shown(image, cell, ImageFit::Contain),
            size,
            "{image} {cell}"
        );
    }
}

#[test]
fn a_stretched_image_fills_the_cell() {
    let cell = Vec2::new(96.0, 48.0);
    assert_eq!(shown(UVec2::new(16, 32), cell, ImageFit::Stretch), cell);
}

#[test]
fn an_image_of_its_own_size_is_only_ever_made_smaller() {
    let cell = Vec2::splat(64.0);
    for (image, size) in [
        (UVec2::new(16, 32), Vec2::new(16.0, 32.0)),
        (UVec2::new(32, 16), Vec2::new(32.0, 16.0)),
        (UVec2::new(128, 256), Vec2::new(32.0, 64.0)),
        (UVec2::new(256, 128), Vec2::new(64.0, 32.0)),
        // Only one of the sides does not fit.
        (UVec2::new(80, 40), Vec2::new(64.0, 32.0)),
        (UVec2::new(40, 80), Vec2::new(32.0, 64.0)),
    ] {
        assert_eq!(shown(image, cell, ImageFit::Original), size, "{image}");
    }
}

// ---------------------------------------------------------------------------
// Wheel
// ---------------------------------------------------------------------------

/// Turns the wheel over a cell, in logical pixels.
fn wheel(app: &mut App, over: Entity, x: f32, y: f32) {
    let camera = app
        .world_mut()
        .query_filtered::<Entity, With<Camera>>()
        .single(app.world())
        .unwrap();
    app.world_mut().trigger(PointerScroll {
        entity: over,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 800,
                    height: 600,
                },
                position: Vec2::ZERO,
            },
        ),
        unit: MouseScrollUnit::Pixel,
        x,
        y,
        hit: HitData::new(camera, 0.0, None, None),
        phase: TouchPhase::Moved,
    });
    app.update();
}

fn offset(app: &App, area: Entity) -> Vec2 {
    app.world().get::<ScrollPosition>(area).unwrap().0
}

fn hold_shift(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
}

/// The wheel turns that got past the grid.
#[derive(Resource, Default)]
struct Passed(Vec<Vec2>);

fn watch_outside(app: &mut App, column: Entity) {
    app.init_resource::<Passed>();
    app.world_mut().entity_mut(column).observe(
        |scroll: On<PointerScroll>, mut passed: ResMut<Passed>| {
            passed.0.push(Vec2::new(scroll.x, scroll.y));
        },
    );
}

#[test]
fn the_wheel_scrolls_up_and_down_and_with_shift_left_and_right() {
    let (mut app, column) = grid_app();
    let (_, area) = spawn_in(&mut app, column, Vec2::splat(200.0), eight_by_four());
    let cell = cells(&mut app)[0];

    wheel(&mut app, cell, 0.0, -30.0);
    assert_eq!(offset(&app, area), Vec2::new(0.0, 30.0));

    hold_shift(&mut app);
    wheel(&mut app, cell, 0.0, -50.0);
    assert_eq!(offset(&app, area), Vec2::new(50.0, 30.0));
}

// A system that turns the wheel itself sends it sideways already.
#[test]
fn a_sideways_wheel_is_not_turned_by_shift() {
    let (mut app, column) = grid_app();
    let (_, area) = spawn_in(&mut app, column, Vec2::splat(200.0), eight_by_four());
    let cell = cells(&mut app)[0];

    hold_shift(&mut app);
    wheel(&mut app, cell, -40.0, 0.0);

    assert_eq!(offset(&app, area), Vec2::new(40.0, 0.0));
}

#[test]
fn a_wheel_that_moves_the_cells_stays_in_the_grid() {
    let (mut app, column) = grid_app();
    spawn_in(&mut app, column, Vec2::splat(200.0), eight_by_four());
    watch_outside(&mut app, column);
    let cell = cells(&mut app)[0];

    wheel(&mut app, cell, 0.0, -30.0);

    assert!(app.world().resource::<Passed>().0.is_empty());
}

#[test]
fn a_wheel_that_has_nowhere_to_go_passes_the_grid_once() {
    let (mut app, column) = grid_app();
    // All the cells are shown.
    spawn_in(&mut app, column, Vec2::new(700.0, 500.0), eight_by_four());
    watch_outside(&mut app, column);
    let cell = cells(&mut app)[0];

    wheel(&mut app, cell, 0.0, -30.0);

    assert_eq!(app.world().resource::<Passed>().0, [Vec2::new(0.0, -30.0)]);
}

#[test]
fn at_the_end_of_the_cells_the_wheel_goes_on_outside() {
    let (mut app, column) = grid_app();
    let (_, area) = spawn_in(&mut app, column, Vec2::new(700.0, 200.0), eight_by_four());
    watch_outside(&mut app, column);
    let cell = cells(&mut app)[31];

    wheel(&mut app, cell, 0.0, -500.0);
    assert_eq!(offset(&app, area).y, 78.0);
    assert!(app.world().resource::<Passed>().0.is_empty());

    wheel(&mut app, cell, 0.0, -30.0);
    assert_eq!(app.world().resource::<Passed>().0.len(), 1);
}
