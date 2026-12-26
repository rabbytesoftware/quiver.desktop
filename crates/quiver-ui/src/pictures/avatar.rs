use gpui::prelude::*;
use gpui::{
    div, px, App, ElementId, FontWeight, ImageSource, SharedString, StyleRefinement, Window,
};

use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;

const SIZE: f32 = 32.0;
const TEXT: f32 = 12.0;

#[derive(IntoElement)]
pub struct Avatar {
    id: ElementId,
    size: f32,
    src: Option<ImageSource>,
    fallback: SharedString,
    style: StyleRefinement,
}

impl Avatar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: SIZE,
            src: None,
            fallback: SharedString::default(),
            style: StyleRefinement::default(),
        }
    }

    pub fn size(
        mut self,
        px_: f32,
    ) -> Self {
        self.size = px_;
        self
    }

    pub fn src(
        mut self,
        src: impl Into<ImageSource>,
    ) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn fallback(
        mut self,
        text: impl Into<SharedString>,
    ) -> Self {
        self.fallback = text.into();
        self
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn fallback_circle(
    text: SharedString,
    muted: gpui::Hsla,
    fg: gpui::Hsla,
) -> gpui::Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(muted)
        .text_color(fg)
        .child(text)
}

impl RenderOnce for Avatar {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let p = cx.quiver().palette;
        let (muted, fg) = (p.soft_strong, p.foreground);
        let key = self.id.to_string();
        let text = self.fallback.clone();
        let mut el = div()
            .id(self.id)
            .debug_selector(move || key)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .relative()
            .size(px(self.size))
            .rounded_full()
            .bg(p.solid)
            .text_size(px(TEXT))
            .font_weight(FontWeight::MEDIUM);
        let fallback = fallback_circle(text, muted, fg);
        el = match self.src {
            Some(source) => el.child(
                Photo::new(source)
                    .radius(self.size / 2.0)
                    .stand_in(fallback),
            ),
            None => el.child(fallback),
        };
        crate::style::style_merge::apply(el.style(), &self.style);
        el
    }
}
