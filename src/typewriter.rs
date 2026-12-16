//! Reveals a passage of text one grapheme at a time. It has no look of its own: see
//! [`text_box`](crate::text_box) for one.
//!
//! Insert a [`Passage`] on an entity and it starts to type. The time is kept by the entity's
//! [`PlaybackClock`], so the app drives it with the clock's methods:
//!
//! - fast-forward: [`set_speed`](PlaybackClock::set_speed) (kept for the next passages)
//! - pause: [`pause`](PlaybackClock::pause) and [`play`](PlaybackClock::play)
//! - reveal everything: `seek(duration())`
//!
//! [`PassageRevealed`] is triggered when everything is shown. As the clock runs by real time,
//! pausing the game does not stop the typing: pause the clock too.

mod components;
mod passage;
mod punctuation;
mod timeline;

pub use self::{
    components::{Typewriter, TypingPace},
    passage::{Passage, PassageSegment, TextTone},
};

use crate::playback::{PlaybackClock, PlaybackEnded};
use bevy::prelude::*;

/// Everything of the passage on `entity` is now shown.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct PassageRevealed {
    pub entity: Entity,
}

pub(crate) struct TypewriterPlugin;
impl Plugin for TypewriterPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(start_typing).add_observer(report_revealed);
    }
}

/// Plans the reveal of an inserted passage and starts the clock.
fn start_typing(
    insert: On<Insert<Passage>>,
    mut typewriters: Query<(&Passage, &TypingPace, &mut Typewriter, &mut PlaybackClock)>,
) {
    let Ok((passage, pace, mut typewriter, mut clock)) = typewriters.get_mut(insert.entity) else {
        return;
    };
    let duration = typewriter.plan(passage, pace);
    *clock = PlaybackClock::new(duration).with_speed(clock.speed());
    clock.play();
}

fn report_revealed(
    ended: On<PlaybackEnded>,
    typewriters: Query<(), With<Typewriter>>,
    mut commands: Commands,
) {
    if typewriters.contains(ended.clock) {
        commands.trigger(PassageRevealed {
            entity: ended.clock,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::PlaybackPlugin;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct Revealed(u32);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((TimePlugin, PlaybackPlugin, TypewriterPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Revealed>()
            .add_observer(|_: On<PassageRevealed>, mut count: ResMut<Revealed>| count.0 += 1);
        app
    }

    #[test]
    fn a_passage_is_reported_once_when_all_of_it_is_shown() {
        let mut app = app();
        app.world_mut().spawn(Passage::new().text("あい"));
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(app.world().resource::<Revealed>().0, 1);
    }

    #[test]
    fn a_new_passage_restarts_the_clock_and_keeps_its_speed() {
        let mut app = app();
        let entity = app.world_mut().spawn(Passage::new().text("あ")).id();
        app.world_mut()
            .get_mut::<PlaybackClock>(entity)
            .unwrap()
            .set_speed(8.0);
        app.world_mut()
            .entity_mut(entity)
            .insert(Passage::new().text("いうえ"));

        let clock = app.world().get::<PlaybackClock>(entity).unwrap();
        assert_eq!((clock.position(), clock.speed()), (0.0, 8.0));
        assert!(clock.is_playing());
    }
}
