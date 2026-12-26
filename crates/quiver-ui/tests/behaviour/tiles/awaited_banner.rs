use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, Window};
use quiver_ui::{LargeCardFit, LargePlaceholder};

use super::banner_lines::{Shown, ONE_LINE, PAGE};
use crate::open;

struct Awaited(Shown);

impl Render for Awaited {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let shown = self.0;
        let awaited = LargePlaceholder::new("card", (shown.fit)(shown.width));
        let awaited = match shown.has_icon {
            true => awaited.icon(),
            false => awaited.two_lines(),
        };
        div().w(px(shown.width)).child(awaited)
    }
}

#[gpui::test]
fn what_stands_in_for_a_banner_stands_where_its_words_come(cx: &mut TestAppContext) {
    let page = Shown {
        address: ONE_LINE,
        ..PAGE
    };
    let download = Shown {
        fit: LargeCardFit::download,
        description: ONE_LINE,
        has_icon: true,
        ..page
    };
    let parts = [
        "card",
        "card.source",
        "card.name",
        "card.description",
        "card.actions",
        "card.banner",
    ];
    for shown in [page, download] {
        for width in [330.0, 618.0, 760.0, 898.0, 1002.0, 1152.0] {
            let shown = Shown { width, ..shown };
            let (_, window) = open(cx, move |_, _| Awaited(shown));
            let awaited = parts.map(|part| window.debug_bounds(part).unwrap());
            let (_, window) = open(cx, move |_, _| shown);
            let come = parts.map(|part| window.debug_bounds(part).unwrap());
            assert_eq!(awaited, come, "at {width}");
        }
    }
}
