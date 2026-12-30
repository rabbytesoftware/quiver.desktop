use gpui::prelude::*;
use gpui::{div, px, Context, Div, FontWeight, SharedString};
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Button, TrackedText};

use super::ArrowPageView;
use crate::model::Route;
use crate::views::caption::caption;
use crate::views::hosted::hosted;

const MISSING: &str = "arrow.missing";
const DISCOVER: &str = "arrow.missing.discover";
const LABEL_LINE: f32 = 12.0;
const AROUND: f32 = 90.0;
const GAP: f32 = 10.0;
const TITLE: f32 = 44.0;
const TITLE_TRACKING: f32 = -0.04 * TITLE;
const TITLE_WIDTH: f32 = 340.0;
const ADDRESS: f32 = 12.0;
const ADDRESS_LINE: f32 = 16.0;

fn button(
    id: &'static str,
    label: String,
) -> Button {
    Button::new(id)
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
}

pub(super) fn missing(
    view: &ArrowPageView,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let palette = cx.quiver().palette;
    let tr = view.app.read(cx).translator;
    let asked = SharedString::from(view.arrow.read(cx).asked().to_owned());
    let words = tr.t(text::NOT_LOADED);
    let title = TrackedText::new(
        words.clone(),
        TITLE,
        TITLE,
        TITLE_TRACKING,
        palette.foreground,
    )
    .family(FontFamily::Display.family())
    .weight(FontWeight::SEMIBOLD)
    .wrap();
    let discover = button(DISCOVER, tr.t(text::GO_TO_DISCOVER));
    let discover = discover.on_click(cx.listener(|view, _, _, cx| {
        view.app.update(cx, |app, cx| app.navigate(Route::Home, cx));
    }));
    let address = hosted(&asked).written(|asked| {
        TrackedText::new(asked, ADDRESS, ADDRESS_LINE, 0.0, palette.muted_foreground)
            .family(FontFamily::Mono.family())
            .wrap()
    });
    div()
        .relative()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(GAP))
        .py(px(AROUND))
        .child(
            div()
                .debug_selector(|| "arrow.missing.label".into())
                .child(caption(&tr.t(text::NOT_FOUND), cx).line(LABEL_LINE)),
        )
        .child(
            div()
                .debug_selector(|| "arrow.missing.title".into())
                .max_w(px(TITLE_WIDTH))
                .child(title),
        )
        .child(
            div()
                .debug_selector(|| "arrow.missing.address".into())
                .max_w_full()
                .child(address),
        )
        .child(discover)
        .child(probe(MISSING, Kind::Other, words, true, asked))
}
