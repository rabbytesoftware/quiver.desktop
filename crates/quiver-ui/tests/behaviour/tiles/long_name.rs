use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, Window};
use quiver_ui::{ArrowIcon, IconName, LargeCard, LargeCardFit, RoundButton, TileArt};

use crate::open;

const LONG: &str =
    "a-very-long-repository-name-for-one-arrow-that-nobody-has-ever-written-with-a-space-in-it";

struct NamedCard(f32);

impl Render for NamedCard {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fit = LargeCardFit::page(self.0);
        let art = TileArt::new(LONG, "id", "D", 20.0);
        let (ink, label) = (LargeCard::ink(&art, None, cx), "Open details");
        let (icon, height) = (IconName::ArrowSquareOut, fit.control_height);
        let details = RoundButton::new("details", icon, label, ink, height, |_, _, _| {});
        let card = LargeCard::new("large", fit, art, None)
            .icon(ArrowIcon::new("D", 20.0))
            .source(LONG)
            .description(LONG)
            .details(details);
        div().w(px(self.0)).child(card)
    }
}

#[gpui::test]
fn a_long_word_in_a_large_card_stays_beside_its_banner(cx: &mut TestAppContext) {
    for width in [700.0, 1000.0] {
        let (_, cx) = open(cx, move |_, _| NamedCard(width));
        let card = cx.debug_bounds("large").expect("the card");
        let art = cx.debug_bounds("large-art-drawn").expect("the banner");
        assert_eq!(card.size.width, px(width));
        assert!(art.right() <= card.right(), "{art:?} at {width}");
        assert_eq!(art.size.width, art.size.height * 2.0, "at {width}");
    }
}
