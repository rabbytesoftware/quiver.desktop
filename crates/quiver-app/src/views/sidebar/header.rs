use gpui::prelude::*;
use gpui::{div, px, Context, Div, MouseButton};
use quiver_state::i18n::en::{nav, sidebar as keys};
use quiver_state::shell::{
    header_inset, ShellSettings, SidebarPresence, SidebarSide, WindowButtons, HEADER_HEIGHT,
};
use quiver_state::sidebar::Overview;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, IconButton, IconButtonLook, IconName};

use super::Sidebar;
use crate::model::AppModel;
use crate::window::press_header;

const GAP: f32 = 2.0;
const INNER_EDGE: f32 = 8.0;
const TOGGLE: &str = "sidebar.toggle";
const BACK: &str = "sidebar.back";
const FORWARD: &str = "sidebar.forward";

type Act = fn(&mut AppModel, &mut Context<AppModel>);

pub(super) fn header(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let app = sidebar.app.read(cx);
    let shell = app.shell;
    let grow = div().flex_1();
    let back = history_button(
        sidebar,
        (BACK, IconName::ArrowLeft, nav::BACK),
        app.history.can_go_back(),
        AppModel::back,
        cx,
    );
    let forward = history_button(
        sidebar,
        (FORWARD, IconName::ArrowRight, nav::FORWARD),
        app.history.can_go_forward(),
        AppModel::forward,
        cx,
    );
    let toggle = toggle_button(sidebar, &shell, cx);
    let inset = header_inset(WindowButtons::HERE, shell.sidebar_side, Overview::Closed);
    let strip = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(HEADER_HEIGHT as f32))
        .pl(px(inset as f32))
        .pr(px(INNER_EDGE))
        .on_mouse_down(MouseButton::Left, press_header);
    match shell.sidebar_side {
        SidebarSide::Left => strip.child(toggle).child(grow).child(back).child(forward),
        SidebarSide::Right => strip.child(back).child(forward).child(grow).child(toggle),
    }
}

fn toggle_button(
    sidebar: &Sidebar,
    shell: &ShellSettings,
    cx: &Context<Sidebar>,
) -> IconButton {
    let label = match shell.sidebar {
        SidebarPresence::Docked => keys::MENU_HIDE,
        SidebarPresence::Hidden | SidebarPresence::Peeking => keys::MENU_SHOW,
    };
    let label = sidebar.app.read(cx).t(label);
    let app = sidebar.app.clone();
    IconButton::new(TOGGLE, IconName::SidebarSimple)
        .look(IconButtonLook::Sidebar)
        .mirrored(shell.sidebar_side == SidebarSide::Right)
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| app.update(cx, AppModel::toggle_sidebar))
        .child(probe(TOGGLE, Kind::Button, label, true, ""))
}

fn history_button(
    sidebar: &Sidebar,
    (id, icon, label): (&'static str, IconName, quiver_state::i18n::Key),
    is_enabled: bool,
    act: Act,
    cx: &Context<Sidebar>,
) -> IconButton {
    let label = sidebar.app.read(cx).t(label);
    let app = sidebar.app.clone();
    IconButton::new(id, icon)
        .look(IconButtonLook::Sidebar)
        .disabled(!is_enabled)
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| app.update(cx, act))
        .child(probe(id, Kind::Button, label, is_enabled, ""))
}
