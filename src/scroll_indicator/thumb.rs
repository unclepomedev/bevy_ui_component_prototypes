/// The shortest the thumb gets, so that it can still be seen and found when there is a lot to scroll.
const MIN_THUMB_LENGTH: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ThumbSpan {
    pub(crate) start: f32,
    pub(crate) length: f32,
}

/// Where the thumb is along a track of the length `track`, for an area that shows `visible` of `content` from
/// `offset` on. `None` when there is nothing to scroll or no room for a track.
pub(crate) fn thumb(track: f32, visible: f32, content: f32, offset: f32) -> Option<ThumbSpan> {
    if !track.is_finite() || track <= 0.0 {
        return None;
    }
    if !(visible.is_finite() && content.is_finite()) || visible <= 0.0 || content <= visible {
        return None;
    }
    let length = (track * visible / content).clamp(MIN_THUMB_LENGTH.min(track), track);
    let range = content - visible;
    let share = if offset.is_finite() {
        (offset / range).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Some(ThumbSpan {
        start: share * (track - length),
        length,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_to_scroll_gives_no_thumb() {
        assert_eq!(thumb(100.0, 100.0, 100.0, 0.0), None);
        assert_eq!(thumb(100.0, 100.0, 50.0, 0.0), None);
        assert_eq!(thumb(100.0, 0.0, 50.0, 0.0), None);
    }

    #[test]
    fn a_track_without_room_gives_no_thumb() {
        assert_eq!(thumb(0.0, 100.0, 400.0, 0.0), None);
        assert_eq!(thumb(-8.0, 100.0, 400.0, 0.0), None);
    }

    #[test]
    fn the_thumb_is_at_the_top_at_the_start_and_at_the_bottom_at_the_end() {
        let ThumbSpan { start: top, .. } = thumb(100.0, 100.0, 400.0, 0.0).unwrap();
        assert_eq!(top, 0.0);
        let ThumbSpan { start: top, length } = thumb(100.0, 100.0, 400.0, 300.0).unwrap();
        assert!((top + length - 100.0).abs() < 1e-4);
    }

    #[test]
    fn the_thumb_stays_inside_a_track_shorter_than_the_area() {
        // An area of 100 with an inset of 4 on both sides has a track of 92.
        let ThumbSpan { start: top, length } = thumb(92.0, 100.0, 400.0, 300.0).unwrap();
        assert!((top + length - 92.0).abs() < 1e-4);
        assert_eq!(length, 23.0);
    }

    #[test]
    fn the_length_is_the_share_that_is_visible() {
        let ThumbSpan { length, .. } = thumb(100.0, 100.0, 400.0, 0.0).unwrap();
        assert_eq!(length, 25.0);
    }

    #[test]
    fn the_thumb_does_not_get_shorter_than_the_minimum_nor_longer_than_the_track() {
        let ThumbSpan { length, .. } = thumb(100.0, 100.0, 1_000_000.0, 0.0).unwrap();
        assert_eq!(length, MIN_THUMB_LENGTH);
        let ThumbSpan { length, .. } = thumb(5.0, 100.0, 1_000_000.0, 0.0).unwrap();
        assert_eq!(length, 5.0);
    }

    #[test]
    fn an_offset_out_of_range_keeps_the_thumb_on_the_track() {
        for offset in [-50.0, 10_000.0] {
            let ThumbSpan { start: top, length } = thumb(92.0, 100.0, 400.0, offset).unwrap();
            assert!(top >= 0.0);
            assert!(top + length <= 92.0 + 1e-4);
        }
    }

    #[test]
    fn non_finite_input_does_not_panic() {
        let values = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0];
        for track in values {
            for visible in values {
                for content in values {
                    for offset in values {
                        if let Some(ThumbSpan { start: top, length }) =
                            thumb(track, visible, content, offset)
                        {
                            assert!(top.is_finite() && length.is_finite());
                        }
                    }
                }
            }
        }
    }
}
