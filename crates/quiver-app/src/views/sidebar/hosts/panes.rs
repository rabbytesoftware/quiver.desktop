use gpui::{div, Context, Window};
use quiver_ui::{HostPanes, LeavingPane};

use crate::views::sidebar::tree::{leaving_tree, tree};
use crate::views::sidebar::Sidebar;

const PANES: &str = "sidebar.panes";

pub(in crate::views::sidebar) fn panes(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> HostPanes {
    let Some(crossing) = &sidebar.hosts.crossing else {
        return HostPanes::new(PANES, tree(sidebar, window, cx));
    };
    let left = crossing.left.as_ref().unwrap_or(&sidebar.library);
    let leaving = leaving_tree(sidebar, left, window, cx);
    let leaving = LeavingPane::new(PANES, leaving, crossing.towards, crossing.stage);
    let shown = match crossing.left {
        Some(_) => tree(sidebar, window, cx),
        None => div(),
    };
    HostPanes::new(PANES, shown).leaving(Some(leaving))
}
