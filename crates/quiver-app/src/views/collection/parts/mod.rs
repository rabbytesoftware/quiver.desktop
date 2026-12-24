mod hero;
mod members;

use gpui::prelude::*;
use gpui::{div, px, Div};

pub(super) use hero::hero;
pub(super) use members::members;

const HERO_ABOVE: f32 = 14.0;

pub(super) fn below_the_way_back(body: Div) -> Div {
    div().mt(px(HERO_ABOVE)).child(body)
}
