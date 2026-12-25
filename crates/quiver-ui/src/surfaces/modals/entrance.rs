use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::style::ids::child_id;

const FADE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::new(0.4, 0.0, 0.2, 1.0)),
};
const WHOLE: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Entrance {
    #[default]
    Fading,
    AtOnce,
}

impl Entrance {
    pub(crate) fn opacity(
        self,
        id: &ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> f32 {
        match self {
            Self::Fading => entered(child_id(id, "fade"), FADE, window, cx),
            Self::AtOnce => WHOLE,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{div, Context, IntoElement, Render, TestAppContext};

    use super::*;

    const HALF: Duration = Duration::from_millis(100);

    #[derive(Default)]
    struct Shown([f32; 2]);

    impl Render for Shown {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let entrances = [Entrance::Fading, Entrance::AtOnce];
            self.0 = entrances.map(|entrance| entrance.opacity(&"modal".into(), window, cx));
            div()
        }
    }

    #[gpui::test]
    fn a_dialog_fades_in_on_its_curve_or_is_there_at_once(cx: &mut TestAppContext) {
        let (shown, cx) = cx.add_window_view(|_, _| Shown::default());
        assert_eq!(shown.read_with(cx, |shown, _| shown.0), [0.0, 1.0]);
        for (at, wanted) in [("halfway", 0.775), ("at the end", 1.0)] {
            cx.executor().advance_clock(HALF);
            shown.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            let [fading, at_once] = shown.read_with(cx, |shown, _| shown.0);
            assert!((fading - wanted).abs() < 0.01, "{at}: {fading}");
            assert_eq!(at_once, 1.0, "{at}");
        }
    }
}
