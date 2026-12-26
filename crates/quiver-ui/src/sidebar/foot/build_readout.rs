use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, Div, ElementId, SharedString, Window};
use quiver_theme::FontFamily;

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::sidebar::rows::row_look::hover_wash;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 34.0;
const PADDING: f32 = 8.0;
const MARGIN: f32 = 4.0;
const RADIUS: f32 = 8.0;
const TEXT: f32 = 10.0;
const LINE: f32 = 12.0;
const LABEL_WIDTH: f32 = 32.0;
const LABEL_OPACITY: f32 = 0.7;

#[derive(IntoElement)]
pub struct BuildReadout {
    id: ElementId,
    label: SharedString,
    lines: Vec<(SharedString, SharedString)>,
    is_still: bool,
    on_click: Option<ClickFn>,
}

impl BuildReadout {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            lines: Vec::new(),
            is_still: false,
            on_click: None,
        }
    }

    pub fn line(
        mut self,
        name: impl Into<SharedString>,
        build: impl Into<SharedString>,
    ) -> Self {
        self.lines.push((name.into(), build.into()));
        self
    }

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    fn said(&self) -> String {
        let lines = self
            .lines
            .iter()
            .map(|(name, build)| format!("{name} {build}"));
        lines.collect::<Vec<_>>().join("; ")
    }
}

impl RenderOnce for BuildReadout {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (ink, wash) = (palette.sidebar_foreground, hover_wash(&palette));
        let over = PointerGlide::over(&self.id, Pace::ROW_HOVER, window, cx);
        let quiet = palette.sidebar_muted_foreground;
        let said = self.said();
        let whole = SharedString::from(said.clone());
        let reported = probe(self.id.to_string(), Kind::Button, self.label, true, said);
        let button = Pressable {
            id: self.id,
            enabled: !self.is_still,
            ring: FocusRing::around(palette.tint, RADIUS, 0.0),
            on_click: self.on_click,
        };
        button
            .element(window, cx)
            .flex()
            .flex_col()
            .flex_shrink()
            .min_w_0()
            .justify_center()
            .h(px(HEIGHT))
            .px(px(PADDING))
            .ml(px(MARGIN))
            .rounded(px(RADIUS))
            .font_family(FontFamily::Mono.family())
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .whitespace_nowrap()
            .children(self.lines.into_iter().map(line))
            .child(reported)
            .text_color(quiet)
            .when(!self.is_still, |button| {
                button
                    .text_color(over.color(quiet, ink))
                    .bg(over.wash(wash))
                    .child(over.watcher())
                    .tip(tooltip(whole))
            })
    }
}

fn line((name, build): (SharedString, SharedString)) -> Div {
    let name = div()
        .flex_none()
        .w(px(LABEL_WIDTH))
        .opacity(LABEL_OPACITY)
        .child(CutText::new(name));
    let build = div().min_w_0().child(CutText::new(build));
    div().flex().min_w_0().child(name).child(build)
}
