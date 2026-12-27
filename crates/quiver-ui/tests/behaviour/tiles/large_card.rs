use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, Window};
use quiver_ui::{BackLink, Icon, IconName, LargeCard, LargeCardFit, RoundButton, TileArt};

use crate::{centre, open};

struct Host {
    width: f32,
    presses: Vec<&'static str>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let press = |name: &'static str| {
            let host = entity.clone();
            move |cx: &mut gpui::App| host.update(cx, |host, _| host.presses.push(name))
        };
        let [banner, open, back] = ["banner", "open", "back"].map(press);
        let fit = LargeCardFit::page(self.width);
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let ink = LargeCard::ink(&art, None, cx);
        let round = RoundButton::new(
            "open",
            IconName::ArrowSquareOut,
            "Open details",
            ink,
            fit.control_height,
            move |_, _, cx| open(cx),
        );
        let link = BackLink::new(
            "back",
            "Back to",
            Icon::new(IconName::Compass),
            "Discover",
            move |_, _, cx| back(cx),
        );
        let card = LargeCard::new("large", fit, art, None)
            .source("github.com/id/doom@1.0.0")
            .description("Rip and tear.")
            .on_banner(move |_, _, cx| banner(cx))
            .details(round);
        div().w(px(self.width)).child(link).child(card)
    }
}

fn host(width: f32) -> Host {
    Host {
        width,
        presses: Vec::new(),
    }
}

#[gpui::test]
fn the_banner_stands_beside_the_words_or_above_them_and_always_two_by_one(cx: &mut TestAppContext) {
    for (width, is_beside) in [(1000.0, true), (700.0, false)] {
        let (_, cx) = open(cx, move |_, _| host(width));
        let art = cx.debug_bounds("large-art-drawn").expect("the art");
        let button = cx.debug_bounds("open").expect("the button");
        assert_eq!(art.size.width, art.size.height * 2.0, "at {width}");
        assert_eq!(button.right() < art.left(), is_beside, "at {width}");
        assert_eq!(button.top() > art.bottom(), !is_beside, "at {width}");
    }
}

#[gpui::test]
fn each_part_of_the_card_does_its_own_action(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |_, _| host(1000.0));
    for part in ["large-art-drawn", "open", "back"] {
        let at = centre(cx, part);
        cx.simulate_click(at, Modifiers::none());
    }
    let presses = host.read_with(cx, |host, _| host.presses.clone());
    assert_eq!(presses, ["banner", "open", "back"]);
}
