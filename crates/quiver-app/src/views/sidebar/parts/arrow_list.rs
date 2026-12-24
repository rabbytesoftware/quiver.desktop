//! The scrolling arrow list, virtualised: only the visible rows are built.

use gpui::prelude::*;
use gpui::{div, px, uniform_list, AnyElement, Context, FontWeight, IntoElement, Window};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::library::merging::CatalogUpdate;
use quiver_state::library::tree::LibraryTree;
use quiver_state::library::LibraryArrow;
use quiver_state::sidebar::{build_list, ListInput, ListNotice, SidebarRow};
use quiver_state::store::CatalogStatus;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, FlickerSpinner, Palette, TrackedText};

use super::super::Sidebar;
use super::row::arrow_row;

pub fn arrow_list(
    sidebar: &Sidebar,
    _: &mut Window,
    cx: &mut Context<Sidebar>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let app = sidebar.app.read(cx);
    let (entries, catalog) = app
        .services
        .arrows
        .store()
        .read(|s| (s.arrows.values().cloned().collect::<Vec<_>>(), s.catalog));
    let arrows: Vec<LibraryArrow> = entries.into_iter().map(LibraryArrow::from).collect();
    let host = app.services.connections.snapshot().active_id;
    let mut tree = LibraryTree::empty(&host);
    tree.follow(&CatalogUpdate {
        host: &host,
        status: CatalogStatus::Ready,
        arrows: &arrows,
        replaced: &[],
    });
    let list = build_list(&ListInput {
        arrows: &arrows,
        tree: &tree,
        catalog,
        show_self_components: app.show_self_components,
    });
    let body = match (list.rows.is_empty(), list.notice) {
        (false, _) => {
            let rows = list.rows;
            let selected = app.route().arrow_namespace().map(str::to_owned);
            uniform_list(
                "sidebar.rows",
                rows.len(),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    rows[range]
                        .iter()
                        .filter_map(|row| match row {
                            SidebarRow::Arrow(arrow) => Some(arrow.entry.clone()),
                            SidebarRow::Folder(_) => None,
                        })
                        .map(|entry| {
                            let active = selected.as_deref()
                                == Some(quiver_state::namespace::bare_namespace(&entry.namespace));
                            arrow_row(this, entry, active, cx)
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .track_scroll(sidebar.list_scroll.clone())
            .flex_1()
            .into_any_element()
        }
        (true, Some(ListNotice::Loading)) => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(10.))
            .text_size(px(13.))
            .text_color(p.muted_foreground)
            .child(FlickerSpinner::new("sidebar-loading").size(16.))
            .child(app.t(keys::ARROWS_LOADING))
            .into_any_element(),
        (true, Some(ListNotice::Unreachable)) => notice(
            app.t(keys::ARROWS_ERROR_TITLE),
            app.t(keys::ARROWS_ERROR_BODY),
            &p,
        ),
        (true, None) => notice(
            app.t(keys::ARROWS_EMPTY_TITLE),
            app.t(keys::ARROWS_EMPTY_BODY),
            &p,
        ),
    };
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(6.))
        .child(body)
        .child(probe("sidebar.list", Kind::Other, "Arrows", true, ""))
}

fn notice(
    title: String,
    body: String,
    p: &Palette,
) -> AnyElement {
    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(10.))
        .py(px(10.))
        .child(TrackedText::new(title, 13., 21., -0.1, p.foreground).weight(FontWeight::MEDIUM))
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.muted_foreground)
                .child(body),
        )
        .child(probe("sidebar.notice", Kind::Text, "Notice", true, ""))
        .into_any_element()
}
