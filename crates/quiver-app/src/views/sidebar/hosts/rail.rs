use gpui::prelude::*;
use gpui::{
    div, px, App, ClickEvent, Context, Div, Entity, FocusHandle, KeyDownEvent, MouseButton, Render,
    SharedString, Window,
};
use quiver_state::i18n::en::{nav, sidebar as keys};
use quiver_state::shell::{SidebarSide, HEADER_HEIGHT};
use quiver_state::sidebar::{HostTab as Host, OverviewEvent};
use quiver_theme::gradient::SidebarSide as PaintedSide;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{HostRail, HostTab, IconName};

use super::host_button::hosts_of;
use super::host_look::{icon_of, said, status_of};
use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::remote::open_adding;
use crate::views::sidebar::Sidebar;
use crate::window::WindowGrip;

const RAIL: &str = "hosts.rail";
const ADD: &str = "hosts.add";
const TOP: &str = "hosts.top";
const LEAVES: &str = "escape";

pub struct HostsRail {
    app: Entity<AppModel>,
    sidebar: Entity<Sidebar>,
    pub(super) grip: WindowGrip,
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
        let crossing = app.read(cx).crossing.clone();
        observe_store(cx, &crossing);
        Self {
            app,
            sidebar,
            grip: WindowGrip::default(),
        }
    }

    fn go_back_by_key(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.sidebar.read(cx).hosts.button);
        self.app
            .update(cx, |app, cx| app.turn_overview(OverviewEvent::Back, cx));
    }

    fn top(cx: &Context<Self>) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(HEADER_HEIGHT as f32))
            .debug_selector(|| TOP.into())
            .capture_any_mouse_down(cx.listener(|rail, _, _, _| rail.grip.let_go()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|rail, event, window, _| rail.grip.press(event, window)),
            )
            .on_mouse_move(cx.listener(|rail, event, window, _| rail.grip.travel(event, window)))
    }

    fn tab(
        &self,
        host: Host,
        focus: Option<&FocusHandle>,
    ) -> HostTab {
        let id: SharedString = format!("hosts.tab.{}", host.id).into();
        let state = host.status.map_or("", said);
        let report = probe(id.clone(), Kind::Tab, host.name.clone(), true, state);
        let tab = HostTab::new(id, host.name.clone(), icon_of(host.kind));
        let tab = match host.status {
            Some(status) => tab.status(status_of(status)).selected(true),
            None => tab,
        };
        let tab = match focus {
            Some(focus) => tab.focus_through(focus),
            None => tab,
        };
        let app = self.app.clone();
        tab.on_click(move |_, _, cx| {
            app.update(cx, |app, cx| app.go_to_host(&host.id, cx));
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
            .on_click(move |_, window, cx| open_adding(&app, window, cx))
            .child(probe(ADD, Kind::Button, label, true, ""))
    }
}

impl Render for HostsRail {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.clone();
        self.sidebar.update(cx, |sidebar, cx| {
            sidebar.hosts.follow_tabs(app.read(cx), cx);
        });
        let model = self.app.read(cx);
        let side = match model.shell.sidebar_side {
            SidebarSide::Left => PaintedSide::Left,
            SidebarSide::Right => PaintedSide::Right,
        };
        let handles = &self.sidebar.read(cx).hosts.tabs;
        let mut tabs: Vec<HostTab> = hosts_of(model)
            .into_iter()
            .map(|host| {
                let focus = handles.of(&host.id);
                self.tab(host, focus)
            })
            .collect();
        tabs.push(self.add_tab(cx));
        let (app, view) = (self.app.clone(), cx.entity());
        let back = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                return view.update(cx, |rail, cx| rail.go_back_by_key(window, cx));
            }
            app.update(cx, |app, cx| app.turn_overview(OverviewEvent::Back, cx));
        };
        let rail = HostRail::new(RAIL, side, model.t(nav::LEAVE_HOSTS), back).tabs(tabs);
        div()
            .relative()
            .h_full()
            .on_key_down(cx.listener(|rail, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == LEAVES {
                    rail.go_back_by_key(window, cx);
                }
            }))
            .child(rail)
            .child(Self::top(cx))
    }
}
