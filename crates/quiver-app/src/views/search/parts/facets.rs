//! Narrowing chips: hosts and tags the answer actually holds, and a Clear when any is chosen.

use gpui::prelude::*;
use gpui::{div, Context, IntoElement};
use quiver_state::i18n::en::search as keys;
use quiver_state::search::{is_narrowed, toggle, Facet, FacetColumn, FacetKind};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::ActiveQuiver;

use crate::views::grid_page::counted_chip;
use crate::views::search::SearchView;

pub fn facet_row(
    view: &SearchView,
    offered: &FacetColumn,
    cx: &mut Context<SearchView>,
) -> Option<impl IntoElement> {
    let chips: Vec<(FacetKind, Facet)> = offered
        .groups()
        .into_iter()
        .flat_map(|(kind, facets)| facets.iter().map(move |facet| (kind, facet.clone())))
        .collect();
    if chips.is_empty() {
        return None;
    }
    let mut row = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(gpui::px(6.))
        .overflow_hidden();
    for (kind, facet) in chips {
        let kind_id = match kind {
            FacetKind::Type => "type",
            FacetKind::Tag => "tag",
            FacetKind::Host => "host",
        };
        let value = facet.value.clone();
        row = row.child(counted_chip(
            format!("search.facet.{kind_id}.{}", facet.value),
            facet.label.clone(),
            Some(facet.count),
            facet.is_chosen,
            cx,
            move |this: &mut SearchView, cx| {
                this.selection = toggle(&this.selection, kind, &value);
                cx.notify();
            },
        ));
    }
    let p = cx.quiver().palette;
    let clear = is_narrowed(&view.selection).then(|| {
        let text = view.app.read(cx).t(keys::NARROW_CLEAR);
        div()
            .id("search-facets-clear")
            .relative()
            .flex_none()
            .cursor_pointer()
            .text_size(gpui::px(11.5))
            .text_color(p.muted_foreground)
            .hover(|s| s.text_color(p.foreground))
            .underline()
            .on_click(cx.listener(|this, _, _, cx| {
                this.selection = Default::default();
                cx.notify();
            }))
            .child(text.clone())
            .child(probe("search.facets.clear", Kind::Button, text, true, ""))
    });
    Some(
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(gpui::px(12.))
            .child(row)
            .children(clear),
    )
}
