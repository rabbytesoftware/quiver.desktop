use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div, ElementId, Window};
use quiver_theme::gradient::SidebarSide;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::sidebar::frame::frame_sides::{from_side, page_corners, rounded};
use crate::sidebar::frame::sidebar_grip::SidebarGrip;
use crate::sidebar::frame::sidebar_place::SidebarPlace;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;

const PAGE_RADIUS: f32 = 14.0;
const PAGE_LINE: f32 = 1.0;
const CARD_RADIUS: f32 = 12.0;
const CARD_INSET: f32 = 8.0;
const CARD_CLEARS_THE_EDGE_BY: f32 = 16.0;
const SLIDE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::DEFAULT),
};

#[derive(IntoElement)]
pub struct AppFrame {
    id: ElementId,
    side: SidebarSide,
    place: SidebarPlace,
    width: f32,
    sidebar: AnyElement,
    grip: SidebarGrip,
    page: AnyElement,
}

impl AppFrame {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        sidebar: impl IntoElement,
        grip: SidebarGrip,
        page: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            side: SidebarSide::Left,
            place: SidebarPlace::default(),
            width,
            sidebar: sidebar.into_any_element(),
            grip,
            page: page.into_any_element(),
        }
    }

    pub fn side(
        mut self,
        side: SidebarSide,
    ) -> Self {
        self.side = side;
        self
    }

    pub fn place(
        mut self,
        place: SidebarPlace,
    ) -> Self {
        self.place = place;
        self
    }

    fn card_distance(
        &self,
        shown: f32,
    ) -> f32 {
        CARD_INSET - (self.width + CARD_CLEARS_THE_EDGE_BY) * (1.0 - shown)
    }

    fn grip_distance(
        &self,
        shown: f32,
    ) -> f32 {
        match self.place {
            SidebarPlace::Docked => self.width,
            SidebarPlace::Peeking => self.card_distance(shown) + self.width,
            SidebarPlace::Hidden => 0.0,
        }
    }
}

impl RenderOnce for AppFrame {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let is_shown = f32::from(u8::from(self.place.is_shown()));
        let shown = glided(child_id(&self.id, "slide"), is_shown, SLIDE, window, cx);
        let palette = cx.quiver().palette;
        let (side, place, width) = (self.side, self.place, self.width);
        let (card_distance, grip_distance) = (self.card_distance(shown), self.grip_distance(shown));
        let page = page_card(self.page, side, place, cx);
        let grip = grip_strip(self.grip, place);
        let row = div()
            .size_full()
            .flex()
            .when(side == SidebarSide::Right, Styled::flex_row_reverse);
        let (docked, floating) = match place {
            SidebarPlace::Docked => (Some(self.sidebar), None),
            SidebarPlace::Hidden | SidebarPlace::Peeking => (None, Some(self.sidebar)),
        };
        let docked = docked.map(|sidebar| {
            div()
                .debug_selector(|| "sidebar".into())
                .relative()
                .flex_none()
                .w(px(width))
                .h_full()
                .child(sidebar)
        });
        let floating = floating.filter(|_| shown > 0.0).map(|sidebar| {
            from_side(floating_card(), side, card_distance)
                .w(px(width))
                .bg(palette.ground)
                .shadow(elevation::floating_sidebar(palette.line))
                .child(sidebar)
        });
        div()
            .relative()
            .size_full()
            .child(row.children(docked).child(page))
            .children(floating)
            .child(from_side(grip, side, grip_distance - SidebarGrip::OVERLAP))
    }
}

fn floating_card() -> Div {
    div()
        .debug_selector(|| "sidebar-card".into())
        .absolute()
        .top(px(CARD_INSET))
        .bottom(px(CARD_INSET))
        .rounded(px(CARD_RADIUS))
        .overflow_hidden()
        .occlude()
}

fn grip_strip(
    grip: SidebarGrip,
    place: SidebarPlace,
) -> Div {
    let width = match place {
        SidebarPlace::Hidden => 0.0,
        SidebarPlace::Docked | SidebarPlace::Peeking => SidebarGrip::WIDTH,
    };
    div().absolute().top_0().bottom_0().w(px(width)).child(grip)
}

fn page_card(
    page: AnyElement,
    side: SidebarSide,
    place: SidebarPlace,
    cx: &App,
) -> Div {
    let palette = cx.quiver().palette;
    let pane = div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(palette.pane)
        .child(page);
    let outline = div()
        .absolute()
        .top(px(-PAGE_LINE))
        .bottom(px(-PAGE_LINE))
        .left(px(-PAGE_LINE))
        .right(px(-PAGE_LINE))
        .border(px(PAGE_LINE))
        .border_color(palette.line);
    div()
        .debug_selector(|| "page".into())
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(rounded(pane, page_corners(side, place, PAGE_RADIUS)))
        .child(rounded(
            outline,
            page_corners(side, place, PAGE_RADIUS + PAGE_LINE),
        ))
}
