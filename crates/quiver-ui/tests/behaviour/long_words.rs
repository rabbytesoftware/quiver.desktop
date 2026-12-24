use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, Window};
use quiver_ui::{
    ArrowIcon, Dialog, DialogHeader, DialogTitle, IconName, LargeCard, LargeCardFit, RoundButton,
    Tag, TileArt,
};

use crate::open;

const WIDTH: f32 = 700.0;
const DIALOG: f32 = 520.0;
const LONG: &str =
    "a-very-long-repository-name-for-one-arrow-that-nobody-has-ever-written-with-a-space-in-it";

struct TitledDialog;

impl Render for TitledDialog {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let count = div()
            .debug_selector(|| "count".into())
            .flex_none()
            .child(Tag::new("12"));
        let row = div()
            .flex()
            .items_center()
            .child(DialogTitle::new(LONG))
            .child(count);
        let header = DialogHeader::new().child(row);
        let dialog = Dialog::new("dialog").open(true).width(DIALOG);
        div().size_full().child(dialog.child(header))
    }
}

struct NamedCard(f32);

impl Render for NamedCard {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let fit = LargeCardFit::page(self.0);
        let (ink, label) = (LargeCard::ink(None), "Open details");
        let (icon, height) = (IconName::ArrowSquareOut, fit.control_height);
        let details = RoundButton::new("details", icon, label, ink, height, |_, _, _| {});
        let art = TileArt::new(LONG, "id", "D", 20.0);
        let card = LargeCard::new("large", fit, art, None)
            .icon(ArrowIcon::new("D", 20.0))
            .source(LONG)
            .description(LONG)
            .details(details);
        div().w(px(self.0)).child(card)
    }
}

#[gpui::test]
fn a_long_word_in_the_title_of_a_dialog_leaves_room_for_what_stands_beside_it(
    cx: &mut TestAppContext
) {
    let (_, cx) = open(cx, |_, _| TitledDialog);
    let dialog = cx.debug_bounds("dialog").expect("the dialog");
    let close = cx.debug_bounds("dialog-close").expect("the close button");
    let count = cx.debug_bounds("count").expect("the count");
    assert_eq!(dialog.size.width, px(DIALOG));
    assert!(count.right() <= close.left(), "{count:?} {close:?}");
}

#[gpui::test]
fn a_long_word_in_a_large_card_stays_beside_its_banner(cx: &mut TestAppContext) {
    for width in [WIDTH, 1000.0] {
        let (_, cx) = open(cx, move |_, _| NamedCard(width));
        let card = cx.debug_bounds("large").expect("the card");
        let art = cx.debug_bounds("large-art-drawn").expect("the banner");
        assert_eq!(card.size.width, px(width));
        assert!(art.right() <= card.right(), "{art:?} at {width}");
        assert_eq!(art.size.width, art.size.height * 2.0, "at {width}");
    }
}
