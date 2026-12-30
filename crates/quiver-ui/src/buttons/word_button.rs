use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::text::hosted::hosted_text::HostedText;

const TEXT: f32 = 12.0;
const UNDERLINED_TEXT: f32 = 11.5;
const MONO_TEXT: f32 = 10.5;
const LINE: f32 = 16.8;
const LINE_OF_ITS_TEXT: f32 = 1.4;
const GAP: f32 = 4.0;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct WordButton {
    id: ElementId,
    label: SharedString,
    written: HostedText,
    icon: Option<IconName>,
    weight: FontWeight,
    is_selected: bool,
    is_underlined: bool,
    is_mono: bool,
    text: Option<f32>,
    ink: Option<Hsla>,
    is_disabled: bool,
    on_click: ClickFn,
}

impl WordButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let label = label.into();
        Self {
            id: id.into(),
            written: label.clone().into(),
            label,
            icon: None,
            weight: FontWeight::NORMAL,
            is_selected: false,
            is_underlined: false,
            is_mono: false,
            text: None,
            ink: None,
            is_disabled: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn written(
        mut self,
        words: HostedText,
    ) -> Self {
        self.written = words;
        self
    }

    pub fn icon(
        mut self,
        icon: IconName,
    ) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn weight(
        mut self,
        weight: FontWeight,
    ) -> Self {
        self.weight = weight;
        self
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn text(
        mut self,
        size: f32,
    ) -> Self {
        self.text = Some(size);
        self
    }

    pub fn ink(
        mut self,
        ink: Hsla,
    ) -> Self {
        self.ink = Some(ink);
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn underlined(mut self) -> Self {
        self.is_underlined = true;
        self
    }

    pub fn mono(mut self) -> Self {
        self.is_mono = true;
        self.weight(FontWeight::MEDIUM)
    }
}

impl RenderOnce for WordButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (color, weight, state) = match self.is_selected {
            true => (palette.foreground, FontWeight::SEMIBOLD, "selected"),
            false => (palette.muted_foreground, self.weight, ""),
        };
        let size = match (self.is_mono, self.is_underlined) {
            (true, _) => MONO_TEXT,
            (false, true) => UNDERLINED_TEXT,
            (false, false) => TEXT,
        };
        let line = self.text.map_or(LINE, |text| LINE_OF_ITS_TEXT * text);
        let (size, color) = (self.text.unwrap_or(size), self.ink.unwrap_or(color));
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let ink = match self.is_disabled {
            true => color,
            false => over.color(color, palette.foreground),
        };
        let reported = probe(
            self.id.to_string(),
            Kind::Button,
            self.label,
            !self.is_disabled,
            state,
        );
        let pressable = Pressable {
            id: self.id,
            enabled: !self.is_disabled,
            ring: FocusRing::around(palette.tint, Radius::BADGE, 0.0),
            on_click: Some(self.on_click),
        };
        pressable
            .element(window, cx)
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .text_size(px(size))
            .when(self.is_mono, |button| {
                button.font_family(FontFamily::Mono.family())
            })
            .line_height(px(line))
            .font_weight(weight)
            .text_color(ink)
            .when(self.is_underlined, |button| button.underline())
            .child(over.watcher())
            .when(self.is_disabled, |button| button.opacity(DISABLED_OPACITY))
            .child(self.written.on_one_line())
            .children(self.icon.map(|icon| Icon::new(icon).size(ICON)))
            .child(reported)
    }
}
