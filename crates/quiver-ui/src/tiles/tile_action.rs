use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    px, App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, SharedString, Stateful, Window,
};
use quiver_theme::Radius;

use crate::buttons::icon_button::IconButton;
use crate::buttons::icon_button_look::IconButtonLook;
use crate::inspect::{probe, Kind};
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::surfaces::tooltips::tip::tooltip;

const HEIGHT: f32 = 24.0;
const PADDING: f32 = 9.0;
const TEXT: f32 = 11.0;

#[derive(IntoElement)]
pub struct TileAction {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    on_click: ClickFn,
}

impl TileAction {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            on_click: Rc::new(on_click),
        }
    }

    pub fn icon(
        mut self,
        icon: IconName,
    ) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl RenderOnce for TileAction {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let Self {
            id,
            label,
            icon,
            on_click,
        } = self;
        let reported = probe(id.clone(), Kind::Button, label.clone(), true, "");
        let act = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            on_click(event, window, cx);
        };
        let what_it_does = ElementId::from((ElementId::from(id.clone()), label.clone()));
        let focus = keyed_focus(&what_it_does, window, cx);
        if let Some(icon) = icon {
            return IconButton::new(id, icon)
                .look(IconButtonLook::Corner)
                .tooltip(tooltip(label))
                .focus_through(&focus)
                .on_click(act)
                .child(reported)
                .into_any_element();
        }
        words(id, label, &focus, Rc::new(act), window, cx)
            .child(reported)
            .into_any_element()
    }
}

fn words(
    id: SharedString,
    label: SharedString,
    focus: &FocusHandle,
    on_click: ClickFn,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let palette = cx.quiver().palette;
    let pressable = Pressable {
        id: id.into(),
        enabled: true,
        ring: FocusRing::around(palette.tint, Radius::BADGE, 0.0),
        on_click: Some(on_click),
    };
    let (element, ring) = pressable.apart_through(focus, window, cx);
    element
        .children(ring)
        .flex()
        .items_center()
        .h(px(HEIGHT))
        .px(px(PADDING))
        .rounded(px(Radius::BADGE))
        .bg(palette.card)
        .text_color(palette.foreground)
        .text_size(px(TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow(elevation::corner_action())
        .child(label)
}
