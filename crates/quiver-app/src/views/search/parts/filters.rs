use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_state::i18n::en::search as text;
use quiver_state::i18n::Key;
use quiver_state::search::{is_narrowed, toggle, Facet, FacetKind, Selection};
use quiver_ui::{ActiveQuiver, FilterRow, WordButton};

use super::awaited;
use super::for_apps::for_apps;
use crate::views::caption::caption;
use crate::views::search::SearchView;

const GROUP_ABOVE: f32 = 22.0;
const ROWS_ABOVE: f32 = 6.0;
const NOTHING_TEXT: f32 = 12.5;
const NOTHING_PADDING: f32 = 8.0;
const CLEAR_TOP: f32 = -2.0;

pub(in crate::views::search) fn filters(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let apps = view
        .path
        .offers_apps()
        .then(|| group(text::FOR_LABEL, view, cx).child(for_apps(view, cx)));
    let facets: Vec<Div> = view
        .results
        .facets
        .groups()
        .into_iter()
        .filter(|(kind, facets)| *kind == FacetKind::Tag || !facets.is_empty())
        .map(|(kind, facets)| facet_group(view, kind, facets, cx))
        .collect();
    let groups = apps.into_iter().chain(facets).enumerate();
    let spaced = groups.map(|(index, group)| match index {
        0 => group,
        _ => group.mt(px(GROUP_ABOVE)),
    });
    div().relative().children(spaced).children(clear(view, cx))
}

fn group(
    title: Key,
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let selector = title.id();
    let title = view.app.read(cx).t(title);
    div().flex().flex_col().child(
        div()
            .debug_selector(|| selector.into())
            .mb(px(ROWS_ABOVE))
            .child(caption(&title, cx)),
    )
}

fn facet_group(
    view: &SearchView,
    kind: FacetKind,
    facets: &[Facet],
    cx: &Context<SearchView>,
) -> Div {
    let (title, name) = match kind {
        FacetKind::Type => (text::FACET_TYPE, "type"),
        FacetKind::Tag => (text::FACET_TAGS, "tag"),
        FacetKind::Host => (text::FACET_SOURCE, "host"),
    };
    let rows = facets.iter().map(|facet| {
        let value = facet.value.clone();
        let id = SharedString::from(format!("search.facet.{name}.{value}"));
        let choose = cx.listener(move |view: &mut SearchView, _, _, cx| {
            view.select(toggle(&view.selection, kind, &value), cx);
        });
        FilterRow::new(id, facet.label.clone(), facet.count, choose).selected(facet.is_chosen)
    });
    let nothing = facets.is_empty().then(|| nothing(text::NO_TAGS, view, cx));
    group(title, view, cx).children(rows).children(nothing)
}

pub(super) fn nothing(
    words: Key,
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    if view.results.is_asking {
        return awaited::rows();
    }
    div()
        .px(px(NOTHING_PADDING))
        .text_size(px(NOTHING_TEXT))
        .text_color(cx.quiver().palette.muted_foreground)
        .child(view.app.read(cx).t(words))
}

fn clear(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Option<Div> {
    if !is_narrowed(&view.selection) {
        return None;
    }
    let label = view.app.read(cx).t(text::NARROW_CLEAR);
    let button = WordButton::new(
        "search.facets.clear",
        label,
        cx.listener(|view, _, _, cx| {
            view.select(Selection::default(), cx);
        }),
    );
    let corner = div().absolute().right_0().top(px(CLEAR_TOP));
    Some(corner.child(button.underlined()))
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use quiver_state::search::SearchPath;

    use crate::views::search::tests::show;
    use crate::views::showing::{app_of_the_boards, click, is_shown};

    #[gpui::test]
    async fn a_tag_narrows_the_answer_and_clear_brings_it_back(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
        let (view, window) = show(&app, SearchPath::everything("server"), cx);
        let count =
            |window: &mut VisualTestContext| view.read_with(window, |view, _| view.results.count);
        let whole = count(window);
        let has_hosts = |window: &mut VisualTestContext| {
            view.read_with(window, |view, _| {
                let [.., (_, hosts)] = view.results.facets.groups();
                !hosts.is_empty()
            })
        };
        assert!(!is_shown(window, "search.facets.clear"));
        click(window, "search.facet.tag.java");
        assert!(count(window) < whole);
        assert!(has_hosts(window));
        click(window, "search.facets.clear");
        assert_eq!(count(window), whole);
    }
}
