use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, Stateful};
use quiver_state::i18n::en::mock as keys;
use quiver_state::i18n::Params;
use quiver_state::settings::SettingsTab;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, TrackedText};

use crate::demo::route::hides_the_strip;
use crate::demo::Scenario;
use crate::model::{navigate, AppModel, Route};

const HEIGHT: f32 = 22.0;
const PADDING: f32 = 12.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 11.0;
const LINE: f32 = 16.5;
const TRACKING: f32 = 1.32;
const QUIET: f32 = 0.7;
const INDICATOR: &str = "mock.indicator";
const CHANGE: &str = "mock.change";

pub(super) fn mock_indicator(
    app: &AppModel,
    cx: &App,
) -> Option<Div> {
    if !app.demo || hides_the_strip() {
        return None;
    }
    let palette = cx.quiver().palette;
    let scenario = cx.try_global::<Scenario>().copied().unwrap_or_default();
    let named = Params::new().with("scenario", app.t(scenario.label()));
    let (badge, status) = (
        app.t(keys::BADGE),
        app.translator.t_with(keys::STATUS, &named),
    );
    let mark = TrackedText::new(badge.to_uppercase(), TEXT, LINE, TRACKING, palette.solid)
        .weight(FontWeight::MEDIUM);
    let strip = div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .h(px(HEIGHT))
        .px(px(PADDING))
        .bg(palette.foreground)
        .text_color(palette.solid)
        .text_size(px(TEXT))
        .line_height(px(LINE))
        .child(mark)
        .child(div().opacity(QUIET).child(status.clone()))
        .child(change_button(app))
        .child(probe(INDICATOR, Kind::Text, badge, true, status));
    Some(strip)
}

fn change_button(app: &AppModel) -> Stateful<Div> {
    let label = app.t(keys::CHANGE);
    let page = Route::Settings {
        tab: SettingsTab::Developer,
    };
    div()
        .id(CHANGE)
        .relative()
        .underline()
        .opacity(QUIET)
        .cursor_pointer()
        .hover(|style| style.opacity(1.0))
        .on_click(move |_, _, cx| navigate(cx, page.clone()))
        .child(label.clone())
        .child(probe(CHANGE, Kind::Button, label, true, ""))
}
