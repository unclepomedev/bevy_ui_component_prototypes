use super::{passage::Passage, timeline::Timeline};
use crate::playback::PlaybackClock;
use bevy::prelude::*;

/// How fast a passage is typed. A change applies from the next passage.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TypingPace {
    /// Seconds per grapheme.
    pub char_interval: f32,
    /// Strength of the pause after punctuation. 0.0 turns it off.
    pub punctuation_scale: f32,
}

impl Default for TypingPace {
    fn default() -> Self {
        Self {
            char_interval: 0.04,
            punctuation_scale: 1.0,
        }
    }
}

/// The planned reveal of the entity's [`Passage`].
#[derive(Component, Clone, Debug, Default)]
pub struct Typewriter {
    timeline: Timeline,
}

impl Typewriter {
    /// Returns the seconds the reveal takes.
    pub(super) fn plan(&mut self, passage: &Passage, pace: &TypingPace) -> f32 {
        self.timeline = Timeline::new(passage, pace);
        self.timeline.duration()
    }

    /// For each of [`Passage::runs`], how many bytes from its start are shown now.
    /// The cut is always between two graphemes.
    pub fn shown_lengths(&self, clock: &PlaybackClock) -> Vec<usize> {
        self.timeline.shown_lengths(clock.position())
    }
}
