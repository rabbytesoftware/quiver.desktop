use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, Hsla, SharedString};

use crate::progress::share_bar::ShareBar;
use crate::text::hosted::hosted_text::HostedText;

const WIDEST_PERCENT: &str = "100%";
const GAP: f32 = 6.0;

#[derive(Debug, Clone, PartialEq)]
pub enum RowNote {
    Words(HostedText),
    Share {
        fraction: f32,
        percent: SharedString,
    },
}

impl RowNote {
    pub(super) fn into_element(
        self,
        ink: Hsla,
    ) -> AnyElement {
        match self {
            Self::Words(words) => words.on_one_line().into_any_element(),
            Self::Share { fraction, percent } => share(fraction, percent, ink).into_any_element(),
        }
    }
}

impl<T: Into<HostedText>> From<T> for RowNote {
    fn from(words: T) -> Self {
        Self::Words(words.into())
    }
}

fn share(
    fraction: f32,
    percent: SharedString,
    ink: Hsla,
) -> Div {
    let bar = div()
        .debug_selector(|| "row-note.bar".into())
        .flex_1()
        .min_w_0()
        .child(ShareBar { fraction, ink });
    let percent = div()
        .debug_selector(|| "row-note.percent".into())
        .relative()
        .flex_none()
        .child(div().invisible().child(WIDEST_PERCENT))
        .child(div().absolute().top_0().right_0().child(percent));
    div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .child(bar)
        .child(percent)
}

#[cfg(test)]
mod tests {
    use gpui::{black, point, size, AvailableSpace, Bounds, Pixels, TestAppContext};

    use super::*;

    const WIDTH: f32 = 120.0;
    const A_PIXEL_AT_MOST: Pixels = px(1.0);

    #[gpui::test]
    fn the_bar_and_the_percentage_keep_their_places_as_the_number_grows(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        let mut places = |fraction: f32, percent: &'static str| -> [Bounds<Pixels>; 3] {
            let room = size(px(WIDTH), px(20.0)).map(AvailableSpace::Definite);
            cx.draw(point(px(0.0), px(0.0)), room, |_, _| {
                let percent = percent.into();
                let note = RowNote::Share { fraction, percent };
                div().w_full().child(note.into_element(black()))
            });
            ["row-note.bar", "row-note.percent", "progress-done"]
                .map(|part| cx.debug_bounds(part).expect(part))
        };
        let [bar, percent, _] = places(0.05, "5%");
        for (fraction, words) in [(0.05, "5%"), (0.5, "50%"), (1.0, "100%")] {
            let [bar_now, percent_now, done] = places(fraction, words);
            assert_eq!((bar_now, percent_now), (bar, percent), "{words}");
            assert_eq!(
                done.size.width,
                (bar.size.width * fraction).round(),
                "{words}"
            );
        }
        assert_eq!(bar.right() + px(GAP), percent.left());
        assert_eq!(percent.right(), px(WIDTH));
    }
}
