use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, FontWeight, SharedString, Window};

use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const GAP: f32 = 16.0;
const TITLE: f32 = 44.0;
const TITLE_TRACKING: f32 = -1.76;
const ACTIONS_GAP: f32 = 8.0;

#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    actions: Vec<AnyElement>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            actions: Vec::new(),
        }
    }
}

impl ParentElement for PageHeader {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for PageHeader {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let p = cx.quiver().palette;
        div()
            .flex()
            .items_end()
            .justify_between()
            .gap(px(GAP))
            .child(
                div()
                    .debug_selector(|| "page-title".into())
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        TrackedText::new(self.title, TITLE, TITLE, TITLE_TRACKING, p.foreground)
                            .family(FontFamily::Display.family())
                            .weight(FontWeight::SEMIBOLD),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(ACTIONS_GAP))
                    .children(self.actions),
            )
    }
}
