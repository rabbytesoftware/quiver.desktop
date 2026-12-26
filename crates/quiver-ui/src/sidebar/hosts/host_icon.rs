use gpui::prelude::*;
use gpui::{div, px, App, Window};

use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::hosts::host_status::HostStatus;
use crate::style::active_quiver::ActiveQuiver;

const SIZE: f32 = 16.0;
const DOT: f32 = 6.0;
const DOT_RIGHT: f32 = -2.0;
const DOT_BOTTOM: f32 = -1.0;

#[derive(IntoElement)]
pub struct HostIcon {
    icon: IconName,
    status: HostStatus,
}

impl HostIcon {
    pub fn new(
        icon: IconName,
        status: HostStatus,
    ) -> Self {
        Self { icon, status }
    }
}

impl RenderOnce for HostIcon {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let dot = div()
            .absolute()
            .right(px(DOT_RIGHT))
            .bottom(px(DOT_BOTTOM))
            .size(px(DOT))
            .rounded_full()
            .bg(self.status.color(&cx.quiver().palette));
        div()
            .relative()
            .flex_none()
            .size(px(SIZE))
            .child(Icon::new(self.icon).size(SIZE))
            .child(dot)
    }
}
