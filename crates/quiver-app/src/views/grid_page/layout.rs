use gpui::prelude::*;
use gpui::{div, px, App, Entity, SharedString, Window};
use quiver_state::shell::SidebarSide;
use quiver_ui::ScrollArea;

use crate::model::AppModel;
use crate::views::screen_probe;

const WIDEST: f32 = 1240.0;
const TOP: f32 = 30.0;
const TOP_UNDER_BUTTONS: f32 = 58.0;
const SIDE: f32 = 44.0;
const BOTTOM: f32 = 64.0;

pub fn content_width(
    app: &AppModel,
    window: &Window,
) -> f32 {
    let viewport = f32::from(window.viewport_size().width);
    let sidebar = app.shell.docked_width(f64::from(viewport)) as f32;
    ((viewport - sidebar).min(WIDEST) - 2.0 * SIDE).max(0.0)
}

pub fn page(
    screen: &'static str,
    app: &Entity<AppModel>,
    body: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    let area = ScrollArea::new(SharedString::from(format!("{screen}.scroll")));
    let area = area.tracked(&app.read(cx).page_scroll);
    framed(screen, app.read(cx), area, body)
}

pub(super) fn page_in_place_of(
    screen: &'static str,
    app: &AppModel,
    body: impl IntoElement,
) -> impl IntoElement {
    let area = ScrollArea::new(SharedString::from(format!("{screen}.away")));
    framed(screen, app, area, body)
}

fn framed(
    screen: &'static str,
    app: &AppModel,
    area: ScrollArea,
    body: impl IntoElement,
) -> impl IntoElement {
    let is_beside_buttons =
        app.shell.sidebar.is_docked() && app.shell.sidebar_side == SidebarSide::Left;
    let top = match is_beside_buttons {
        true => TOP,
        false => TOP_UNDER_BUTTONS - app.titlebar_inset(),
    };
    let sheet = div()
        .debug_selector(move || format!("{screen}.sheet"))
        .w_full()
        .max_w(px(WIDEST))
        .mx_auto()
        .pt(px(top))
        .px(px(SIDE))
        .pb(px(BOTTOM))
        .child(body);
    div()
        .id(screen)
        .relative()
        .size_full()
        .child(area.child(sheet))
        .child(screen_probe(screen))
}

#[cfg(test)]
mod tests;
