use gpui::prelude::*;
use gpui::{Context, Entity, Render, SharedString, Window};
use quiver_state::i18n::en::{nav, sidebar as keys};
use quiver_state::settings::SettingsTab;
use quiver_state::shell::SidebarSide;
use quiver_state::sidebar::{HostTab as Host, OverviewEvent};
use quiver_theme::gradient::SidebarSide as PaintedSide;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{HostRail, HostTab, IconName};

use super::host_button::hosts_of;
use super::host_look::{icon_of, said, status_of};
use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::sidebar::Sidebar;

const RAIL: &str = "hosts.rail";
const ADD: &str = "hosts.add";

pub struct HostsRail {
    app: Entity<AppModel>,
    sidebar: Entity<Sidebar>,
}

impl HostsRail {
    pub fn new(
        app: Entity<AppModel>,
        sidebar: Entity<Sidebar>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        observe_store(cx, services.connections.store());
        observe_store(cx, services.status.store());
        Self { app, sidebar }
    }

    fn tab(
        &self,
        host: Host,
    ) -> HostTab {
        let id: SharedString = format!("hosts.tab.{}", host.id).into();
        let state = host.status.map_or("", said);
        let report = probe(id.clone(), Kind::Tab, host.name.clone(), true, state);
        let tab = HostTab::new(id, host.name.clone(), icon_of(host.kind));
        let tab = match host.status {
            Some(status) => tab.status(status_of(status)).selected(true),
            None => tab,
        };
        let sidebar = self.sidebar.clone();
        tab.on_click(move |_, _, cx| {
            sidebar.update(cx, |sidebar, cx| sidebar.go_to_host(&host.id, cx));
        })
        .child(report)
    }

    fn add_tab(
        &self,
        cx: &Context<Self>,
    ) -> HostTab {
        let label = self.app.read(cx).t(keys::ADD_HOST);
        let app = self.app.clone();
        HostTab::new(ADD, label.clone(), IconName::Plus)
            .on_click(move |_, _, cx| {
                let page = Route::Settings {
                    tab: SettingsTab::Remote,
                };
                app.update(cx, |app, cx| app.navigate(page, cx));
            })
            .child(probe(ADD, Kind::Button, label, true, ""))
    }
}

impl Render for HostsRail {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let model = self.app.read(cx);
        let side = match model.shell.sidebar_side {
            SidebarSide::Left => PaintedSide::Left,
            SidebarSide::Right => PaintedSide::Right,
        };
        let mut tabs: Vec<HostTab> = hosts_of(model)
            .into_iter()
            .map(|host| self.tab(host))
            .collect();
        tabs.push(self.add_tab(cx));
        let app = self.app.clone();
        HostRail::new(RAIL, side, model.t(nav::BACK), move |_, _, cx| {
            app.update(cx, |app, cx| app.turn_overview(OverviewEvent::Back, cx));
        })
        .tabs(tabs)
    }
}
