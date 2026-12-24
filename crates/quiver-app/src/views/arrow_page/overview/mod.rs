mod readme;
mod requirements;

use gpui::prelude::*;
use gpui::{div, Context, Div, Window};
use quiver_state::arrow_details::page::ArrowPage;

pub(super) use self::readme::Readme;
use super::ArrowPageView;

pub(super) fn overview(
    view: &ArrowPageView,
    page: &ArrowPage,
    window: &mut Window,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let tr = view.app.read(cx).translator;
    let readme = view.readme.drawn(window, cx);
    div()
        .flex_1()
        .min_w_0()
        .children(readme)
        .children(requirements::requirements(&page.requirements, &tr, cx))
}
