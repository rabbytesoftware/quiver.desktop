use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    black, div, linear_color_stop, linear_gradient, point, px, transparent_white, white, App,
    BoxShadow, ClickEvent, Div, ElementId, FontWeight, SharedString, Window,
};
use quiver_theme::gradient::SidebarSide;
use quiver_theme::Radius;

use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::host_tab::{HostTab, HOVER_WASH};
use crate::style::ids::child_id;
use crate::style::pressable::{ClickFn, FocusRing, Pressable};
use crate::style::theme::ActiveQuiver;

const WIDTH: f32 = 110.0;
const TOP: f32 = 44.0;
const FOOT: f32 = 48.0;
const FOOT_PADDING: f32 = 8.0;
const BACK_HEIGHT: f32 = 36.0;
const BACK_GAP: f32 = 6.0;
const BACK_TEXT: f32 = 13.0;
const EDGE_LIGHT: f32 = 0.08;
const SHADOW_REACH: f32 = 9.0;
const SHADOW_BLUR: f32 = 17.0;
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
        let (angle, reach) = match self.side {
            SidebarSide::Left => (90.0, SHADOW_REACH),
            SidebarSide::Right => (270.0, -SHADOW_REACH),
        };
        let back = Pressable {
            id: child_id(&self.id, "back"),
            enabled: true,
            ring: FocusRing {
                color: palette.tint,
                radius: Radius::ROW,
                border: 0.0,
            },
            on_click: Some(self.on_back),
        };
        let foot = back
            .element(window, cx)
            .flex_1()
            .h(px(BACK_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(BACK_GAP))
            .rounded(px(Radius::ROW))
            .text_size(px(BACK_TEXT))
            .font_weight(FontWeight::MEDIUM)
            .hover(move |style| style.bg(ink.opacity(HOVER_WASH)))
            .child(Icon::new(IconName::ArrowLeft))
            .child(self.back);
        div()
            .relative()
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .h_full()
            .pt(px(TOP))
            .bg(palette.ground)
            .text_color(ink)
            .shadow(vec![BoxShadow {
                color: black().opacity(SHADOW_OPACITY),
                offset: point(px(reach), px(0.0)),
                blur_radius: px(SHADOW_BLUR),
                spread_radius: px(0.0),
            }])
            .child(edge_light(angle))
            .child(
                div()
                    .id(child_id(&self.id, "tabs"))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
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
                    .child(foot),
            )
    }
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
