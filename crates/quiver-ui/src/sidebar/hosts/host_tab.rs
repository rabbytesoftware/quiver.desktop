use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, SharedString, Window,
};
use quiver_theme::Radius;

use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::hosts::host_icon::HostIcon;
use crate::sidebar::hosts::host_status::HostStatus;
use crate::sidebar::rows::row_look::hover_wash;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::cut_short::CutShort;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};

const MARGIN_X: f32 = 8.0;
const MARGIN_Y: f32 = 3.0;
const PADDING_Y: f32 = 11.0;
const GAP: f32 = 4.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 16.0;
const NAME_PADDING: f32 = 4.0;
const ICON: f32 = 23.0;
const DOT: f32 = 7.0;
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
        let (ink, wash) = (palette.sidebar_foreground, hover_wash(&palette));
        let is_offline = self.status == Some(HostStatus::Offline);
        let icon = match self.status {
            Some(status) => HostIcon::new(self.icon, status)
                .sized(ICON, DOT)
                .into_any_element(),
            None => Icon::new(self.icon).size(ICON).into_any_element(),
        };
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
            .my(px(MARGIN_Y))
            .py(px(PADDING_Y))
            .rounded(px(Radius::ROW))
            .text_color(ink)
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .font_weight(FontWeight::SEMIBOLD)
            .hover(move |style| style.bg(wash))
            .when(self.is_selected, |tab| tab.bg(ink.opacity(SELECTED_WASH)))
            .when(is_offline, |tab| tab.opacity(OFFLINE_OPACITY))
            .child(icon)
            .child(
                div()
                    .max_w_full()
                    .px(px(NAME_PADDING))
                    .cut_short()
                    .child(self.name),
            )
            .children(self.children)
    }
}
