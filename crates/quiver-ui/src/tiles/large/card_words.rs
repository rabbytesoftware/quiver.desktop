use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, ElementId};

use crate::text::wrapped_text::wrapping_box;
use crate::tiles::large::large_card_fit::LargeCardFit;

pub(super) const TITLE_ICON: f32 = 1.05;
const TITLE_ICON_GAP: f32 = 0.3;
const TITLE_ICON_BELOW: f32 = 0.06;
const DESCRIPTION_WIDTH: f32 = 400.0;
const ACTIONS_GAP: f32 = 10.0;
const ACTIONS_ABOVE: f32 = 14.0;
const DETAILS_BEFORE: f32 = 6.0;

pub(super) struct CardWords {
    pub id: ElementId,
    pub source: AnyElement,
    pub icon: Option<AnyElement>,
    pub name: AnyElement,
    pub description: AnyElement,
    pub notes: Option<Div>,
    pub acting: AnyElement,
}

impl CardWords {
    pub fn laid_out(
        self,
        fit: LargeCardFit,
    ) -> Div {
        let gap = px(fit.gap);
        let id = self.id;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .when(fit.is_stacked, |words| words.w(px(fit.banner_width)))
            .px(px(fit.padding_x))
            .py(px(fit.padding_y))
            .child(marked(&id, "source").mb_auto().child(self.source))
            .child(titled(&id, self.icon, self.name, fit.title).mt(gap))
            .child(
                marked(&id, "description")
                    .mt(gap)
                    .max_w(px(DESCRIPTION_WIDTH))
                    .child(self.description),
            )
            .children(self.notes.map(|notes| notes.mt(gap)))
            .child(self.acting)
            .child(div().h(gap).mt_auto())
    }
}

fn marked(
    id: &ElementId,
    part: &'static str,
) -> Div {
    let selector = format!("{id}.{part}");
    wrapping_box().debug_selector(move || selector)
}

fn titled(
    id: &ElementId,
    icon: Option<AnyElement>,
    name: AnyElement,
    size: f32,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(TITLE_ICON_GAP * size))
        .when(icon.is_some(), |row| row.pb(px(TITLE_ICON_BELOW * size)))
        .children(icon)
        .child(marked(id, "name").flex_1().child(name))
}

pub(super) fn acting(
    id: &ElementId,
    actions: Vec<AnyElement>,
    details: Option<AnyElement>,
    fit: LargeCardFit,
) -> Div {
    let selector = format!("{id}.actions");
    let above = ACTIONS_ABOVE + fit.gap;
    let is_empty = actions.is_empty() && details.is_none();
    let mut actions = actions.into_iter();
    let first = actions
        .next()
        .map(|action| div().flex().min_w_0().child(action));
    let others = actions.map(|action| div().flex_none().child(action));
    let details = details.map(|button| div().flex_none().ml(px(DETAILS_BEFORE)).child(button));
    div()
        .debug_selector(move || selector)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(ACTIONS_GAP))
        .mt_auto()
        .pt(px(above))
        .when(!is_empty, |row| row.h(px(above + fit.control_height)))
        .children(first)
        .children(others)
        .children(details)
}
