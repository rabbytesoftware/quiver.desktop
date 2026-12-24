use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, ScrollHandle};
use quiver_theme::gradient::SidebarSide;

use super::super::layout::{gid, row, section};
use super::super::state::Gallery;
use super::{arrow_icon, on_the_ground};
use crate::{
    ActiveQuiver, FootButton, HostIcon, HostPanes, HostRail, HostStatus, HostTab, IconName,
    LeavingPane, RowTree, SlideStage, SlideTowards, SmallButton, TreeRow,
};

const RAIL_HEIGHT: f32 = 420.0;
const PANES_HEIGHT: f32 = 120.0;
const HELD: f32 = 0.4;
const HERE: [&str; 2] = ["Blender", "PostgreSQL"];
const NAS: [&str; 2] = ["Jellyfin", "Redis"];

pub(super) fn rails(cx: &Context<Gallery>) -> AnyElement {
    let rails = [SidebarSide::Left, SidebarSide::Right].map(|side| rail(side, cx));
    section("Host rail", vec![row("left, right", rails.into(), cx)], cx)
}

pub(super) fn icons(cx: &Context<Gallery>) -> AnyElement {
    let icons = row("ready, starting, offline", every_icon(), cx);
    section("Host icon", vec![icons], cx)
}

pub(super) fn panes(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> AnyElement {
    let stage = match gallery.is_on_nas {
        true => SlideStage::Going,
        false => SlideStage::Returning,
    };
    let view = cx.entity();
    let go = SmallButton::new("g-slide", "Slide", move |_, cx| {
        view.update(cx, |gallery, cx| {
            gallery.is_on_nas = !gallery.is_on_nas;
            cx.notify();
        });
    });
    let held = two_lists("held", SlideStage::Held(HELD), cx);
    let slides = two_lists("slides", stage, cx);
    section(
        "Host panes",
        vec![
            row("held by two fingers", vec![held], cx),
            row("slides", vec![slides, go.into_any_element()], cx),
        ],
        cx,
    )
}

pub(super) fn foot(cx: &Context<Gallery>) -> AnyElement {
    let button = FootButton::new("g-foot", IconName::PlusBold, "New folder", |_, _, _| {});
    let foot = on_the_ground(cx).flex_row().child(button);
    section(
        "Foot button",
        vec![row("new folder", vec![foot.into_any_element()], cx)],
        cx,
    )
}

fn two_lists(
    name: &str,
    stage: SlideStage,
    cx: &Context<Gallery>,
) -> AnyElement {
    let here = list(&format!("g-here-{name}"), HERE).covered(Some(div()));
    let nas = list(&format!("g-nas-{name}"), NAS);
    let leaving = LeavingPane::new("here-nas", here, SlideTowards::Next, stage);
    let panes = HostPanes::new(gid(format!("g-panes-{name}")), nas).leaving(Some(leaving));
    on_the_ground(cx)
        .h(px(PANES_HEIGHT))
        .child(panes)
        .into_any_element()
}

fn list(
    id: &str,
    names: [&str; 2],
) -> RowTree {
    let rows = names.map(|name| {
        let row = TreeRow::new(gid(format!("{id}-{name}")), arrow_icon(), name.to_owned());
        row.into_any_element()
    });
    RowTree::new(gid(id.to_owned()), &ScrollHandle::new(), rows.into())
}

fn rail(
    side: SidebarSide,
    cx: &Context<Gallery>,
) -> AnyElement {
    let tabs = vec![
        HostTab::new("g-host-here", "This computer", IconName::Desktop)
            .status(HostStatus::Ready)
            .selected(true),
        HostTab::new("g-host-nas", "nas", IconName::HardDrives).status(HostStatus::Starting),
        HostTab::new("g-host-vps", "vps", IconName::Cloud).status(HostStatus::Offline),
        HostTab::new("g-host-add", "Add host", IconName::Plus),
    ];
    let id = gid(format!("g-rail-{side:?}"));
    div()
        .h(px(RAIL_HEIGHT))
        .bg(cx.quiver().palette.ground)
        .child(HostRail::new(id, side, "Back", |_, _, _| {}).tabs(tabs))
        .into_any_element()
}

fn every_icon() -> Vec<AnyElement> {
    [HostStatus::Ready, HostStatus::Starting, HostStatus::Offline]
        .map(|status| HostIcon::new(IconName::Desktop, status).into_any_element())
        .into()
}
