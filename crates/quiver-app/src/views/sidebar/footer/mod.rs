mod builds;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Window};
use quiver_state::i18n::en::{nav, sidebar as keys};
use quiver_state::settings::SettingsTab;
use quiver_state::shell::SidebarSide;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{overview_opening, tooltip, FootButton, IconButton, IconButtonLook, IconName};

use super::hosts::host_button;
use super::Sidebar;
use crate::model::Route;

const HEIGHT: f32 = 48.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 2.0;
const HALF: f32 = 0.5;
const NEW_FOLDER: &str = "sidebar.newFolder";
const SETTINGS: &str = "sidebar.settings";

pub(super) fn footer(
    sidebar: &Sidebar,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> Div {
    let is_open = sidebar.app.read(cx).overview.is_open();
    let opening = overview_opening("sidebar.foot", is_open, window, cx);
    let strength = (opening - HALF).abs() / HALF;
    let shown = match opening < HALF {
        true => usual(sidebar, cx),
        false => strip().child(new_folder(sidebar, cx)),
    };
    shown.opacity(strength)
}

fn strip() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(HEIGHT))
        .px(px(PADDING))
}

fn new_folder(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> FootButton {
    let label = sidebar.app.read(cx).t(keys::MENU_NEW_FOLDER);
    let view = cx.entity();
    FootButton::new(
        NEW_FOLDER,
        IconName::PlusBold,
        label,
        move |_, window, cx| {
            view.update(cx, |sidebar, cx| sidebar.add_folder(window, cx));
        },
    )
    .enabled(!sidebar.library.is_still)
}

fn usual(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let side = sidebar.app.read(cx).shell.sidebar_side;
    let host = match sidebar.is_resting(cx) {
        true => None,
        false => host_button(sidebar, cx),
    };
    strip()
        .when(side == SidebarSide::Right, Styled::flex_row_reverse)
        .child(settings_button(sidebar, cx))
        .children(host)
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
        .still(sidebar.is_resting(cx))
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| {
            app.update(cx, |model, cx| model.navigate(page.clone(), cx));
        })
        .child(probe(
            SETTINGS,
            Kind::Button,
            label,
            !sidebar.is_resting(cx),
            state,
        ))
}
