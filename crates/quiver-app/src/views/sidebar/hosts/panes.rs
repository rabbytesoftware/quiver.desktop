use gpui::{Context, Window};
use quiver_ui::{HostPanes, LeavingPane};

use super::crossing::stage_of;
use crate::views::sidebar::tree::{still_tree, tree};
use crate::views::sidebar::Sidebar;

const PANES: &str = "sidebar.panes";

pub(in crate::views::sidebar) fn panes(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> HostPanes {
    let shown = tree(sidebar, window, cx);
    let Some((slide, beside)) = sidebar
        .hosts
        .slide
        .as_ref()
        .zip(sidebar.hosts.beside.as_ref())
    else {
        return HostPanes::new(PANES, shown);
    };
    let beside = still_tree(sidebar, beside, window, cx);
    let name = format!("{}-{}", slide.from, slide.to);
    let (towards, stage) = (sidebar.towards(slide, cx), stage_of(slide));
    if slide.from == sidebar.library.host() {
        let leaving = LeavingPane::new(name, shown, towards, stage);
        return HostPanes::new(PANES, beside).leaving(Some(leaving));
    }
    let leaving = LeavingPane::new(name, beside, towards, stage);
    HostPanes::new(PANES, shown).leaving(Some(leaving))
}
