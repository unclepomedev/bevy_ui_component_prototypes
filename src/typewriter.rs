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
//! As the clock runs by real time, pausing the game does not stop the typing: pause the clock too.

mod components;
mod passage;
mod punctuation;
mod timeline;

pub use self::{
    components::{Typewriter, TypingPace},
    passage::{Passage, PassageSegment, TextTone},
};

use crate::playback::PlaybackClock;
use bevy::prelude::*;

pub(crate) struct TypewriterPlugin;
impl Plugin for TypewriterPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(start_typing);
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::PlaybackPlugin;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((TimePlugin, PlaybackPlugin, TypewriterPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app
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
