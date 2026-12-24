use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, CursorStyle, ElementId, FontWeight, SharedString, Window};

use quiver_theme::FontFamily;

use crate::inspect::{probe, Kind};
use crate::style::active_quiver::ActiveQuiver;
use crate::text::tracked_text::TrackedText;

const PADDING_BELOW: f32 = 12.0;
const MARGIN_BELOW: f32 = 18.0;
const TITLE: f32 = 22.0;
const TITLE_LINE: f32 = 24.2;
const TITLE_TRACKING: f32 = -0.66;
const LINK: f32 = 12.0;
const LINK_LINE: f32 = 16.0;

type ClickFn = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SectionHeader {
    id: ElementId,
    title: SharedString,
    link: Option<(SharedString, ClickFn, Option<SharedString>)>,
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
        probe_id: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.link = Some((label.into(), Rc::new(on_click), Some(probe_id.into())));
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
        div()
            .id(self.id.clone())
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
            .when_some(self.link, |d, (label, on_click, probe_id)| {
                d.child(
                    div()
                        .id((self.id, "link"))
                        .flex_none()
                        .relative()
                        .text_size(px(LINK))
                        .line_height(px(LINK_LINE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_foreground)
                        .cursor(CursorStyle::PointingHand)
                        .hover(|s| s.text_color(p.foreground))
                        .on_click(move |e, w, cx| on_click(e, w, cx))
                        .child(label.clone())
                        .when_some(probe_id, |d, id| {
                            d.child(probe(id, Kind::Button, label, true, ""))
                        }),
                )
            })
    }
}
