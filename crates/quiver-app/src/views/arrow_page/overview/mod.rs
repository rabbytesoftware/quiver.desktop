mod readme;
mod readme_list;
mod readme_text;
mod requirements;

use gpui::prelude::*;
use gpui::{div, Context, Div, Window};
use quiver_state::arrow_details::page::ArrowPage;

pub(super) use self::readme::{Readme, ABOVE_A_BLOCK};
pub(super) use self::readme_text::FIRST_HEADING_HEIGHT;
use super::ArrowPageView;

pub(super) fn overview(
    view: &ArrowPageView,
    page: &ArrowPage,
    window: &mut Window,
    cx: &mut Context<ArrowPageView>,
) -> Option<Div> {
    let tr = view.app.read(cx).translator;
    let readme = view.readme.drawn(window, cx);
    let requirements = requirements::requirements(&page.requirements, &tr, cx);
    if readme.is_none() && requirements.is_none() {
        return None;
    }
    let shown = div().flex_1().min_w_0();
    Some(shown.children(readme).children(requirements))
}
