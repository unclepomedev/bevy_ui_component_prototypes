//! Sample for verifying the item grid.
//!
//! Execution: cargo run --example item_grid_check
//!
//! What to verify:
//!   1. "Roomy" is 8 x 4 cells and shows all of them, without a scroll indicator. The cells after the last item are
//!      empty and darker. Counts are in the bottom right corner, and one item has an "E" in the top left.
//!   2. The images keep their proportions: a tall one is not as wide as its cell, a wide one not as high.
//!   3. "Short", "Narrow" and "Both" have the same items in less room: the cells keep their size, and an indicator
//!      shows on the right, at the bottom, or on both edges without touching in the corner.
//!   4. The wheel scrolls "Short" and "Both" up and down. Shift and the wheel scroll "Narrow" and "Both" left and
//!      right.
//!   5. Hover brightens a cell that holds an item, and not an empty one. Resting the pointer on an item shows its name.
//!      The third item is disabled: it is pale, does not brighten, and still shows its name.
//!   6. [S] reverses the items, and [A] / [D] add and remove one. The cell under the pointer stays bright meanwhile.
//!      With more than 32 items "Roomy" gets another row.
//!   7. [T] swaps the global theme (the cells turn brown). "Scoped", which has its own `Theme`, does not change.
//!      It shows the images at their own size.
//!   8. Click items. The status line shows what the grid sent, and the chosen ones turn green. A click on a chosen item
//!      lets it go, except in "Both".
//!        - "Roomy": up to three. Then the others get pale, and a click on them is refused.
//!        - "Short": one.
//!        - "Narrow": any number.
//!        - "Both": one, which can be replaced but not let go.
//!        - "Scoped": none; the click only tells which item it was.
//!   9. Clicking an empty cell or the disabled item does nothing.
//!  10. Choose items and press [S]: the green goes with the items.
//!  11. Tab goes from grid to grid, to the cell that had the focus last, and a ring shows. The arrows, Home, End,
//!      PageUp and PageDown move the ring, and the grid scrolls to keep it in view. It stops on empty and disabled
//!      cells too. Enter or Space does what a click does. At an edge the status line says so, and the ring stays.
//!  12. Resting the ring on an item shows its name.
//!  13. Click a cell that is cut off at an edge of "Both": it is chosen, and the grid does not scroll.
//!  14. [X] disables "Roomy" and enables it again: meanwhile it is pale, and does not react to clicks, keys and Tab.

use bevy::{
    asset::RenderAssetUsages,
    input::common_conditions::input_just_pressed,
    input_focus::tab_navigation::{TabGroup, TabNavigationPlugin},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::InteractionDisabled,
    ui_widgets::ValueChange,
};
use bevy_ui_component_prototypes::{
    GlobalTheme, Theme, UiComponentPrototypesPlugin,
    button::ButtonLabel,
    item_grid::{
        GridEdgeReached, GridItem, GridItemActivated, GridItems, GridSelection, ImageFit, ItemGrid,
        ItemGridBuilder, SelectionRefused, item_grid,
    },
    tooltip::Tooltip,
};

/// An item of the bag: what tells it from the others is its number.
#[derive(Clone)]
struct Item {
    id: u32,
    icon: Handle<Image>,
}

#[derive(Resource)]
struct Bag {
    items: Vec<Item>,
    icons: Vec<Handle<Image>>,
    next: u32,
}

impl Bag {
    fn add(&mut self) {
        let icon = self.icons[self.next as usize % self.icons.len()].clone();
        self.items.push(Item {
            id: self.next,
            icon,
        });
        self.next += 1;
    }

    fn grid_items(&self) -> Vec<GridItem<u32>> {
        self.items.iter().map(grid_item).collect()
    }
}

fn grid_item(item: &Item) -> GridItem<u32> {
    let shown = GridItem::new(item.id, item.icon.clone())
        .disabled(item.id == 2)
        .tooltip(Tooltip::new(format!("Item {}", item.id)));
    match item.id {
        // An item the player wears: a mark of the app over the image.
        0 => shown.overlay((Text::new("E"), ButtonLabel, TextFont::from_font_size(14.0))),
        id if id % 3 == 1 => shown.count(id * 7),
        _ => shown,
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            TabNavigationPlugin,
            UiComponentPrototypesPlugin,
        ))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                change_items,
                swap_global_theme.run_if(input_just_pressed(KeyCode::KeyT)),
                toggle_disabled.run_if(input_just_pressed(KeyCode::KeyX)),
            ),
        )
        .add_observer(on_choice)
        .add_observer(on_activated)
        .add_observer(on_refused)
        .add_observer(on_edge)
        .run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    let icons = [
        (UVec2::new(32, 32), [230, 90, 80]),
        (UVec2::new(16, 32), [90, 170, 240]),
        (UVec2::new(32, 16), [240, 200, 80]),
        (UVec2::new(24, 32), [120, 210, 130]),
    ]
    .map(|(size, color)| images.add(gem(size, color)))
    .to_vec();
    let mut bag = Bag {
        items: Vec::new(),
        icons,
        next: 0,
    };
    for _ in 0..20 {
        bag.add();
    }

    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(32),
                row_gap: px(16),
                ..default()
            },
            TabGroup::default(),
        ))
        .with_children(|root| {
            spawn_panel(
                root,
                "Roomy",
                Vec2::new(600.0, 310.0),
                (grid(&bag).select_up_to(3).build(), Roomy),
            );
            spawn_panel(root, "Short", Vec2::new(600.0, 190.0), grid(&bag).build());
            spawn_panel(
                root,
                "Narrow",
                Vec2::new(300.0, 310.0),
                grid(&bag).select_any().build(),
            );
            spawn_panel(
                root,
                "Both",
                Vec2::new(300.0, 190.0),
                grid(&bag).select_one_required().build(),
            );
            let scoped = item_grid()
                .grid(3, 2)
                .image_fit(ImageFit::Original)
                .no_selection()
                .items(bag.grid_items().into_iter().take(5));
            spawn_panel(
                root,
                "Scoped (own Theme)",
                Vec2::new(260.0, 190.0),
                (scoped.build(), Theme::default(), Fixed),
            );
            root.spawn((
                Text::new("(click an item)"),
                TextFont::from_font_size(16.0),
                Status,
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::justify(Justify::Center),
            ));
        });
    commands.insert_resource(bag);
}

fn grid(bag: &Bag) -> ItemGridBuilder<u32> {
    item_grid().grid(8, 4).items(bag.grid_items())
}

/// The grid that [X] disables.
#[derive(Component)]
struct Roomy;

/// A grid whose items the keys do not change.
#[derive(Component)]
struct Fixed;

/// A name over a grid, which has `room` at the most.
fn spawn_panel(root: &mut ChildSpawnerCommands, name: &str, room: Vec2, grid: impl Bundle) {
    root.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|panel| {
        panel.spawn((Text::new(name), TextFont::from_font_size(16.0)));
        panel
            .spawn(Node {
                width: px(room.x),
                height: px(room.y),
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|slot| {
                slot.spawn(grid);
            });
    });
}

/// An ellipse that touches all four edges, so that a change of its proportions is easy to see.
fn gem(size: UVec2, [r, g, b]: [u8; 3]) -> Image {
    let pixels = (0..size.y)
        .flat_map(|y| (0..size.x).map(move |x| UVec2::new(x, y)))
        .flat_map(|at| {
            let place = (at.as_vec2() + 0.5) / size.as_vec2() * 2.0 - 1.0;
            match place.length() {
                0.0..0.45 => [255, 255, 255, 255],
                0.45..1.0 => [r, g, b, 255],
                _ => [0, 0, 0, 0],
            }
        })
        .collect();
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[derive(Component)]
struct Status;

/// The app's policy: apply what the grid asks for.
fn on_choice(
    change: On<ValueChange<GridSelection<u32>>>,
    mut commands: Commands,
    mut status: Single<&mut Text, With<Status>>,
) {
    status.0 = format!("Selection -> {:?}", change.value.keys);
    commands.entity(change.source).insert(change.value.clone());
}

fn on_activated(
    activated: On<GridItemActivated<u32>>,
    mut status: Single<&mut Text, With<Status>>,
) {
    status.0 = format!("Activated: {}", activated.key);
}

fn on_refused(_: On<SelectionRefused>, mut status: Single<&mut Text, With<Status>>) {
    status.0 = "Refused: three are chosen already".into();
}

fn on_edge(edge: On<GridEdgeReached>, mut status: Single<&mut Text, With<Status>>) {
    status.0 = format!("Edge: {:?}", edge.to);
}

fn toggle_disabled(
    roomy: Single<(Entity, Has<InteractionDisabled>), With<Roomy>>,
    mut commands: Commands,
) {
    let (grid, disabled) = *roomy;
    if disabled {
        commands.entity(grid).remove::<InteractionDisabled>();
    } else {
        commands.entity(grid).insert(InteractionDisabled);
    }
}

/// The app changes its bag, and gives the grids the items anew.
fn change_items(
    keys: Res<ButtonInput<KeyCode>>,
    mut bag: ResMut<Bag>,
    grids: Query<Entity, (With<ItemGrid>, Without<Fixed>)>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::KeyS) {
        bag.items.reverse();
    } else if keys.just_pressed(KeyCode::KeyA) {
        bag.add();
    } else if keys.just_pressed(KeyCode::KeyD) {
        bag.items.pop();
    } else {
        return;
    }
    for grid in &grids {
        commands.entity(grid).insert(GridItems(bag.grid_items()));
    }
}

fn swap_global_theme(mut global: ResMut<GlobalTheme>, mut swapped: Local<bool>) {
    *swapped = !*swapped;
    let mut theme = Theme::default();
    if *swapped {
        let bg = &mut theme.item_grid.item.frame.bg;
        bg.normal = Color::srgb(0.42, 0.27, 0.14);
        bg.hovered = Color::srgb(0.58, 0.38, 0.20);
    }
    *global = GlobalTheme(theme);
}
