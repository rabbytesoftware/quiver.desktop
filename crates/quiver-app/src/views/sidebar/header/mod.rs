mod history_step;

use gpui::prelude::*;
use gpui::{div, px, Context, Div};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::shell::{
    header_inset, ShellSettings, SidebarPresence, SidebarSide, HEADER_HEIGHT,
};
use quiver_state::sidebar::Overview;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, IconButton, IconButtonLook, IconName};

use self::history_step::HistoryStep;
use super::Sidebar;
use crate::model::AppModel;

const GAP: f32 = 2.0;
const INNER_EDGE: f32 = 8.0;
const TOGGLE: &str = "sidebar.toggle";

pub(super) fn header(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let app = sidebar.app.read(cx);
    let shell = app.shell;
    let grow = div().flex_1();
    let back = history_button(sidebar, HistoryStep::Back, cx);
    let forward = history_button(sidebar, HistoryStep::Forward, cx);
    let toggle = toggle_button(sidebar, &shell, cx);
    let inset = header_inset(app.window_buttons, shell.sidebar_side, Overview::Closed);
    let strip = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(HEADER_HEIGHT as f32))
        .pl(px(inset as f32))
        .pr(px(INNER_EDGE));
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
        SidebarPresence::Docked => keys::HIDE,
        SidebarPresence::Hidden | SidebarPresence::Peeking => keys::SHOW,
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
    step: HistoryStep,
    cx: &Context<Sidebar>,
) -> IconButton {
    let model = sidebar.app.read(cx);
    let is_enabled = step.is_open(&model.history);
    let label = model.t(step.label());
    let id = step.id();
    let app = sidebar.app.clone();
    IconButton::new(id, step.icon())
        .look(IconButtonLook::Sidebar)
        .disabled(!is_enabled)
        .tooltip(tooltip(label.clone()))
        .on_click(move |_, _, cx| app.update(cx, |app, cx| step.take(app, cx)))
        .child(probe(id, Kind::Button, label, is_enabled, ""))
}
