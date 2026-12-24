use std::time::Duration;

use gpui::{App, Global};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WantedMotion {
    #[default]
    Full,
    Reduced,
}

impl Global for WantedMotion {}

impl WantedMotion {
    pub(crate) fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub fn install(
        self,
        cx: &mut App,
    ) {
        if Self::of(cx) == self {
            return;
        }
        cx.set_global(self);
        cx.refresh_windows();
    }

    pub(crate) fn span(
        self,
        whole: Duration,
    ) -> Duration {
        match self {
            Self::Full => whole,
            Self::Reduced => Duration::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn everything_moves_until_less_is_wanted(cx: &mut TestAppContext) {
        const SPAN: Duration = Duration::from_millis(200);
        let span = |cx: &mut App| WantedMotion::of(cx).span(SPAN);
        assert_eq!(cx.update(span), SPAN);
        for (wanted, expected) in [
            (WantedMotion::Reduced, Duration::ZERO),
            (WantedMotion::Full, SPAN),
        ] {
            cx.update(|cx| wanted.install(cx));
            assert_eq!(cx.update(span), expected, "{wanted:?}");
        }
    }
}
