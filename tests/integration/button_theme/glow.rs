//! Tests of the glow (a `BoxShadow` per state) and of icons that keep their own size.

use super::{primary, primary_mut, spawn_primary};
use crate::{probe::probe_theme, support::test_app};
use bevy::{picking::hover::PickingInteraction, prelude::*};
use bevy_ui_component_prototypes::{
    GlobalTheme,
    button::{
        ButtonAccent, ButtonGlow, ButtonIcon, ButtonVariant, ButtonVariantId, IconButton,
        KeepIconSize,
    },
    common::StateColors,
};

fn lit() -> Color {
    Color::srgb(1.0, 0.3, 0.7)
}

/// Glows only while hovered.
fn hover_glow() -> ButtonGlow {
    ButtonGlow {
        color: StateColors {
            hovered: lit(),
            ..StateColors::uniform(Color::NONE)
        },
        spread: Val::Px(1.0),
        blur: Val::Px(12.0),
    }
}

fn shadow(app: &App, button: Entity) -> Option<BoxShadow> {
    app.world().get::<BoxShadow>(button).cloned()
}

#[test]
fn the_glow_follows_the_state_and_a_transparent_state_has_no_shadow() {
    let mut app = test_app();
    let mut theme = probe_theme();
    primary_mut(&mut theme).glow = Some(hover_glow());
    app.insert_resource(GlobalTheme(theme));
    let button = spawn_primary(&mut app);
    app.update();
    assert_eq!(shadow(&app, button), None);

    app.world_mut()
        .entity_mut(button)
        .insert(PickingInteraction::Hovered);
    app.update();
    assert_eq!(
        shadow(&app, button),
        Some(BoxShadow::new(
            lit(),
            Val::ZERO,
            Val::ZERO,
            Val::Px(1.0),
            Val::Px(12.0)
        ))
    );

    app.world_mut()
        .entity_mut(button)
        .insert(PickingInteraction::None);
    app.update();
    assert_eq!(shadow(&app, button), None);
}

#[test]
fn a_lit_glow_does_not_replace_the_apps_own_shadow() {
    let mut app = test_app();
    let mut theme = probe_theme();
    primary_mut(&mut theme).glow = Some(hover_glow());
    app.insert_resource(GlobalTheme(theme));
    let button = spawn_primary(&mut app);
    let own = BoxShadow::new(Color::BLACK, px(4), px(4), px(0), px(8));
    app.world_mut().entity_mut(button).insert(own.clone());

    for state in [PickingInteraction::Hovered, PickingInteraction::None] {
        app.world_mut().entity_mut(button).insert(state);
        app.update();
        assert_eq!(shadow(&app, button), Some(own.clone()));
    }
}

#[test]
fn a_style_without_a_glow_leaves_the_apps_own_shadow_alone() {
    let mut app = test_app();
    let button = spawn_primary(&mut app);
    let own = BoxShadow::new(Color::BLACK, px(4), px(4), px(0), px(8));
    app.world_mut().entity_mut(button).insert(own.clone());

    app.update();
    app.world_mut()
        .entity_mut(button)
        .insert(PickingInteraction::Hovered);
    app.update();

    assert_eq!(shadow(&app, button), Some(own));
}

#[test]
fn a_theme_change_that_drops_the_glow_removes_the_crates_shadow() {
    let mut app = test_app();
    let mut glowing = probe_theme();
    primary_mut(&mut glowing).glow = Some(hover_glow());
    app.insert_resource(GlobalTheme(glowing));
    let button = spawn_primary(&mut app);
    app.world_mut()
        .entity_mut(button)
        .insert(PickingInteraction::Hovered);
    app.update();
    assert!(shadow(&app, button).is_some());

    let mut plain = probe_theme();
    assert!(primary(&plain).glow.is_none());
    primary_mut(&mut plain).glow = None;
    app.insert_resource(GlobalTheme(plain));
    app.update();

    assert_eq!(shadow(&app, button), None);
}

#[test]
fn an_icon_that_keeps_its_size_is_colored_but_not_squared() {
    let mut app = test_app();
    app.insert_resource(GlobalTheme(probe_theme()));
    let world = app.world_mut();
    let button = world
        .spawn((IconButton, ButtonVariant::Named(ButtonVariantId::PRIMARY)))
        .id();
    let ornament_node = Node {
        width: Val::Px(64.0),
        height: Val::Px(16.0),
        ..default()
    };
    let kept = world
        .spawn((
            ButtonIcon,
            ButtonAccent,
            KeepIconSize,
            ImageNode::default(),
            ornament_node.clone(),
            ChildOf(button),
        ))
        .id();
    let squared = world
        .spawn((
            ButtonIcon,
            ImageNode::default(),
            ornament_node,
            ChildOf(button),
        ))
        .id();

    app.update();

    let world = app.world();
    let kept_node = world.get::<Node>(kept).unwrap();
    assert_eq!(kept_node.width, Val::Px(64.0));
    assert_eq!(kept_node.height, Val::Px(16.0));
    let accent = primary(&probe_theme()).accent.unwrap();
    assert_eq!(world.get::<ImageNode>(kept).unwrap().color, accent.normal);

    let squared_node = world.get::<Node>(squared).unwrap();
    assert_eq!(squared_node.width, squared_node.height);
}
