use super::BuildChannel;

pub const BUILD_INDICATOR_STORAGE_KEY: &str = "quiver.buildIndicator";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BuildIndicatorSetting {
    stored: Option<bool>,
    is_shown_by_default: bool,
}

impl BuildIndicatorSetting {
    pub fn new(
        stored: Option<bool>,
        channel: BuildChannel,
    ) -> Self {
        Self {
            stored,
            is_shown_by_default: channel != BuildChannel::Stable,
        }
    }

    pub fn shown(&self) -> bool {
        self.stored.unwrap_or(self.is_shown_by_default)
    }

    pub fn changed(&self) -> bool {
        self.shown() != self.is_shown_by_default
    }

    pub fn stored(&self) -> Option<bool> {
        self.stored
    }

    pub fn set(
        &mut self,
        shown: bool,
    ) {
        self.stored = (shown != self.is_shown_by_default).then_some(shown);
    }

    pub fn reset(&mut self) {
        self.stored = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_stable_release_hides_its_builds_until_someone_asks() {
        use BuildChannel::{Beta, Dev, Hotfix, Nightly, Stable};
        for (channel, expected) in [
            (Stable, false),
            (Beta, true),
            (Hotfix, true),
            (Nightly, true),
            (Dev, true),
        ] {
            let setting = BuildIndicatorSetting::new(None, channel);
            assert_eq!(setting.shown(), expected, "{channel:?}");
        }
    }

    #[test]
    fn choosing_the_default_keeps_nothing_so_another_channel_has_its_own_default() {
        let mut on_stable = BuildIndicatorSetting::new(None, BuildChannel::Stable);
        on_stable.set(true);
        assert_eq!(
            (on_stable.shown(), on_stable.stored(), on_stable.changed()),
            (true, Some(true), true)
        );
        on_stable.set(false);
        assert_eq!(on_stable.stored(), None);
        let mut nightly = BuildIndicatorSetting::new(Some(false), BuildChannel::Nightly);
        assert!(!nightly.shown() && nightly.changed());
        nightly.reset();
        assert!(nightly.shown());
    }
}
