use gpui::prelude::*;
use gpui::{canvas, div, App, Bounds, ContentMask, Div, ElementId, Entity, Pixels, Window};
use quiver_theme::gradient::{Fill, TextureKind};
use quiver_theme::WindowCoat;

use crate::painted_window::corners::{paint_corners, paint_the_ground};
use crate::painted_window::grain::Grain;
use crate::painted_window::hidden_foot::HiddenFoot;
use crate::painted_window::page_cut::PageCut;
use crate::painted_window::wash::Wash;

#[derive(IntoElement)]
pub struct WindowPaint {
    id: ElementId,
    coat: WindowCoat,
    cut: Option<PageCut>,
    foot: HiddenFoot,
}

impl WindowPaint {
    pub fn new(
        id: impl Into<ElementId>,
        coat: WindowCoat,
    ) -> Self {
        Self {
            id: id.into(),
            coat,
            cut: None,
            foot: HiddenFoot::default(),
        }
    }

    pub(crate) fn around(
        mut self,
        cut: PageCut,
    ) -> Self {
        self.cut = Some(cut);
        self
    }

    pub(crate) fn foot(
        mut self,
        foot: HiddenFoot,
    ) -> Self {
        self.foot = foot;
        self
    }

    pub(crate) fn has_the_page(&self) -> bool {
        self.coat.page.is_some()
    }
}

impl RenderOnce for WindowPaint {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let WindowCoat {
            fill,
            page,
            texture,
        } = self.coat;
        let (id, kind) = (self.id, texture.kind());
        let grain = window.use_keyed_state((id.clone(), "grain"), cx, |_, _| Grain::default());
        let wash = window.use_keyed_state((id.clone(), "wash"), cx, |_, _| Wash::default());
        let opacity = texture.opacity() as f32;
        let Some((cut, page)) = self.cut.zip(page) else {
            let all = |bounds, _: f32| vec![bounds];
            return sheet()
                .child(washed(wash, fill, all))
                .child(grained(grain, kind, all).opacity(opacity));
        };
        let page_wash = window.use_keyed_state((id, "page"), cx, |_, _| Wash::default());
        let beside = move |bounds, scale| cut.pieces(bounds, scale).beside.to_vec();
        let inside = move |bounds, scale| cut.pieces(bounds, scale).inside.to_vec();
        let on_page = move |bounds, scale| vec![cut.pieces(bounds, scale).page];
        let page_opacity = page.texture_opacity as f32;
        sheet()
            .child(washed(wash, fill.clone(), beside))
            .child(washed(page_wash, page.fill.clone(), inside))
            .child(rounded_off(cut, self.foot, fill, page.fill))
            .child(grained(grain.clone(), kind, beside).opacity(opacity))
            .child(grained(grain, kind, on_page).opacity(page_opacity))
    }
}

fn sheet() -> Div {
    div().absolute().top_0().left_0().size_full()
}

fn washed(
    wash: Entity<Wash>,
    fill: Fill,
    places: impl Fn(Bounds<Pixels>, f32) -> Vec<Bounds<Pixels>> + 'static,
) -> Div {
    painted_in(places, move |bounds, window, cx| {
        wash.update(cx, |wash, _| wash.paint(&fill, bounds, window));
    })
}

fn grained(
    grain: Entity<Grain>,
    kind: TextureKind,
    places: impl Fn(Bounds<Pixels>, f32) -> Vec<Bounds<Pixels>> + 'static,
) -> Div {
    painted_in(places, move |bounds, window, cx| {
        grain.update(cx, |grain, _| grain.paint(kind, bounds, window));
    })
}

fn painted_in(
    places: impl Fn(Bounds<Pixels>, f32) -> Vec<Bounds<Pixels>> + 'static,
    paint: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> Div {
    let painted = canvas(
        |_, _, _| (),
        move |whole, (), window, cx| {
            let places = places(whole, window.scale_factor()).into_iter();
            for bounds in places.filter(|place| !place.is_empty()) {
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    paint(whole, window, cx)
                });
            }
        },
    );
    sheet().child(painted.size_full())
}

fn rounded_off(
    cut: PageCut,
    foot: HiddenFoot,
    outside: Fill,
    page: Fill,
) -> Div {
    let painted = canvas(
        |_, _, _| (),
        move |whole, (), window, _| {
            let pieces = cut.pieces(whole, window.scale_factor());
            let fills = [&outside, &page];
            paint_corners(pieces.at_the_top(), pieces.page, fills, whole, window);
            let foot_corners = pieces.at_the_foot();
            match foot.is_hidden() {
                true => paint_the_ground(foot_corners, &outside, whole, window),
                false => paint_corners(foot_corners, pieces.page, fills, whole, window),
            }
        },
    );
    sheet().child(painted.size_full())
}
