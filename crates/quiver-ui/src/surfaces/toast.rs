use gpui::prelude::*;
use gpui::{div, px, App, SharedString, Window};

use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;

const GAP: f32 = 10.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 10.0;
const TEXT: f32 = 12.5;
const ICON: f32 = 14.0;
const RADIUS: f32 = 4.0;

#[derive(IntoElement)]
pub struct Toast {
    message: SharedString,
}

impl Toast {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl RenderOnce for Toast {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .rounded(px(RADIUS))
            .bg(palette.card)
            .shadow(elevation::toast(palette.line))
            .text_color(palette.foreground)
            .text_size(px(TEXT))
            .child(Icon::new(IconName::Check).size(ICON))
            .child(self.message)
    }
}
