use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, Corners, Div, Edges, ElementId, Hsla, Pixels,
    SharedString, Stateful, Window,
};
use quiver_theme::Radius;

use crate::buttons::button_metrics::ButtonMetrics;
use crate::buttons::button_size::ButtonSize;
use crate::buttons::button_tone::ButtonTone;
use crate::buttons::plate::Plate;
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::spinners::flicker_spinner::FlickerSpinner;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::surfaces::tooltips::tip::Tip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::words::words;

const BORDER: f32 = 1.0;
const GAP: f32 = 8.0;
const BANNER_PADDING: f32 = 16.0;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    tone: ButtonTone,
    size: ButtonSize,
    height: Option<f32>,
    is_loading: bool,
    is_disabled: bool,
    width: Option<f32>,
    is_joined: bool,
    on_click: Option<ClickFn>,
    tooltip: Option<Tip>,
    children: Vec<AnyElement>,
}

impl Button {
    pub(crate) const BANNER_WIDTH: f32 = 180.0;

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: ButtonTone::default(),
            size: ButtonSize::default(),
            height: None,
            is_loading: false,
            is_disabled: false,
            width: None,
            is_joined: false,
            on_click: None,
            tooltip: None,
            children: Vec::new(),
        }
    }

    pub fn tone(
        mut self,
        tone: ButtonTone,
    ) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(
        mut self,
        size: ButtonSize,
    ) -> Self {
        self.size = size;
        self
    }

    pub fn height(
        mut self,
        height: f32,
    ) -> Self {
        self.height = Some(height);
        self
    }

    pub fn loading(
        mut self,
        is_loading: bool,
    ) -> Self {
        self.is_loading = is_loading;
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn width(
        mut self,
        width: f32,
    ) -> Self {
        self.width = Some(width);
        self
    }

    pub fn joined(mut self) -> Self {
        self.is_joined = true;
        self
    }

    pub fn tooltip(
        mut self,
        tip: Tip,
    ) -> Self {
        self.tooltip = Some(tip);
        self
    }

    pub fn label(
        self,
        text: impl Into<SharedString>,
    ) -> Self {
        self.child(words(text))
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    fn is_on_a_banner(&self) -> bool {
        matches!(self.tone, ButtonTone::Banner(..)) && self.size == ButtonSize::Large
    }

    fn metrics(&self) -> ButtonMetrics {
        let sized = self.size.metrics();
        let metrics = ButtonMetrics {
            height: self.height.unwrap_or(sized.height),
            ..sized
        };
        if !self.is_on_a_banner() {
            return metrics;
        }
        ButtonMetrics {
            padding: BANNER_PADDING,
            ..metrics
        }
    }
}

impl ParentElement for Button {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let look = self.tone.look(&cx.quiver().palette);
        let (metrics, is_banner) = (self.metrics(), self.is_on_a_banner());
        let is_enabled = !self.is_disabled && !self.is_loading;
        let over =
            is_enabled.then(|| PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx));
        let face = match &over {
            Some(over) => look.rest.under(look.hover, over),
            None => look.rest,
        };
        let spinner = self
            .is_loading
            .then(|| FlickerSpinner::new((self.id.clone(), "spinner")));
        let pressable = Pressable {
            id: self.id,
            enabled: is_enabled,
            ring: FocusRing::around(look.ring, Radius::CONTROL, BORDER),
            on_click: self.on_click,
        };
        let (element, ring) = pressable.apart(window, cx);
        let plate = Plate {
            face,
            corners: corners(self.is_joined),
            border: Edges::all(px(BORDER)),
            children: ring.map(Div::into_any_element).into_iter().collect(),
        };
        dressed(plate.under(element), face.text, metrics)
            .children(over.map(|over| over.watcher()))
            .when(is_banner, |element| element.w(px(Self::BANNER_WIDTH)))
            .when_some(self.width, |element, width| element.w(px(width)).px_0())
            .when(self.is_disabled, |element| {
                element.opacity(DISABLED_OPACITY)
            })
            .when_some(self.tooltip, |element, tip| element.tip(tip))
            .child(content(self.children, spinner))
    }
}

fn corners(is_joined: bool) -> Corners<Pixels> {
    let round = Corners::all(px(Radius::CONTROL));
    if !is_joined {
        return round;
    }
    Corners {
        top_right: px(0.0),
        bottom_right: px(0.0),
        ..round
    }
}

fn dressed(
    element: Stateful<Div>,
    ink: Hsla,
    metrics: ButtonMetrics,
) -> Stateful<Div> {
    element
        .flex()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .h(px(metrics.height))
        .px(px(metrics.padding))
        .text_color(ink)
        .text_size(px(metrics.text))
        .font_weight(metrics.weight)
        .whitespace_nowrap()
}

fn content(
    children: Vec<AnyElement>,
    spinner: Option<FlickerSpinner>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w_0()
        .gap(px(GAP))
        .children(spinner)
        .children(children)
}
