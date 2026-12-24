use gpui::prelude::*;
use gpui::{canvas, div, App, ContentMask, Div, ElementId, Window};
use quiver_theme::gradient::{fill, Conditions, Fill, SpaceTheme, TextureKind};
use quiver_theme::is_painted;

use crate::painted_window::grain::Grain;
use crate::painted_window::wash::{color_of, Wash};
use crate::style::theme::ActiveQuiver;

#[derive(IntoElement)]
pub struct WindowPaint {
    id: ElementId,
    theme: SpaceTheme,
    conditions: Conditions,
}

impl WindowPaint {
    pub fn new(
        id: impl Into<ElementId>,
        theme: SpaceTheme,
        conditions: Conditions,
    ) -> Self {
        Self {
            id: id.into(),
            theme,
            conditions,
        }
    }
}

impl RenderOnce for WindowPaint {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let has_nothing_picked = !is_painted(&self.theme);
        if has_nothing_picked && !self.conditions.backing().is_see_through() {
            return sheet().bg(cx.quiver().palette.ground);
        }
        let veil = self
            .conditions
            .veil()
            .map(|veil| sheet().bg(color_of(veil)));
        let texture = self.theme.texture();
        let color = fill(&self.theme, self.conditions);
        let washed = washed((self.id.clone(), "wash"), color, window, cx);
        let grained = grained((self.id, "grain"), texture.kind(), window, cx);
        sheet()
            .children(veil)
            .child(washed)
            .child(grained.opacity(texture.opacity() as f32))
    }
}

fn sheet() -> Div {
    div().absolute().top_0().left_0().size_full()
}

fn washed(
    id: impl Into<ElementId>,
    fill: Fill,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let wash = window.use_keyed_state(id, cx, |_, _| Wash::default());
    let paint = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                wash.update(cx, |wash, _| wash.paint(&fill, bounds, window));
            });
        },
    );
    sheet().child(paint.size_full())
}

fn grained(
    id: impl Into<ElementId>,
    kind: TextureKind,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let grain = window.use_keyed_state(id, cx, |_, _| Grain::default());
    let paint = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                grain.update(cx, |grain, _| grain.paint(kind, bounds, window));
            });
        },
    );
    sheet().child(paint.size_full())
}
