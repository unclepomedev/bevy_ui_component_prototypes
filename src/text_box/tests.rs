use super::*;
use crate::{
    GlobalTheme,
    playback::{PlaybackClock, PlaybackPlugin},
    typewriter::{Passage, TypewriterPlugin},
};
use bevy::time::{TimePlugin, TimeUpdateStrategy};
use std::time::Duration;

#[derive(Resource, Default)]
struct NextCount(u32);

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((TimePlugin, PlaybackPlugin, TypewriterPlugin, TextBoxPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<GlobalTheme>()
        .init_resource::<NextCount>()
        .add_observer(|_: On<TextBoxNext>, mut count: ResMut<NextCount>| count.0 += 1);
    app
}

/// What is shown, and what is still unseen.
fn text(app: &mut App) -> (String, String) {
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&Children, With<components::TextBoxBody>>();
    let spans: Vec<Entity> = bodies.single(world).unwrap().to_vec();
    let mut text = (String::new(), String::new());
    for span in spans {
        let part = world.get::<components::RunSpan>(span).unwrap();
        let out = if part.shown { &mut text.0 } else { &mut text.1 };
        out.push_str(&world.get::<TextSpan>(span).unwrap().0);
    }
    text
}

fn advance_box(app: &mut App, entity: Entity) {
    app.world_mut().trigger(TextBoxAdvance { entity });
    app.update();
}

#[test]
fn advancing_shows_all_first_and_then_asks_for_the_next() {
    let mut app = app();
    let entity = app
        .world_mut()
        .spawn(
            text_box()
                .passage(Passage::new().text("あい。うえ"))
                .build(),
        )
        .id();
    app.update();
    app.update();

    advance_box(&mut app, entity);
    assert_eq!(text(&mut app), ("あい。うえ".into(), String::new()));
    assert_eq!(app.world().resource::<NextCount>().0, 0);

    advance_box(&mut app, entity);
    assert_eq!(app.world().resource::<NextCount>().0, 1);
}

#[test]
fn another_passage_replaces_the_text() {
    let mut app = app();
    let entity = app
        .world_mut()
        .spawn(text_box().passage(Passage::new().text("まえ")).build())
        .id();
    app.update();

    app.world_mut()
        .entity_mut(entity)
        .insert(Passage::new().text("つ").emphasis("ぎ"));
    app.update();

    let (shown, hidden) = text(&mut app);
    assert_eq!(shown + &hidden, "つぎ");
}

/// What the name line shows, and whether it takes room.
fn name_line(app: &mut App) -> (String, Display) {
    let world = app.world_mut();
    let mut names = world.query_filtered::<(&Text, &Node), With<components::TextBoxName>>();
    let (text, node) = names.single(world).unwrap();
    (text.0.clone(), node.display)
}

#[test]
fn the_name_line_keeps_its_room_without_a_speaker() {
    let mut app = app();
    let entity = app
        .world_mut()
        .spawn(text_box().speaker("案内人").build())
        .id();
    app.update();
    assert_eq!(name_line(&mut app), ("案内人".into(), Display::Flex));

    app.world_mut()
        .entity_mut(entity)
        .insert(Speaker::default());
    app.update();
    let (text, display) = name_line(&mut app);
    assert_eq!(display, Display::Flex);
    assert_eq!(text, "\u{00A0}");
}

#[test]
fn a_paused_box_does_not_advance() {
    let mut app = app();
    let entity = app
        .world_mut()
        .spawn(text_box().passage(Passage::new().text("あい")).build())
        .id();
    app.world_mut()
        .get_mut::<PlaybackClock>(entity)
        .unwrap()
        .pause();

    advance_box(&mut app, entity);
    assert_eq!(text(&mut app), (String::new(), "あい".into()));
}
