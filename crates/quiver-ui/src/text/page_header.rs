use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, FontWeight, SharedString, Window};

use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const GAP: f32 = 16.0;
const TITLE: f32 = 44.0;
const TITLE_TRACKING: f32 = -1.76;
const TEXT_GAP: f32 = 4.0;
const DESCRIPTION: f32 = 13.0;
const DESCRIPTION_LINE: f32 = 18.0;
const ACTIONS_GAP: f32 = 8.0;

#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            actions: Vec::new(),
        }
    }

    pub fn description(
        mut self,
        text: impl Into<SharedString>,
    ) -> Self {
        self.description = Some(text.into());
        self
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
            .pb(px(GAP))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(TEXT_GAP))
                    .min_w_0()
                    .child(
                        TrackedText::new(self.title, TITLE, TITLE, TITLE_TRACKING, p.foreground)
                            .family(FontFamily::Display.family())
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .when_some(self.description, |d, text| {
                        d.child(
                            div()
                                .text_size(px(DESCRIPTION))
                                .line_height(px(DESCRIPTION_LINE))
                                .text_color(p.muted_foreground)
                                .child(text),
                        )
                    }),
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
