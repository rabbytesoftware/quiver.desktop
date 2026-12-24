use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, FontWeight, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::badges::tag_tone::TagTone;
use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const HEIGHT: f32 = 20.0;
const PADDING: f32 = 7.0;
const BORDER: f32 = 1.0;
const TEXT: f32 = 10.0;
const TRACKING: f32 = 0.04 * TEXT;

#[derive(IntoElement)]
pub struct Tag {
    label: SharedString,
    tone: TagTone,
    children: Vec<AnyElement>,
}

impl Tag {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tone: TagTone::default(),
            children: Vec::new(),
        }
    }

    pub fn tone(
        mut self,
        tone: TagTone,
    ) -> Self {
        self.tone = tone;
        self
    }
}

impl ParentElement for Tag {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tag {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (background, line) = self.tone.background_and_line(&palette);
        let label = TrackedText::new(self.label, TEXT, TEXT, TRACKING, self.tone.text(&palette))
            .weight(FontWeight::MEDIUM)
            .family(FontFamily::Mono.family());
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(px(HEIGHT))
            .px(px(PADDING - BORDER))
            .rounded(px(Radius::BADGE))
            .border_1()
            .border_color(line)
            .bg(background)
            .child(label)
            .children(self.children)
    }
}
