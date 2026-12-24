use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, MouseButton, TestAppContext, Window};
use quiver_theme::gradient::SidebarSide;
use quiver_ui::{
    ArrowIcon, Button, Chip, HostRail, HostTab, IconButton, IconName, ParentBadge, Slider,
    SmallButton,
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
        let [icon, button, chip] = ["icon", "button", "chip"].map(press);
        let [small, badge] = ["small", "badge"].map(press);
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
            .child(
                Button::new("button")
                    .child(label())
                    .on_click(move |_, _, cx| button(cx)),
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
            .child(div().w(px(100.)).child(Slider::new("slider")))
    }
}

fn label() -> gpui::Div {
    div().debug_selector(|| "label".into()).child("Install")
}

#[gpui::test]
fn a_button_held_down_shrinks_its_plate_and_nothing_else(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Host::default());
    let parts = ["button", "label", "plate"];
    let [button, label, plate] = parts.map(|part| cx.debug_bounds(part).unwrap());
    assert_eq!(plate, button, "at rest");
    let at = button.center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    let held = parts.map(|part| cx.debug_bounds(part).unwrap());
    assert_eq!([held[0], held[1]], [button, label]);
    let share = held[2].size.width / button.size.width;
    assert!((share - 0.97).abs() < 0.01, "{share}");
    assert_eq!(held[2].center(), at);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert_eq!(cx.debug_bounds("plate"), Some(plate), "let go");
}

#[gpui::test]
fn each_control_does_its_own_action_and_only_that(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| Host::default());
    for control in [
        "icon",
        "off",
        "button",
        "chip",
        "small",
        "badge",
        "tab",
        "rail-back",
    ] {
        let at = centre(cx, control);
        cx.simulate_click(at, Modifiers::none());
    }
    let presses = host.read_with(cx, |host, _| host.presses.clone());
    assert_eq!(
        presses,
        [
            "icon",
            "button",
            "chip",
            "small",
            "badge",
            "tab",
            "rail-back"
        ]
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
    assert_eq!(presses, ["icon", "button"]);
}

#[gpui::test]
fn the_pointer_gives_no_control_the_focus(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Host::default());
    for control in ["button", "slider"] {
        let at = centre(cx, control);
        cx.simulate_click(at, Modifiers::none());
        let is_focused = cx.update(|window, cx| window.focused(cx).is_some());
        assert!(!is_focused, "{control}");
    }
}
