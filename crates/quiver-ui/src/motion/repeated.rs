use gpui::App;

use crate::motion::wanted_motion::WantedMotion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Repeated {
    Spinner,
    UnknownProgress,
    RunningDots,
    DownloadingDots,
    Sheen,
}

impl Repeated {
    fn is_essential(self) -> bool {
        match self {
            Self::Spinner | Self::UnknownProgress => true,
            Self::RunningDots | Self::DownloadingDots | Self::Sheen => false,
        }
    }

    pub(crate) fn goes_on(
        self,
        cx: &App,
    ) -> bool {
        WantedMotion::of(cx) == WantedMotion::Full || self.is_essential()
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn only_what_says_that_work_goes_on_repeats_when_less_motion_is_wanted(
        cx: &mut TestAppContext
    ) {
        let every = [
            Repeated::Spinner,
            Repeated::UnknownProgress,
            Repeated::RunningDots,
            Repeated::DownloadingDots,
            Repeated::Sheen,
        ];
        for (wanted, expected) in [
            (WantedMotion::Full, [true, true, true, true, true]),
            (WantedMotion::Reduced, [true, true, false, false, false]),
        ] {
            cx.update(|cx| wanted.install(cx));
            let go_on = cx.read(|cx| every.map(|repeated| repeated.goes_on(cx)));
            assert_eq!(go_on, expected, "{wanted:?}");
        }
    }
}
