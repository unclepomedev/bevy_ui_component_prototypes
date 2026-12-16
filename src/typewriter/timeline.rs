//! When each grapheme appears, as pure functions: no ECS.

use super::{
    components::TypingPace,
    passage::{Passage, PassageSegment},
    punctuation::pause_after,
};
use unicode_segmentation::UnicodeSegmentation;

const MIN_INTERVAL_SCALE: f32 = 0.1;
const MAX_INTERVAL_SCALE: f32 = 10.0;
const MAX_PAUSE: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    /// Seconds from the start.
    time: f32,
    run: usize,
    /// Bytes of the run that are shown from `time` on.
    end: usize,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Timeline {
    steps: Vec<Step>,
    runs: usize,
    duration: f32,
}

/// A negative or non-finite number is taken as zero.
fn usable(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

impl Timeline {
    pub(super) fn new(passage: &Passage, pace: &TypingPace) -> Self {
        let interval = usable(pace.char_interval);
        let punctuation = usable(pace.punctuation_scale);

        let mut timeline = Self::default();
        let mut time = 0.0;
        let mut scale = 1.0;
        // Punctuation delays what follows it, so it costs nothing at the end.
        let mut trailing = 0.0;

        for segment in &passage.segments {
            match segment {
                PassageSegment::Text { text, .. } => {
                    for (start, grapheme) in text.grapheme_indices(true) {
                        time += trailing + interval * scale;
                        trailing = pause_after(grapheme) * punctuation * interval;
                        timeline.steps.push(Step {
                            time,
                            run: timeline.runs,
                            end: start + grapheme.len(),
                        });
                    }
                    timeline.runs += 1;
                }
                PassageSegment::Pause(intervals) => {
                    time += usable(*intervals).min(MAX_PAUSE) * interval;
                }
                PassageSegment::IntervalScale(value) => {
                    scale = if value.is_finite() {
                        value.clamp(MIN_INTERVAL_SCALE, MAX_INTERVAL_SCALE)
                    } else {
                        1.0
                    };
                }
            }
        }
        timeline.duration = time;
        timeline
    }

    pub(super) fn duration(&self) -> f32 {
        self.duration
    }

    pub(super) fn shown_lengths(&self, position: f32) -> Vec<usize> {
        let mut lengths = vec![0; self.runs];
        for step in self.steps.iter().take_while(|step| step.time <= position) {
            lengths[step.run] = step.end;
        }
        lengths
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACE: TypingPace = TypingPace {
        char_interval: 1.0,
        punctuation_scale: 1.0,
    };

    fn times(passage: Passage) -> Vec<f32> {
        let timeline = Timeline::new(&passage, &PACE);
        timeline.steps.iter().map(|step| step.time).collect()
    }

    #[test]
    fn graphemes_are_one_interval_apart() {
        assert_eq!(times(Passage::new().text("abc")), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn punctuation_delays_what_follows_but_not_the_end() {
        assert_eq!(times(Passage::new().text("あ、い。")), [1.0, 2.0, 7.0, 8.0]);
        let timeline = Timeline::new(&Passage::new().text("あ。"), &PACE);
        assert_eq!(timeline.duration(), 2.0);
    }

    #[test]
    fn punctuation_delays_across_segments() {
        let passage = Passage::new().text("。").emphasis("a");
        assert_eq!(times(passage), [1.0, 10.0]);
    }

    #[test]
    fn a_pause_and_an_interval_scale_apply_to_what_follows() {
        let passage = Passage::new()
            .text("a")
            .pause(3.0)
            .interval_scale(2.0)
            .text("b");
        assert_eq!(times(passage), [1.0, 6.0]);
    }

    #[test]
    fn a_pause_at_the_end_is_part_of_the_duration() {
        let timeline = Timeline::new(&Passage::new().text("a").pause(3.0), &PACE);
        assert_eq!(timeline.duration(), 4.0);
    }

    #[test]
    fn values_that_make_no_sense_are_ignored_or_clamped() {
        let passage = Passage::new()
            .pause(f32::NAN)
            .pause(-1.0)
            .interval_scale(f32::INFINITY)
            .text("a")
            .interval_scale(0.0)
            .text("b");
        assert_eq!(times(passage), [1.0, 1.1]);
    }

    #[test]
    fn what_is_shown_is_cut_between_graphemes_of_each_run() {
        let passage = Passage::new().text("か\u{3099}").emphasis("👨‍👩‍👧x");
        let timeline = Timeline::new(&passage, &PACE);
        assert_eq!(timeline.shown_lengths(0.0), [0, 0]);
        assert_eq!(timeline.shown_lengths(1.0), [6, 0]);
        assert_eq!(timeline.shown_lengths(2.0), [6, 18]);
        assert_eq!(timeline.shown_lengths(3.0), [6, 19]);
    }
}
