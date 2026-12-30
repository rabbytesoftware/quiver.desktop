use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, SharedString, Window};

use crate::style::active_quiver::ActiveQuiver;

const GAP: f32 = 6.0;
const SLASH_OPACITY: f32 = 0.55;
const SLASH_MARGIN: f32 = 2.0;

#[derive(IntoElement)]
pub struct PathPart {
    picture: AnyElement,
    name: SharedString,
}

impl PathPart {
    pub fn new(
        picture: impl IntoElement,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            picture: picture.into_any_element(),
            name: name.into(),
        }
    }
}

impl RenderOnce for PathPart {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let slash = div().ml(px(SLASH_MARGIN)).opacity(SLASH_OPACITY).child("/");
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .whitespace_nowrap()
            .text_color(cx.quiver().palette.sidebar_muted_foreground)
            .child(self.picture)
            .child(self.name)
            .child(slash)
    }
}
