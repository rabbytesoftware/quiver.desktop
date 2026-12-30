use gpui::prelude::*;
use gpui::{div, px, size, Bounds, Context, Pixels, TestAppContext, Window};
use quiver_ui::{
    BannerRole, IconButton, IconButtonLook, IconName, LargeCard, LargeCardFit, ProgressBlock,
    RoundButton, TileArt,
};

use crate::open;

const TIGHT: [f32; 4] = [761.0, 800.0, 850.0, 900.0];
const ADDRESS: &str = "github.com/someone-with-a-name/and-a-repository-of-theirs/doom@stable";
const TWO_ROWS: f32 = 30.8;
const LONG: &str = "Words that say what this arrow is, which go on and on and on for so long that \
    they fill the second line as well and are cut at its end, as nothing on a card has a third.";

#[derive(Clone, Copy)]
struct Shown {
    width: f32,
    step: &'static str,
}

impl Render for Shown {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fit = LargeCardFit::page(self.width);
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let ink = LargeCard::ink(&art, None, cx);
        let cancel = IconButton::new("cancel", IconName::X)
            .look(IconButtonLook::Banner(BannerRole::Other, ink));
        let icon = IconName::ArrowUpRight;
        let details = RoundButton::new("details", icon, "Open", ink, |_, _, _| {});
        let card = LargeCard::new("card", fit, art, None)
            .source(ADDRESS)
            .description(LONG)
            .child(ProgressBlock::new("Downloading", self.step, 0.5))
            .child(cancel)
            .details(details);
        div().w(px(self.width)).child(card)
    }
}

fn places<const COUNT: usize>(
    shown: Shown,
    parts: [&'static str; COUNT],
    cx: &mut TestAppContext,
) -> [Bounds<Pixels>; COUNT] {
    let (_, cx) = open(cx, move |_, _| shown);
    parts.map(|part| cx.debug_bounds(part).expect(part))
}

#[gpui::test]
fn a_block_of_two_lines_has_the_place_of_one_with_one_line(cx: &mut TestAppContext) {
    const AROUND: [&str; 6] = [
        "card",
        "card.source",
        "card.name",
        "card.description",
        "card.actions",
        "large-art-drawn",
    ];
    const ROW: [&str; 3] = ["progress-block", "cancel", "details"];
    for width in TIGHT {
        let one = Shown { width, step: "" };
        let two = Shown {
            step: "168 MB, 38 sec left",
            ..one
        };
        let around = places(one, AROUND, cx);
        let rows = f32::from(around[1].size.height);
        assert!((rows - TWO_ROWS).abs() < 1.0, "at {width}: {rows}");
        assert_eq!(places(two, AROUND, cx), around, "at {width}");

        let [low, high] = [one, two].map(|shown| places(shown, ROW, cx));
        assert_eq!(low, high, "at {width}");
        let [block, cancel, details] = high.map(|part| part.size);
        assert_eq!(block.height, px(44.0), "at {width}");
        assert_eq!([cancel, details], [size(px(44.0), px(44.0)); 2]);

        let [card, _, _, description, ..] = around;
        let [block, _, details] = high;
        assert!(block.top() > description.bottom(), "at {width}");
        let banner = around[5];
        assert!(description.top() >= around[2].bottom(), "at {width}");
        assert_eq!(card.size.height, banner.size.height, "at {width}");
        assert!(block.bottom() < card.bottom(), "at {width}");
        assert!(details.right() <= around[4].right(), "at {width}");
    }
}

#[gpui::test]
fn both_lines_and_the_bar_have_their_room_on_a_tight_card(cx: &mut TestAppContext) {
    const PARTS: [&str; 4] = [
        "progress-block",
        "progress-verb",
        "progress-step",
        "progress-done",
    ];
    for width in TIGHT {
        let shown = Shown {
            width,
            step: "168 MB, 38 sec left",
        };
        let [block, verb, step, bar] = places(shown, PARTS, cx);
        assert!(verb.top() > block.top(), "at {width}");
        assert!(step.top() >= verb.bottom(), "at {width}");
        assert!(bar.top() > step.bottom(), "at {width}");
        assert_eq!(bar.bottom(), block.bottom(), "at {width}");
    }
}
