//! Sample for verifying functionality.
//!
//! Execution: cargo run --example button_check
//!
//! What to verify:
//!   1. The five buttons in the top row change color on hover / press / release and return to normal afterward.
//!   2. [D] toggles InteractionDisabled on "target": it turns gray, clicking it emits no `Activate`, and removing the component restores it.
//!   3. [T] swaps the global theme (colors and font). The top row and "target" change; the framed panel, which has its own `Theme`, does not.
//!   4. [S] swaps the framed panel's own `Theme`. Only the panel changes.
//!   5. [N] spawns a new button inside the panel at runtime. It must appear already styled with the panel's theme (no unstyled flash).
//!   6. Tab moves keyboard focus between buttons, and a focus ring appears around the focused one;
//!      Enter / Space on it emits `Activate`. Clicking a button hides the ring again.
//!   7. "Gold" glows only while hovered (`ButtonStyle::glow`), and the glow disappears when the pointer leaves.

use bevy::{
    input::common_conditions::input_just_pressed,
    input_focus::tab_navigation::{TabGroup, TabNavigationPlugin},
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::Activate,
};
use bevy_ui_component_prototypes::{
    GlobalTheme, Theme, UiComponentPrototypesPlugin,
    button::{ButtonGlow, ButtonVariantId, icon_button},
    common::StateColors,
};

/// Marker that identifies which button emitted an `Activate` event.
#[derive(Component)]
struct Tag {
    name: &'static str,
}

/// Target whose disabled state is toggled with [D].
#[derive(Component)]
struct DisableTarget;

/// Panel that carries its own `Theme` component.
#[derive(Component)]
struct ScopedPanel;

/// Text showing the most recently activated button.
#[derive(Component)]
struct StatusText;

#[derive(Resource, Default)]
struct ActivationCount {
    total: u32,
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            TabNavigationPlugin,
            UiComponentPrototypesPlugin,
        ))
        .insert_resource(GlobalTheme(theme_for(false)))
        .init_resource::<ActivationCount>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                toggle_disabled.run_if(input_just_pressed(KeyCode::KeyD)),
                swap_global_theme.run_if(input_just_pressed(KeyCode::KeyT)),
                swap_panel_theme.run_if(input_just_pressed(KeyCode::KeyS)),
                spawn_panel_button.run_if(input_just_pressed(KeyCode::KeyN)),
            ),
        )
        .add_observer(on_activated)
        .run();
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(24.0),
                ..default()
            },
            TabGroup::default(),
        ))
        .with_children(|root| {
            spawn_variant_row(root);
            spawn_disable_target(root);
            spawn_scoped_panel(root);
            spawn_help(root);
        });
}

/// A variant of the app's own: the neutral style with the text colors changed, and a glow on hover.
const GOLD: ButtonVariantId = ButtonVariantId::new("gold");

fn with_gold(mut theme: Theme) -> Theme {
    let mut style = theme.buttons.base.clone();
    style.fg.normal = Color::srgb(1.0, 0.85, 0.3);
    style.fg.hovered = Color::srgb(1.0, 0.95, 0.6);
    style.fg.pressed = Color::srgb(0.8, 0.65, 0.2);
    style.glow = Some(ButtonGlow {
        color: StateColors {
            hovered: Color::srgba(1.0, 0.85, 0.3, 0.5),
            ..StateColors::uniform(Color::NONE)
        },
        spread: Val::Px(0.0),
        blur: Val::Px(12.0),
    });
    theme.buttons.named.insert(GOLD, style);
    theme
}

/// One button per variant. Follows the global theme.
fn spawn_variant_row(root: &mut ChildSpawnerCommands) {
    let variants = [
        ("Neutral", ButtonVariantId::NEUTRAL),
        ("Primary", ButtonVariantId::PRIMARY),
        ("Affirmative", ButtonVariantId::AFFIRMATIVE),
        ("Danger", ButtonVariantId::DANGER),
        ("Gold", GOLD),
    ];

    root.spawn(Node {
        column_gap: Val::Px(16.0),
        ..default()
    })
    .with_children(|row| {
        for (label, variant) in variants {
            row.spawn((
                icon_button().label(label).variant(variant).build(),
                Tag { name: label },
            ));
        }
    });
}

/// Target for the disabled toggle. Follows the global theme.
fn spawn_disable_target(root: &mut ChildSpawnerCommands) {
    root.spawn((
        icon_button()
            .label("target (toggle disabled with D)")
            .variant(ButtonVariantId::PRIMARY)
            .build(),
        Tag { name: "target" },
        DisableTarget,
    ));
}

/// Framed panel with its own `Theme` (unaffected by the global theme).
fn spawn_scoped_panel(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Node {
            column_gap: Val::Px(16.0),
            padding: UiRect::all(Val::Px(12.0)),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.5, 0.5, 0.6)),
        Theme::default(),
        ScopedPanel,
    ))
    .with_children(|panel| {
        for (label, variant) in [
            ("Scoped Primary", ButtonVariantId::PRIMARY),
            ("Scoped Affirmative", ButtonVariantId::AFFIRMATIVE),
        ] {
            panel.spawn((
                icon_button().label(label).variant(variant).build(),
                Tag { name: label },
            ));
        }
    });
}

/// Key bindings and the status line.
fn spawn_help(root: &mut ChildSpawnerCommands) {
    root.spawn(Text::new(
        "[D] toggle disabled on target\n\
         [T] swap GLOBAL theme (colors + font); the framed panel is unaffected\n\
         [S] swap the framed panel's own Theme only\n\
         [N] spawn a new button inside the framed panel\n\
         [Tab] move focus   [Enter / Space] activate the focused button",
    ));
    root.spawn((Text::new("Activate: (nothing yet)"), StatusText));
}

// ---------------------------------------------------------------------------
// Behavior
// ---------------------------------------------------------------------------

fn on_activated(
    trigger: On<Activate>,
    tags: Query<&Tag>,
    mut count: ResMut<ActivationCount>,
    mut status: Query<&mut Text, With<StatusText>>,
) {
    count.total += 1;
    let name = tags.get(trigger.entity).map(|t| t.name).unwrap_or("?");
    for mut text in &mut status {
        text.0 = format!("Activate: {name} (total {})", count.total);
    }
}

fn toggle_disabled(
    mut commands: Commands,
    targets: Query<(Entity, Has<InteractionDisabled>), With<DisableTarget>>,
) {
    for (entity, disabled) in &targets {
        if disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }
}

fn swap_global_theme(mut global: ResMut<GlobalTheme>, mut swapped: Local<bool>) {
    *swapped = !*swapped;
    *global = GlobalTheme(theme_for(*swapped));
}

fn swap_panel_theme(mut panels: Query<&mut Theme, With<ScopedPanel>>, mut swapped: Local<bool>) {
    *swapped = !*swapped;
    for mut theme in &mut panels {
        *theme = theme_for(*swapped);
    }
}

fn spawn_panel_button(mut commands: Commands, panels: Query<Entity, With<ScopedPanel>>) {
    for panel in &panels {
        commands.spawn((
            icon_button()
                .label("New")
                .variant(ButtonVariantId::DANGER)
                .build(),
            Tag { name: "New" },
            ChildOf(panel),
        ));
    }
}

fn theme_for(swapped: bool) -> Theme {
    let mut theme = with_gold(Theme::default());
    if swapped {
        let named = &mut theme.buttons.named;
        let primary = named.remove(&ButtonVariantId::PRIMARY);
        let affirmative = named.remove(&ButtonVariantId::AFFIRMATIVE);
        named.extend(affirmative.map(|style| (ButtonVariantId::PRIMARY, style)));
        named.extend(primary.map(|style| (ButtonVariantId::AFFIRMATIVE, style)));
        theme.font = FontSource::sans_serif();
    }
    theme
}
