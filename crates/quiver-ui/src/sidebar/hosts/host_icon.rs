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
    size: f32,
    dot: f32,
}

impl HostIcon {
    pub fn new(
        icon: IconName,
        status: HostStatus,
    ) -> Self {
        Self {
            icon,
            status,
            size: SIZE,
            dot: DOT,
        }
    }

    pub(crate) fn sized(
        mut self,
        size: f32,
        dot: f32,
    ) -> Self {
        self.size = size;
        self.dot = dot;
        self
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
            .size(px(self.dot))
            .rounded_full()
            .bg(self.status.color(&cx.quiver().palette));
        div()
            .relative()
            .flex_none()
            .size(px(self.size))
            .child(Icon::new(self.icon).size(self.size))
            .child(dot)
    }
}
