use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};

const HEIGHT: f32 = 28.0;
const PADDING: f32 = 12.0;
const GAP: f32 = 6.0;
const TEXT: f32 = 12.0;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    is_selected: bool,
    on_click: Option<ClickFn>,
}

impl Chip {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            is_selected: false,
            on_click: None,
        }
    }

    pub fn icon(
        mut self,
        icon: IconName,
    ) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }
}

impl RenderOnce for Chip {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let state = match self.is_selected {
            true => "selected",
            false => "",
        };
        let reported = probe(
            self.id.to_string(),
            Kind::Tab,
            self.label.clone(),
            true,
            state,
        );
        let selector = self.id.to_string();
        let base = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: self.on_click,
        };
        let chip = base
            .element(window, cx)
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .children(self.icon.map(|icon| Icon::new(icon).size(ICON)))
            .child(self.label)
            .child(reported);
        if self.is_selected {
            return chip.bg(palette.foreground).text_color(palette.solid);
        }
        chip.text_color(palette.foreground)
            .border_1()
            .border_color(palette.line)
            .px(px(PADDING - 1.0))
            .hover(move |style| style.bg(palette.soft))
    }
}
