use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};

use quiver_theme::FontFamily;

use crate::buttons::word_button::WordButton;
use crate::inspect::{probe, Kind};
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const PADDING_BELOW: f32 = 12.0;
const MARGIN_BELOW: f32 = 18.0;
const TITLE: f32 = 22.0;
const TITLE_LINE: f32 = 24.2;
const TITLE_TRACKING: f32 = -0.66;

#[derive(IntoElement)]
pub struct SectionHeader {
    id: ElementId,
    title: SharedString,
    link: Option<WordButton>,
}

impl SectionHeader {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            link: None,
        }
    }

    pub fn link(
        mut self,
        label: impl Into<SharedString>,
        id: impl Into<ElementId>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let link = WordButton::new(id, label, on_click);
        self.link = Some(link.icon(IconName::ArrowRight).weight(FontWeight::SEMIBOLD));
        self
    }
}

impl RenderOnce for SectionHeader {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let p = cx.quiver().palette;
        let probe_id = format!("section.{}", self.id);
        let selector = probe_id.clone();
        div()
            .id(self.id.clone())
            .debug_selector(move || selector)
            .relative()
            .child(probe(probe_id, Kind::Other, self.title.clone(), true, ""))
            .w_full()
            .flex()
            .justify_between()
            .items_baseline()
            .pb(px(PADDING_BELOW))
            .mb(px(MARGIN_BELOW))
            .border_b_1()
            .border_color(p.line)
            .child(
                div().flex_1().min_w_0().child(
                    TrackedText::new(self.title, TITLE, TITLE_LINE, TITLE_TRACKING, p.foreground)
                        .family(FontFamily::Display.family())
                        .weight(FontWeight::SEMIBOLD),
                ),
            )
            .children(self.link)
    }
}
