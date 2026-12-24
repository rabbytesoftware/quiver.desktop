use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, StyleRefinement,
    Window,
};
use quiver_theme::Radius;

use crate::controls::button_look::ButtonTone;
use crate::spinners::flicker_spinner::FlickerSpinner;
use crate::style::pressable::{ClickFn, FocusRing, Pressable, DISABLED_OPACITY};
use crate::style::style_merge;
use crate::style::theme::ActiveQuiver;
use crate::surfaces::tooltip::Tip;

const BORDER: f32 = 1.0;
const GAP: f32 = 8.0;
const BANNER_WIDTH: f32 = 180.0;
const BANNER_PADDING: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

struct Metrics {
    height: f32,
    padding: f32,
    text: f32,
}

impl ButtonSize {
    fn metrics(self) -> Metrics {
        let [height, padding, text] = match self {
            Self::Small => [28.0, 11.0, 12.0],
            Self::Medium => [36.0, 16.0, 13.0],
            Self::Large => [44.0, 22.0, 14.0],
        };
        Metrics {
            height,
            padding,
            text,
        }
    }
}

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
        let metrics = self.size.metrics();
        let is_banner = self.is_on_a_banner();
        let padding = if is_banner {
            BANNER_PADDING
        } else {
            metrics.padding
        };
        let is_enabled = !self.is_disabled && !self.is_loading;
        let spinner = self
            .is_loading
            .then(|| FlickerSpinner::new((self.id.clone(), "spinner")));
        let pressable = Pressable {
            id: self.id,
            enabled: is_enabled,
            ring: FocusRing {
                color: look.ring,
                radius: Radius::CONTROL,
                border: BORDER,
            },
            on_click: self.on_click,
        };
        let mut element = pressable
            .element(window, cx)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .h(px(metrics.height))
            .px(px(padding - BORDER))
            .when(is_banner, |element| element.w(px(BANNER_WIDTH)))
            .rounded(px(Radius::CONTROL))
            .border_1()
            .border_color(look.rest.line)
            .bg(look.rest.background)
            .text_color(look.rest.text)
            .text_size(px(metrics.text))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .when(self.is_disabled, |element| {
                element.opacity(DISABLED_OPACITY)
            })
            .when(is_enabled, |element| {
                element.hover(move |style| {
                    style
                        .bg(look.hover.background)
                        .text_color(look.hover.text)
                        .border_color(look.hover.line)
                })
            })
            .when_some(self.tooltip, |element, tip| {
                element.child(tip.probe()).tooltip(tip.builder())
            })
            .child(content(self.children, spinner));
        style_merge::apply(element.style(), &self.style);
        element
    }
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
