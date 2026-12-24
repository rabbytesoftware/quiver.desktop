mod builds;

use gpui::prelude::*;
use gpui::{div, px, Context, Div};
use quiver_state::i18n::en::nav;
use quiver_state::settings::SettingsTab;
use quiver_state::shell::SidebarSide;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, IconButton, IconButtonLook, IconName};

use super::Sidebar;
use crate::model::Route;

const HEIGHT: f32 = 48.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 2.0;
const SETTINGS: &str = "sidebar.settings";

pub(super) fn footer(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let side = sidebar.app.read(cx).shell.sidebar_side;
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(HEIGHT))
        .px(px(PADDING))
        .when(side == SidebarSide::Right, Styled::flex_row_reverse)
        .child(settings_button(sidebar, cx))
        .child(div().flex_1())
        .children(builds::readout(sidebar, cx))
}

fn settings_button(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> IconButton {
    let model = sidebar.app.read(cx);
    let label = model.t(nav::SETTINGS);
    let is_shown = matches!(model.route(), Route::Settings { .. });
    let state = match is_shown {
        true => "selected",
        false => "",
    };
    let page = Route::Settings {
        tab: SettingsTab::General,
    };
    let app = sidebar.app.clone();
    IconButton::new(SETTINGS, IconName::Gear)
        .look(IconButtonLook::Sidebar)
        .selected(is_shown)
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| {
            app.update(cx, |model, cx| model.navigate(page.clone(), cx));
        })
        .child(probe(SETTINGS, Kind::Button, label, true, state))
}
