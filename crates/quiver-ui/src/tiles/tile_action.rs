use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, Div, FocusHandle, FontWeight, SharedString, Stateful, Window};
use quiver_theme::Radius;

use crate::buttons::icon_button::IconButton;
use crate::buttons::icon_button_look::IconButtonLook;
use crate::inspect::{probe, Kind};
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus::focus_of_meaning;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::surfaces::tooltips::tip::tooltip;

const HEIGHT: f32 = 24.0;
const PADDING: f32 = 9.0;
const TEXT: f32 = 11.0;

#[derive(IntoElement)]
pub struct TileAction {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    is_disabled: bool,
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
            is_disabled: false,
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

impl TileAction {
    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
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
            is_disabled,
            on_click,
        } = self;
        let reported = probe(id.clone(), Kind::Button, label.clone(), !is_disabled, "");
        let act = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            on_click(event, window, cx);
        };
        let focus = focus_of_meaning(&id.clone().into(), &label, window, cx);
        if let Some(icon) = icon {
            return IconButton::new(id, icon)
                .look(IconButtonLook::Corner)
                .tooltip(tooltip(label))
                .focus_through(&focus)
                .disabled(is_disabled)
                .on_click(act)
                .child(reported)
                .into_any_element();
        }
        let pressable = Pressable {
            id: id.into(),
            enabled: !is_disabled,
            ring: FocusRing::around(cx.quiver().palette.tint, Radius::BADGE, 0.0),
            on_click: Some(Rc::new(act)),
        };
        words(label, pressable, &focus, window, cx)
            .when(is_disabled, |action| action.opacity(DISABLED_OPACITY))
            .child(reported)
            .into_any_element()
    }
}

fn words(
    label: SharedString,
    pressable: Pressable,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let palette = cx.quiver().palette;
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
