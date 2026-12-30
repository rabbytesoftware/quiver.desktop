use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, FontWeight, SharedString, Window};
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, TrackedText};

const GAP_BELOW: f32 = 32.0;
const HEADING_GAP: f32 = 4.0;
const TEXT: f32 = 22.0;
const LINE: f32 = 24.2;
const TRACKING: f32 = -0.66;

#[derive(IntoElement)]
pub struct SettingSection {
    title: SharedString,
    rows: Vec<AnyElement>,
}

impl SettingSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
        }
    }
}

impl ParentElement for SettingSection {
    fn extend(
        &mut self,
        rows: impl IntoIterator<Item = AnyElement>,
    ) {
        self.rows.extend(rows);
    }
}

impl RenderOnce for SettingSection {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let ink = cx.quiver().palette.foreground;
        let selector = format!("{}.heading", self.title);
        let heading = TrackedText::new(self.title, TEXT, LINE, TRACKING, ink)
            .family(FontFamily::Display.family())
            .weight(FontWeight::SEMIBOLD);
        div()
            .mb(px(GAP_BELOW))
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(move || selector)
                    .pb(px(HEADING_GAP))
                    .child(heading),
            )
            .children(self.rows)
    }
}
