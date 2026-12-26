use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};

use super::layout::{gid, section};
use super::state::Gallery;
use crate::{BarNumbers, Button, DotBar, LargeCardFit, LargePlaceholder, RowPlaceholder, Skeleton};

const WIDTH: f32 = 900.0;
const NARROW: f32 = 420.0;
const LINE: f32 = 14.0;
const HALF: f32 = 0.5;
const STEP: f32 = 0.25;

pub(super) fn page(
    gallery: &Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let reached = gallery.reached;
    let further = Button::new("g-further")
        .label("Further")
        .on_click(cx.listener(|this, _, _, cx| {
            this.reached = (this.reached + STEP) % (1.0 + STEP);
            cx.notify();
        }));
    let bars = [
        bar("moving", "Downloading", Some(reached), WIDTH),
        bar("narrow", "Downloading", Some(reached), NARROW),
        bar("paused", "Paused", Some(reached), WIDTH).paused(true),
        bar("unmeasured", "Downloading", None, WIDTH),
    ]
    .map(IntoElement::into_any_element);
    vec![
        section("Dot bar", bars.into(), cx),
        section("Placeholders", placeholders().into(), cx),
        div().flex().child(further).into_any_element(),
    ]
}

fn placeholders() -> [AnyElement; 5] {
    let [picture, line, short] = [(WIDTH, NARROW / 2.0), (WIDTH, LINE), (NARROW, LINE)]
        .map(|(width, height)| Skeleton::new(px(width), px(height)).into_any_element());
    let card = LargePlaceholder::new("g-large-awaited", LargeCardFit::page(WIDTH))
        .two_lines()
        .icon_action()
        .details();
    let card = div().w(px(WIDTH)).child(card).into_any_element();
    let row = RowPlaceholder::new("g-row-awaited", HALF);
    let row = div().w(px(NARROW)).child(row).into_any_element();
    [picture, line, short, card, row]
}

fn bar(
    name: &str,
    stage: &'static str,
    reached: Option<f32>,
    width: f32,
) -> DotBar {
    let numbers = BarNumbers {
        percent: reached.map(|share| format!("{:.0}%", share * 100.0).into()),
        kept_end: None,
        stage: stage.into(),
        step: None,
        speed: Some("24 MB/s".into()),
        time_left: Some("1 min left".into()),
        size: Some("1.4 GB of 3.2 GB".into()),
    };
    DotBar::new(gid(format!("g-bar-{name}")), width, numbers).reached(reached)
}
