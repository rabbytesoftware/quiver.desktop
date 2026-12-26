use gpui::{Along, Axis, ScrollHandle};

pub(crate) const MARGIN: f32 = 4.0;
const MIN_THUMB: f32 = 20.0;
const LEAST_OVERFLOW: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScrollTrack {
    pub viewport: f32,
    pub overflow: f32,
    pub scrolled: f32,
}

impl ScrollTrack {
    pub(crate) fn of(
        handle: &ScrollHandle,
        axis: Axis,
    ) -> Self {
        Self {
            viewport: f32::from(handle.bounds().size.along(axis)),
            overflow: f32::from(handle.max_offset().along(axis)),
            scrolled: -f32::from(handle.offset().along(axis)),
        }
    }

    pub(crate) fn thumb(self) -> Option<(f32, f32)> {
        let track = self.length();
        if self.overflow <= LEAST_OVERFLOW || track <= 0.0 {
            return None;
        }
        let share = self.viewport / (self.viewport + self.overflow);
        let thumb = (share * track).clamp(MIN_THUMB.min(track), track);
        let place = (self.scrolled / self.overflow).clamp(0.0, 1.0);
        Some((thumb, place * (track - thumb)))
    }

    pub(crate) fn dragged(
        self,
        from: f32,
        distance: f32,
    ) -> Option<f32> {
        let (thumb, _) = self.thumb()?;
        let ratio = self.overflow / (self.length() - thumb).max(1.0);
        Some((from + distance * ratio).clamp(0.0, self.overflow))
    }

    fn length(self) -> f32 {
        self.viewport - 2.0 * MARGIN
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(
        content: f32,
        scrolled: f32,
    ) -> ScrollTrack {
        ScrollTrack {
            viewport: 108.0,
            overflow: content - 108.0,
            scrolled,
        }
    }

    #[test]
    fn no_thumb_when_the_content_fits() {
        assert_eq!(track(108.0, 0.0).thumb(), None);
    }

    #[test]
    fn the_thumb_is_the_share_on_screen_and_reaches_the_end() {
        assert_eq!(track(432.0, 0.0).thumb(), Some((25.0, 0.0)));
        assert_eq!(track(432.0, 324.0).thumb(), Some((25.0, 75.0)));
    }

    #[test]
    fn the_thumb_never_shrinks_below_the_minimum() {
        assert_eq!(track(100_000.0, 0.0).thumb(), Some((MIN_THUMB, 0.0)));
    }

    #[test]
    fn dragging_the_thumb_over_the_track_scrolls_all_the_content() {
        let track = track(432.0, 0.0);
        assert_eq!(track.dragged(0.0, 75.0), Some(324.0));
        assert_eq!(track.dragged(0.0, 200.0), Some(324.0), "held at the end");
        assert_eq!(track.dragged(100.0, -90.0), Some(0.0), "held at the start");
    }
}
