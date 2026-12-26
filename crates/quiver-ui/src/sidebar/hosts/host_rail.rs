use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    black, div, linear_color_stop, linear_gradient, point, px, transparent_white, white, App,
    BoxShadow, ClickEvent, Div, ElementId, SharedString, Window,
};
use quiver_theme::gradient::SidebarSide;
use quiver_theme::Tokens;

use crate::pictures::icon_name::IconName;
use crate::sidebar::foot::foot_button::FootButton;
use crate::sidebar::frame::frame_sides::from_side;
use crate::sidebar::hosts::host_tab::HostTab;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::style::pressable::ClickFn;
use crate::style::tab_place::keeps_place::KeepsPlace;

const WIDTH: f32 = 110.0;
const TOP: f32 = 44.0;
const BETWEEN_TABS: f32 = 3.0;
const FOOT: f32 = 48.0;
const FOOT_PADDING: f32 = 8.0;
const BACK_ICON: f32 = 16.0;
const BACK_GAP: f32 = 6.0;
const EDGE_LIGHT: f32 = 0.08;
const SHADOW_REACH: f32 = 9.0;
const SHADOW_SIGMA: f32 = 8.5;
const SHADOW_WIDTH: f32 = 40.0;
const SHADOW_OPACITY: f32 = 0.04;

#[derive(IntoElement)]
pub struct HostRail {
    id: ElementId,
    side: SidebarSide,
    tabs: Vec<HostTab>,
    back: SharedString,
    on_back: ClickFn,
}

impl HostRail {
    pub const WIDTH: f32 = WIDTH;

    pub fn new(
        id: impl Into<ElementId>,
        side: SidebarSide,
        back: impl Into<SharedString>,
        on_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            side,
            tabs: Vec::new(),
            back: back.into(),
            on_back: Rc::new(on_back),
        }
    }

    pub fn tabs(
        mut self,
        tabs: Vec<HostTab>,
    ) -> Self {
        self.tabs = tabs;
        self
    }
}

impl RenderOnce for HostRail {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let ink = palette.sidebar_foreground;
        let angle = match self.side {
            SidebarSide::Left => 90.0,
            SidebarSide::Right => 270.0,
        };
        let on_back = self.on_back;
        let back = FootButton::new(
            child_id(&self.id, "back"),
            IconName::ArrowLeft,
            self.back,
            move |event, window, cx| on_back(event, window, cx),
        )
        .spaced(BACK_ICON, BACK_GAP)
        .wash(palette.on_the_rail(ink.opacity(Tokens::ROW_WASH)));
        div()
            .relative()
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .h_full()
            .pt(px(TOP))
            .text_color(ink)
            .child(shadow_beside(self.side))
            .child(edge_light(angle))
            .child(
                div()
                    .id(child_id(&self.id, "tabs"))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap(px(BETWEEN_TABS))
                    .py(px(BETWEEN_TABS))
                    .overflow_y_scroll()
                    .children(self.tabs),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(FOOT))
                    .px(px(FOOT_PADDING))
                    .child(back),
            )
            .keeps_place(self.id, window, cx)
    }
}

fn shadow_beside(side: SidebarSide) -> Div {
    let reach = match side {
        SidebarSide::Left => SHADOW_REACH,
        SidebarSide::Right => -SHADOW_REACH,
    };
    let rail = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(WIDTH))
        .shadow(vec![BoxShadow {
            color: black().opacity(SHADOW_OPACITY),
            offset: point(px(reach), px(0.0)),
            blur_radius: px(SHADOW_SIGMA),
            spread_radius: px(0.0),
        }]);
    let outside = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(SHADOW_WIDTH))
        .overflow_hidden()
        .child(from_side(rail, side, -WIDTH));
    from_side(outside, side, WIDTH)
}

fn edge_light(angle: f32) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(linear_gradient(
            angle,
            linear_color_stop(transparent_white(), 0.0),
            linear_color_stop(white().opacity(EDGE_LIGHT), 1.0),
        ))
}
