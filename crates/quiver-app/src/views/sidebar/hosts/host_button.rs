use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Context, Div, Window};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::sidebar::{host_tabs, HostTab, OverviewEvent};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{IconButton, IconButtonLook, MenuPlace};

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
    let is_resting = sidebar.is_resting(cx);
    let (app, tab) = (
        sidebar.app.clone(),
        sidebar.hosts.tabs.of(&host.id).cloned(),
    );
    let button = IconButton::new(HOSTS, icon_of(host.kind))
        .look(IconButtonLook::Sidebar)
        .still(is_resting)
        .status(status_of(status))
        .selected(model.overview.is_open())
        .focus_through(&sidebar.hosts.button)
        .on_click(move |event, window, cx| {
            let is_open = app.update(cx, |app, cx| {
                app.turn_overview(OverviewEvent::HostButton, cx);
                app.overview.is_open()
            });
            let is_opened_by_key = is_open && matches!(event, ClickEvent::Keyboard(_));
            if let Some(tab) = tab.as_ref().filter(|_| is_opened_by_key) {
                window.focus(tab);
            }
        })
        .child(probe(HOSTS, Kind::Button, label, !is_resting, said(status)));
    if is_resting {
        return Some(div().flex_none().child(button));
    }
    let view = cx.entity();
    let menu = move |place: MenuPlace, window: &mut Window, cx: &mut App| {
        view.update(cx, |sidebar, cx| sidebar.open_host_menu(place, window, cx));
    };
    Some(div().flex_none().on_menu(menu).child(button))
}

pub(super) fn hosts_of(model: &AppModel) -> Vec<HostTab> {
    let services = &model.services;
    host_tabs(
        &services.connections.snapshot(),
        &model.crossing.snapshot(),
        services.status.status(),
        model.remote_control,
    )
}
