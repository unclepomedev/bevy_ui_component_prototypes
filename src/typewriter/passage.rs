use super::components::{Typewriter, TypingPace};
use crate::playback::PlaybackClock;
use bevy::prelude::*;
use serde::Deserialize;

/// How a run of text is meant. What it looks like is up to the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum TextTone {
    #[default]
    Normal,
    Muted,
    Emphasis,
}

/// One piece of a [`Passage`].
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum PassageSegment {
    Text {
        text: String,
        #[serde(default)]
        tone: TextTone,
    },
    /// Waits for this many character intervals.
    Pause(f32),
    /// Multiplies the character interval of the text that follows: 2.0 types half as fast.
    IntervalScale(f32),
}

/// The text shown at one time, with the directions for typing it.
/// It is immutable: to show something else, insert another one.
#[derive(Component, Clone, Debug, Default, PartialEq, Deserialize)]
#[component(immutable)]
#[require(Typewriter, TypingPace, PlaybackClock = PlaybackClock::new(0.0))]
#[serde(transparent)]
pub struct Passage {
    pub segments: Vec<PassageSegment>,
}

impl Passage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toned(mut self, text: impl Into<String>, tone: TextTone) -> Self {
        self.segments.push(PassageSegment::Text {
            text: text.into(),
            tone,
        });
        self
    }

    pub fn text(self, text: impl Into<String>) -> Self {
        self.toned(text, TextTone::Normal)
    }

    pub fn muted(self, text: impl Into<String>) -> Self {
        self.toned(text, TextTone::Muted)
    }

    pub fn emphasis(self, text: impl Into<String>) -> Self {
        self.toned(text, TextTone::Emphasis)
    }

    pub fn pause(mut self, intervals: f32) -> Self {
        self.segments.push(PassageSegment::Pause(intervals));
        self
    }

    pub fn interval_scale(mut self, scale: f32) -> Self {
        self.segments.push(PassageSegment::IntervalScale(scale));
        self
    }

    /// The text segments, in order.
    pub fn runs(&self) -> impl Iterator<Item = (&str, TextTone)> {
        self.segments.iter().filter_map(|segment| match segment {
            PassageSegment::Text { text, tone } => Some((text.as_str(), *tone)),
            _ => None,
        })
    }

    /// All the text without the directions, for a backlog for example.
    pub fn plain_text(&self) -> String {
        self.runs().map(|(text, _)| text).collect()
    }
}
