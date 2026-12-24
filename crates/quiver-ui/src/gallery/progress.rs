use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};

use super::layout::{gid, section};
use super::state::Gallery;
use crate::{Button, DotBar};

const WIDTH: f32 = 900.0;
const STEP: f32 = 0.25;

pub(super) fn page(
    gallery: &Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let reached = gallery.reached;
    let percent = format!("{:.0}%", reached * 100.0);
    let further = Button::new("g-further")
        .label("Further")
        .on_click(cx.listener(|this, _, _, cx| {
            this.reached = (this.reached + STEP) % (1.0 + STEP);
            cx.notify();
        }));
    let bars = [
        bar("moving", "Downloading").progress(reached, percent.clone()),
        bar("paused", "Paused")
            .progress(reached, percent)
            .paused(true),
        bar("unmeasured", "Downloading"),
    ]
    .map(|bar| div().w(px(WIDTH)).child(bar).into_any_element());
    vec![
        section("Dot bar", bars.into(), cx),
        div().flex().child(further).into_any_element(),
    ]
}

fn bar(
    name: &str,
    state: &'static str,
) -> DotBar {
    let facts = [state, "24 MB/s", "1 min left", "118 MB/s on disk"];
    DotBar::new(
        gid(format!("g-bar-{name}")),
        facts.map(Into::into).into(),
        "1.4 GB of 3.2 GB",
    )
}
