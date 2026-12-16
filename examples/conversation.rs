//! Sample for verifying the text box and the scenario: a conversation read from
//! `assets/scenarios/demo.scenario.ron`.
//!
//! Execution: cargo run --example conversation
//!
//! What to verify:
//!   1. The first page is typed out, pausing after 「、」 and 「。」.
//!   2. A click, inside or outside the box, or Space while it types shows all of it at once.
//!   3. Another one shows the next page. After the last it starts over.
//!   4. While Left Ctrl is held, the typing is 8 times as fast.
//!   5. Lines do not rewrap while they are typed (narrow the window to see it).
//!   6. The first page has emphasized and muted text; the third has no speaker.

use bevy::prelude::*;
use bevy_ui_component_prototypes::{
    GlobalTheme, UiComponentPrototypesPlugin,
    playback::PlaybackClock,
    scenario::{Scenario, ScenarioEnded, ScenarioPlayer, ScenarioPlugin},
    text_box::{TextBox, TextBoxAdvance, text_box, text_box_click_area},
};

const FAST_FORWARD: f32 = 8.0;

/// Keeps the file loaded, to start over.
#[derive(Resource)]
struct Demo(Handle<Scenario>);

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, UiComponentPrototypesPlugin, ScenarioPlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, keys)
        .add_observer(restart)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut theme: ResMut<GlobalTheme>) {
    let demo: Handle<Scenario> = assets.load("scenarios/demo.scenario.ron");
    commands.insert_resource(Demo(demo.clone()));
    theme.font = assets.load("fonts/PixelMplus12-Regular.ttf").into();
    commands.spawn(Camera2d);
    commands.spawn(text_box_click_area());
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                padding: UiRect::all(px(24)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.spawn((text_box().build(), ScenarioPlayer::new(demo)));
        });
}

fn restart(ended: On<ScenarioEnded>, demo: Res<Demo>, mut commands: Commands) {
    commands
        .entity(ended.entity)
        .insert(ScenarioPlayer::new(demo.0.clone()));
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut boxes: Query<(Entity, &mut PlaybackClock), With<TextBox>>,
    mut commands: Commands,
) {
    let speed = if keys.pressed(KeyCode::ControlLeft) {
        FAST_FORWARD
    } else {
        1.0
    };
    for (entity, mut clock) in &mut boxes {
        if clock.speed() != speed {
            clock.set_speed(speed);
        }
        if keys.just_pressed(KeyCode::Space) {
            commands.trigger(TextBoxAdvance { entity });
        }
    }
}
