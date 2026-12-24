use gpui::TestAppContext;

use super::*;
use crate::views::showing::{app_of_the_boards, click, is_shown, show};

const GAME: &str = "recommended.tile.github.com/aetherforge/terraria-server";

#[gpui::test]
fn a_chip_chooses_its_tag_and_the_first_one_every_arrow(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(cx, |cx| RecommendedView::new(app, cx));
    for (chip, category) in [
        ("recommended.chip.game", Some("game".to_owned())),
        ("recommended.chip.all", None),
    ] {
        click(window, chip);
        let chosen = view.read_with(window, |view, _| view.category.clone());
        assert_eq!(chosen, category, "{chip}");
    }
}

#[gpui::test]
fn a_tag_leaves_out_the_arrows_without_it(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    for (tag, is_there) in [("game", true), ("no such tag", false)] {
        let shown = app.clone();
        let (_, window) = show(cx, |cx| {
            let mut view = RecommendedView::new(shown, cx);
            view.choose(Some(tag.into()), cx);
            view
        });
        assert_eq!(is_shown(window, GAME), is_there, "{tag}");
    }
}
