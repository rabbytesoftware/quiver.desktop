use gpui::prelude::*;
use gpui::{div, px, transparent_black, AnyElement, App, SharedString, Window};
use quiver_theme::Radius;

use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const MIN_HEIGHT: f32 = 36.0;
const MARGIN_X: f32 = 6.0;
const MARGIN_Y: f32 = 2.0;
const PADDING_X: f32 = 8.0;
const PADDING_Y: f32 = 6.0;
const GAP: f32 = 6.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 16.8;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct NoticeRow {
    text: SharedString,
    action: Option<AnyElement>,
}

impl NoticeRow {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            action: None,
        }
    }

    pub fn action(
        mut self,
        action: impl IntoElement,
    ) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for NoticeRow {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let quiet = palette.sidebar_muted_foreground;
        let text = TrackedText::new(self.text, TEXT, LINE, 0.0, quiet).wrap();
        div()
            .debug_selector(|| "sidebar.notice".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .min_h(px(MIN_HEIGHT))
            .mx(px(MARGIN_X))
            .my(px(MARGIN_Y))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .rounded(px(Radius::ROW))
            .border_1()
            .border_color(transparent_black())
            .child(
                Icon::new(IconName::WarningCircle)
                    .size(ICON)
                    .color(palette.dot_warn),
            )
            .child(div().flex_1().min_w_0().child(text))
            .children(self.action)
    }
}
