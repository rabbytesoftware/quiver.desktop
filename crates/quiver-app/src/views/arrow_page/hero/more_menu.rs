use gpui::{App, Context, Entity, Window};
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_ui::{open_menu, IconButton, IconName, MenuLine, MenuPlace};

use crate::views::arrow_page::ArrowPageView;
use crate::views::banner_controls::BannerControls;

const MORE: &str = "arrow.more";

pub(super) fn more_menu(
    view: &ArrowPageView,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> IconButton {
    let label = view.app.read(cx).t(text::MORE);
    let page = cx.entity();
    controls
        .icon_only(MORE, IconName::DotsThree, label)
        .on_click(move |click, window, cx| open_more(&page, MenuPlace::of(click), window, cx))
}

fn open_more(
    page: &Entity<ArrowPageView>,
    place: MenuPlace,
    window: &mut Window,
    cx: &mut App,
) {
    let view = page.read(cx);
    let Some(shown) = view.arrow.read(cx).page() else {
        return;
    };
    let actions = shown.row.menu.clone();
    let tr = view.app.read(cx).translator;
    let lines = actions
        .iter()
        .map(|action| MenuLine::item(action.label(&tr)))
        .collect();
    let page = page.clone();
    let pick = move |index: usize, _: &mut Window, cx: &mut App| {
        let Some(action) = actions.get(index).cloned() else {
            return;
        };
        page.update(cx, |view, cx| view.act(action, cx));
    };
    open_menu(place, lines, pick, window, cx);
}
