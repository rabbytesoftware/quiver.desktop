use super::HostSlide;

const TRAVEL: f64 = 240.0;
const COMMITS_PAST: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostSwipe {
    travelled: f64,
}

impl HostSwipe {
    pub fn feed(
        &mut self,
        towards_next: f64,
        current: usize,
        hosts: usize,
    ) -> Option<HostSlide> {
        self.travelled += towards_next;
        let slide = self.slide(current, hosts);
        if slide.is_none() {
            self.travelled = 0.0;
        }
        slide
    }

    pub fn release(
        &mut self,
        current: usize,
        hosts: usize,
    ) -> Option<usize> {
        let slide = self.slide(current, hosts);
        self.travelled = 0.0;
        slide
            .filter(|slide| slide.progress > COMMITS_PAST)
            .map(|slide| slide.to)
    }

    fn slide(
        &self,
        current: usize,
        hosts: usize,
    ) -> Option<HostSlide> {
        let to = match self.travelled {
            travelled if travelled > 0.0 => current.checked_add(1),
            travelled if travelled < 0.0 => current.checked_sub(1),
            _ => None,
        };
        to.filter(|to| *to < hosts).map(|to| HostSlide {
            from: current,
            to,
            progress: (self.travelled.abs() / TRAVEL).min(1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_host_follows_the_fingers() {
        let mut swipe = HostSwipe::default();
        let slide = |to, progress| {
            Some(HostSlide {
                from: 1,
                to,
                progress,
            })
        };
        assert_eq!(swipe.feed(60.0, 1, 3), slide(2, 0.25));
        assert_eq!(swipe.feed(-120.0, 1, 3), slide(0, 0.25));
        assert_eq!(swipe.feed(-900.0, 1, 3), slide(0, 1.0));
    }

    #[test]
    fn there_is_nothing_past_the_first_and_the_last_host() {
        for (towards_next, current) in [(-50.0, 0), (50.0, 2)] {
            let mut swipe = HostSwipe::default();
            assert_eq!(swipe.feed(towards_next, current, 3), None);
            assert_eq!(swipe, HostSwipe::default());
        }
    }

    #[test]
    fn letting_go_changes_host_only_past_two_fifths() {
        for (travelled, expected) in [(96.0, None), (97.0, Some(1))] {
            let mut swipe = HostSwipe::default();
            swipe.feed(travelled, 0, 2);
            assert_eq!(swipe.release(0, 2), expected, "{travelled}");
            assert_eq!(swipe, HostSwipe::default());
        }
    }
}
