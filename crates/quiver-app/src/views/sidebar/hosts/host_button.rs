use gpui::prelude::*;
use gpui::{div, Context, Div};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::sidebar::{host_tabs, HostTab, OverviewEvent};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, IconButton, IconButtonLook};

use super::host_look::{icon_of, said, status_of};
use crate::model::AppModel;
use crate::views::menus::AsksForMenu;
use crate::views::sidebar::Sidebar;

const HOSTS: &str = "sidebar.hosts";

pub(in crate::views::sidebar) fn host_button(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Option<Div> {
    let model = sidebar.app.read(cx);
    let host = hosts_of(model).into_iter().find(HostTab::is_current)?;
    let status = host.status?;
    let label = model.t(keys::HOSTS);
    let app = sidebar.app.clone();
    let button = IconButton::new(HOSTS, icon_of(host.kind))
        .look(IconButtonLook::Sidebar)
        .status(status_of(status))
        .selected(model.overview.is_open())
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| {
            app.update(cx, |app, cx| {
                app.turn_overview(OverviewEvent::HostButton, cx)
            });
        })
        .child(probe(HOSTS, Kind::Button, label, true, said(status)));
    let view = cx.entity();
    let menu = move |window: &mut gpui::Window, cx: &mut gpui::App| {
        view.update(cx, |sidebar, cx| sidebar.open_host_menu(window, cx));
    };
    Some(div().flex_none().on_menu(menu).child(button))
}

pub(super) fn hosts_of(model: &AppModel) -> Vec<HostTab> {
    let services = &model.services;
    host_tabs(
        &services.connections.snapshot(),
        services.status.status(),
        model.remote_control,
    )
}
