use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, SharedString, Window,
};
use quiver_theme::{Radius, Tokens};

use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::hosts::host_status::HostStatus;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::cut_text::CutText;

const MARGIN_X: f32 = 8.0;
const PADDING_Y: f32 = 11.0;
const GAP: f32 = 4.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 16.0;
const NAME_PADDING: f32 = 4.0;
const ICON: f32 = 23.0;
const SELECTED_WASH: f32 = 0.1;
const OFFLINE_OPACITY: f32 = 0.55;

#[derive(IntoElement)]
pub struct HostTab {
    id: ElementId,
    name: SharedString,
    icon: IconName,
    status: Option<HostStatus>,
    is_selected: bool,
    on_click: Option<ClickFn>,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
}

impl HostTab {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon,
            status: None,
            is_selected: false,
            on_click: None,
            focus: None,
            children: Vec::new(),
        }
    }

    pub fn status(
        mut self,
        status: HostStatus,
    ) -> Self {
        self.status = Some(status);
        self
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn focus_through(
        mut self,
        focus: &FocusHandle,
    ) -> Self {
        self.focus = Some(focus.clone());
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

impl ParentElement for HostTab {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HostTab {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let ink = palette.sidebar_foreground;
        let wash = palette.on_the_rail(ink.opacity(Tokens::ROW_WASH));
        let over = PointerGlide::over(&self.id, Pace::ROW_HOVER, window, cx);
        let rest = match self.is_selected {
            true => palette.on_the_rail(ink.opacity(SELECTED_WASH)),
            false => palette.on_the_rail(ink.opacity(0.0)),
        };
        let is_offline = self.status == Some(HostStatus::Offline);
        let own_focus = || keyed_focus(&self.id, window, cx);
        let focus = self.focus.clone().unwrap_or_else(own_focus);
        let tab = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::ROW, 0.0),
            on_click: self.on_click,
        };
        let (tab, ring) = tab.apart_through(&focus, window, cx);
        tab.children(ring)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(GAP))
            .mx(px(MARGIN_X))
            .py(px(PADDING_Y))
            .rounded(px(Radius::ROW))
            .text_color(ink)
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(over.color(rest, wash))
            .child(over.watcher())
            .when(is_offline, |tab| tab.opacity(OFFLINE_OPACITY))
            .child(Icon::new(self.icon).size(ICON))
            .child(
                div()
                    .max_w_full()
                    .px(px(NAME_PADDING))
                    .child(CutText::new(self.name)),
            )
            .children(self.children)
    }
}
