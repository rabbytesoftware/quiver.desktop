use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, Div, ElementId, FontWeight, SharedString, Stateful,
    StyleRefinement, Window,
};
use quiver_theme::Radius;

use crate::buttons::button_look::ButtonLook;
use crate::buttons::button_metrics::ButtonMetrics;
use crate::buttons::button_size::ButtonSize;
use crate::buttons::button_tone::ButtonTone;
use crate::spinners::flicker_spinner::FlickerSpinner;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::style::style_merge;
use crate::surfaces::tooltips::tip::Tip;
use crate::surfaces::tooltips::tip_ext::TipExt;

const BORDER: f32 = 1.0;
const GAP: f32 = 8.0;
const BANNER_WIDTH: f32 = 180.0;
const BANNER_PADDING: f32 = 16.0;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    tone: ButtonTone,
    size: ButtonSize,
    is_loading: bool,
    is_disabled: bool,
    on_click: Option<ClickFn>,
    tooltip: Option<Tip>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: ButtonTone::default(),
            size: ButtonSize::default(),
            is_loading: false,
            is_disabled: false,
            on_click: None,
            tooltip: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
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
        self.child(text.into())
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
        let metrics = self.size.metrics();
        if !self.is_on_a_banner() {
            return metrics;
        }
        ButtonMetrics {
            padding: BANNER_PADDING,
            ..metrics
        }
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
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
        let spinner = self
            .is_loading
            .then(|| FlickerSpinner::new((self.id.clone(), "spinner")));
        let pressable = Pressable {
            id: self.id,
            enabled: is_enabled,
            ring: FocusRing::around(look.ring, Radius::CONTROL, BORDER),
            on_click: self.on_click,
        };
        let mut element = dressed(pressable.element(window, cx), look, metrics)
            .when(is_banner, |element| element.w(px(BANNER_WIDTH)))
            .when(self.is_disabled, |element| {
                element.opacity(DISABLED_OPACITY)
            })
            .when(is_enabled, |element| under_the_pointer(element, look))
            .when_some(self.tooltip, |element, tip| element.tip(tip))
            .child(content(self.children, spinner));
        style_merge::apply(element.style(), &self.style);
        element
    }
}

fn dressed(
    element: Stateful<Div>,
    look: ButtonLook,
    metrics: ButtonMetrics,
) -> Stateful<Div> {
    element
        .flex()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .h(px(metrics.height))
        .px(px(metrics.padding - BORDER))
        .rounded(px(Radius::CONTROL))
        .border_1()
        .border_color(look.rest.line)
        .bg(look.rest.background)
        .text_color(look.rest.text)
        .text_size(px(metrics.text))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
}

fn under_the_pointer(
    element: Stateful<Div>,
    look: ButtonLook,
) -> Stateful<Div> {
    element.hover(move |style| {
        style
            .bg(look.hover.background)
            .text_color(look.hover.text)
            .border_color(look.hover.line)
    })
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
