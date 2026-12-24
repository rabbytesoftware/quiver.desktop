use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, Window};
use quiver_theme::gradient::SidebarSide;
use quiver_ui::{
    ArrowIcon, Chip, HostRail, HostTab, IconButton, IconName, ParentBadge, SmallButton,
};

use crate::{centre, focus_first, open, tap};

#[derive(Default)]
struct Host {
    presses: Vec<&'static str>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let press = |name: &'static str| {
            let host = entity.clone();
            move |cx: &mut gpui::App| host.update(cx, |host, _| host.presses.push(name))
        };
        let [icon, chip, small, badge] = ["icon", "chip", "small", "badge"].map(press);
        let [off, back, tab] = ["off", "rail-back", "tab"].map(press);
        let card = press("card");
        let badge = ParentBadge::new("badge", "Brave", ArrowIcon::new("B", 30.0))
            .on_click(move |_, _, cx| badge(cx));
        let tab =
            HostTab::new("tab", "Home Lab", IconName::HardDrives).on_click(move |_, _, cx| tab(cx));
        let rail = HostRail::new("rail", SidebarSide::Left, "Back", move |_, _, cx| back(cx))
            .tabs(vec![tab]);
        div()
            .flex()
            .gap(px(8.))
            .child(IconButton::new("icon", IconName::Gear).on_click(move |_, _, cx| icon(cx)))
            .child(
                IconButton::new("off", IconName::Gear)
                    .disabled(true)
                    .on_click(move |_, _, cx| off(cx)),
            )
            .child(Chip::new("chip", "Games").on_click(move |_, _, cx| chip(cx)))
            .child(SmallButton::new("small", "Undo", move |_, _, cx| small(cx)))
            .child(
                div()
                    .id("card")
                    .on_click(move |_, _, cx| card(cx))
                    .child(badge),
            )
            .child(div().h(px(400.)).child(rail))
    }
}

#[gpui::test]
fn each_control_does_its_own_action_and_only_that(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    for control in ["icon", "off", "chip", "small", "badge", "tab", "rail-back"] {
        let at = centre(cx, control);
        cx.simulate_click(at, Modifiers::none());
    }
    let presses = host.read_with(cx, |host, _| host.presses.clone());
    assert_eq!(
        presses,
        ["icon", "chip", "small", "badge", "tab", "rail-back"]
    );
}

#[gpui::test]
fn the_keyboard_presses_what_has_the_focus(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    focus_first(cx);
    tap(cx, "enter");
    cx.simulate_keystrokes("tab");
    tap(cx, "space");
    let presses = host.read_with(cx, |host, _| host.presses.clone());
    assert_eq!(presses, ["icon", "chip"]);
}
