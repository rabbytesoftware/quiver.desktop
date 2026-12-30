use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    canvas, div, fill, px, size, transparent_black, AnyElement, App, Bounds, ContentMask, Corners,
    Div, ElementId, Hsla, Pixels, Window,
};
use quiver_theme::gradient::SidebarSide;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::painted_window::hidden_foot::HiddenFoot;
use crate::painted_window::page_cut::PageCut;
use crate::painted_window::window_paint::WindowPaint;
use crate::sidebar::frame::frame_sides::{
    corners_of, from_side, page_corners, rounded, PAGE_RADIUS,
};
use crate::sidebar::frame::sidebar_grip::SidebarGrip;
use crate::sidebar::frame::sidebar_measure::SidebarMeasure;
use crate::sidebar::frame::sidebar_place::SidebarPlace;
use crate::sidebar::hosts::host_rail::HostRail;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;
use crate::surfaces::edge::Edge;

const PAGE_LINE: f32 = 1.0;
const CARD_RADIUS: f32 = 12.0;
const CARD_CLEARS_THE_EDGE_BY: f32 = 16.0;
const BEFORE_WHAT_FLOATS: isize = -1;
const THE_HOSTS_FIRST: isize = -1;
const SIDEBAR_FIRST: isize = 0;
const THEN_THE_GRIP: isize = 1;
const THEN_THE_PAGE: isize = 2;
const SLIDE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::DEFAULT),
};

#[derive(IntoElement)]
pub struct AppFrame {
    id: ElementId,
    side: SidebarSide,
    place: SidebarPlace,
    measure: SidebarMeasure,
    sidebar: AnyElement,
    grip: SidebarGrip,
    page: AnyElement,
    paint: Option<WindowPaint>,
    rail: Option<AnyElement>,
    overview: f32,
    foot: HiddenFoot,
}

impl AppFrame {
    pub fn new(
        id: impl Into<ElementId>,
        measure: SidebarMeasure,
        sidebar: impl IntoElement,
        grip: SidebarGrip,
        page: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            side: SidebarSide::Left,
            place: SidebarPlace::default(),
            measure,
            sidebar: sidebar.into_any_element(),
            grip,
            page: page.into_any_element(),
            paint: None,
            rail: None,
            overview: 0.0,
            foot: HiddenFoot::default(),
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

    pub fn paint(
        mut self,
        paint: Option<WindowPaint>,
    ) -> Self {
        self.paint = paint;
        self
    }

    pub fn foot(
        mut self,
        foot: HiddenFoot,
    ) -> Self {
        self.foot = foot;
        self
    }

    pub fn rail(
        mut self,
        rail: impl IntoElement,
        opening: f32,
    ) -> Self {
        self.rail = (opening > 0.0).then(|| rail.into_any_element());
        self.overview = opening;
        self
    }

    fn card_distance(
        &self,
        shown: f32,
    ) -> f32 {
        let SidebarMeasure { width, inset } = self.measure;
        inset - (width + CARD_CLEARS_THE_EDGE_BY) * (1.0 - shown)
    }

    fn page_cut(&self) -> PageCut {
        let opened = self.overview * HostRail::WIDTH;
        let docked = match self.place {
            SidebarPlace::Docked => self.measure.width,
            SidebarPlace::Hidden | SidebarPlace::Peeking => 0.0,
        };
        let (left, right) = match self.side {
            SidebarSide::Left => (opened + docked, -opened),
            SidebarSide::Right => (-opened, opened + docked),
        };
        PageCut {
            left,
            right,
            corners: page_corners(self.side, self.place),
        }
    }

    fn grip_distance(
        &self,
        shown: f32,
    ) -> f32 {
        match self.place {
            SidebarPlace::Docked => self.measure.width,
            SidebarPlace::Peeking => self.card_distance(shown) + self.measure.width,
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
        let (side, place) = (self.side, self.place);
        let SidebarMeasure { width, inset } = self.measure;
        let (card_distance, grip_distance) = (self.card_distance(shown), self.grip_distance(shown));
        let cut = self.page_cut();
        let paint = self
            .paint
            .map(|paint| paint.around(cut).foot(self.foot.clone()));
        let pane = match paint.as_ref().is_some_and(WindowPaint::has_the_page) {
            true => transparent_black(),
            false => palette.pane,
        };
        let page = page_card(self.page, pane, self.foot, side, place, cx);
        let grip = grip_strip(self.grip.beside(side, place), place);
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
                .tab_index(SIDEBAR_FIRST)
                .tab_group()
                .relative()
                .flex_none()
                .w(px(width))
                .h_full()
                .child(sidebar)
        });
        let floating = floating.map(|sidebar| {
            from_side(floating_card(inset), side, card_distance)
                .w(px(width))
                .bg(palette.ground)
                .shadow(elevation::floating_sidebar())
                .child(Edge::around(palette.line, CARD_RADIUS))
                .child(inside_the_card(sidebar))
        });
        let opened = self.overview * HostRail::WIDTH;
        let shell = div()
            .absolute()
            .top_0()
            .size_full()
            .child(row.children(docked).child(page))
            .children(floating)
            .child(from_side(grip, side, grip_distance - SidebarGrip::OVERLAP));
        let rail = self.rail.map(|rail| {
            let strip = div()
                .tab_index(THE_HOSTS_FIRST)
                .tab_group()
                .absolute()
                .top_0()
                .bottom_0()
                .child(rail);
            from_side(strip, side, opened - HostRail::WIDTH)
        });
        div()
            .tab_index(BEFORE_WHAT_FLOATS)
            .tab_group()
            .relative()
            .size_full()
            .overflow_hidden()
            .children(paint)
            .children(rail)
            .child(from_side(shell, side, opened))
    }
}

fn floating_card(inset: f32) -> Div {
    div()
        .debug_selector(|| "sidebar-card".into())
        .tab_index(SIDEBAR_FIRST)
        .tab_group()
        .absolute()
        .top(px(inset))
        .bottom(px(inset))
        .rounded(px(CARD_RADIUS))
        .occlude()
}

fn inside_the_card(sidebar: AnyElement) -> Div {
    div()
        .size_full()
        .rounded(px(CARD_RADIUS))
        .overflow_hidden()
        .child(sidebar)
}

fn grip_strip(
    grip: SidebarGrip,
    place: SidebarPlace,
) -> Div {
    let width = match place {
        SidebarPlace::Hidden => 0.0,
        SidebarPlace::Docked | SidebarPlace::Peeking => SidebarGrip::WIDTH,
    };
    div()
        .tab_index(THEN_THE_GRIP)
        .tab_group()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(width))
        .child(grip)
}

fn page_card(
    page: AnyElement,
    background: Hsla,
    foot: HiddenFoot,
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
        .child(ground(background, foot, page_corners(side, place)))
        .child(page);
    let outline = div()
        .absolute()
        .top(px(-PAGE_LINE))
        .bottom(px(-PAGE_LINE))
        .left(px(-PAGE_LINE))
        .right(px(-PAGE_LINE))
        .border(px(PAGE_LINE))
        .border_color(palette.on_glass(palette.line));
    div()
        .debug_selector(|| "page".into())
        .tab_index(THEN_THE_PAGE)
        .tab_group()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(pane)
        .child(rounded(
            outline,
            corners_of(side, place, PAGE_RADIUS + PAGE_LINE),
        ))
}

fn ground(
    colour: Hsla,
    foot: HiddenFoot,
    corners: Corners<Pixels>,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |card, (), window, _| {
            let deepest = corners.bottom_left.max(corners.bottom_right);
            let shown = match foot.is_hidden() {
                true => card.size.height - deepest,
                false => card.size.height,
            };
            let mask = ContentMask {
                bounds: Bounds::new(card.origin, size(card.size.width, shown)),
            };
            window.with_content_mask(Some(mask), |window| {
                window.paint_quad(fill(card, colour).corner_radii(corners));
            });
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEASURE: SidebarMeasure = SidebarMeasure {
        width: 260.0,
        inset: 8.0,
    };

    #[test]
    fn the_window_is_cut_where_the_page_stands() {
        const DOCKED: SidebarPlace = SidebarPlace::Docked;
        const OPEN: f32 = HostRail::WIDTH;
        for (side, place, opening, left, right) in [
            (SidebarSide::Left, DOCKED, 0.0, 260.0, 0.0),
            (SidebarSide::Right, DOCKED, 0.0, 0.0, 260.0),
            (SidebarSide::Left, DOCKED, 1.0, OPEN + 260.0, -OPEN),
            (SidebarSide::Right, DOCKED, 1.0, -OPEN, OPEN + 260.0),
            (SidebarSide::Left, SidebarPlace::Hidden, 0.0, 0.0, 0.0),
            (SidebarSide::Right, SidebarPlace::Peeking, 1.0, -OPEN, OPEN),
        ] {
            let grip = SidebarGrip::new("grip", "Resize", |_, _, _| {}, |_, _, _| {});
            let frame = AppFrame::new("frame", MEASURE, div(), grip, div())
                .side(side)
                .place(place)
                .rail(div(), opening);
            let wanted = PageCut {
                left,
                right,
                corners: page_corners(side, place),
            };
            assert_eq!(frame.page_cut(), wanted, "{side:?} {place:?} {opening}");
        }
    }
}
