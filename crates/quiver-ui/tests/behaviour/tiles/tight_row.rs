use gpui::prelude::*;
use gpui::{div, px, Bounds, Context, Pixels, TestAppContext, Window};
use quiver_ui::{
    BannerRole, IconButton, IconButtonLook, IconName, LargeCard, LargeCardFit, ProgressBlock,
    RoundButton, TileArt,
};

use crate::open;

const TIGHT: [f32; 3] = [761.0, 816.0, 900.0];
const ADDRESS: &str = "github.com/someone-with-a-name/and-a-repository-of-theirs/doom@stable";
const TWO_ROWS: f32 = 30.8;
const LONG: &str = "Words that say what this arrow is, which go on and on and on for so long that \
    they fill the second line as well and are cut at its end, as nothing on a card has a third.";

#[derive(Clone, Copy)]
struct Shown {
    width: f32,
    step: &'static str,
    lines: usize,
}

impl Render for Shown {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fit = LargeCardFit::page(self.width);
        let height = fit.control_height_beside(self.lines);
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let ink = LargeCard::ink(&art, None, cx);
        let cancel = IconButton::new("cancel", IconName::X)
            .look(IconButtonLook::Banner(BannerRole::Other, ink))
            .height(height);
        let icon = IconName::ArrowUpRight;
        let details = RoundButton::new("details", icon, "Open", ink, height, |_, _, _| {});
        let card = LargeCard::new("card", fit, art, None)
            .source(ADDRESS)
            .description(LONG)
            .child(ProgressBlock::new("Downloading", self.step, 0.5).height(height))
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
fn a_block_of_two_lines_grows_in_its_place_and_moves_nothing(cx: &mut TestAppContext) {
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
        let one = Shown {
            width,
            step: "",
            lines: 1,
        };
        let two = Shown {
            step: "168 MB, 38 sec left",
            lines: 2,
            ..one
        };
        let around = places(one, AROUND, cx);
        let rows = f32::from(around[1].size.height);
        assert!((rows - TWO_ROWS).abs() < 1.0, "at {width}: {rows}");
        assert_eq!(places(two, AROUND, cx), around, "at {width}");

        let [low, high] = [one, two].map(|shown| places(shown, ROW, cx));
        assert_eq!(low.map(|part| part.size.height), [px(34.0); 3]);
        assert_eq!(high.map(|part| part.size.height), [px(44.0); 3]);
        let middle = |row: [Bounds<Pixels>; 3]| row.map(|part| part.center().y);
        assert_eq!(middle(low), middle(high), "at {width}");

        let [card, _, _, description, ..] = around;
        let [block, _, details] = high;
        assert!(block.top() > description.bottom(), "at {width}");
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
            lines: 2,
        };
        let [block, verb, step, bar] = places(shown, PARTS, cx);
        assert!(verb.top() > block.top(), "at {width}");
        assert!(step.top() >= verb.bottom(), "at {width}");
        assert!(bar.top() > step.bottom(), "at {width}");
        assert_eq!(bar.bottom(), block.bottom(), "at {width}");
    }
}
