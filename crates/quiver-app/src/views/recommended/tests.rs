use gpui::{Entity, TestAppContext, VisualTestContext};

use quiver_state::domain::LOCAL_CONNECTION_ID;

use super::*;
use crate::views::listing::testing::{go_to, made_for, recommend, LINUX, MAC};
use crate::views::showing::{app_of_the_boards, click, is_shown, show};
use crate::views::starting::testing::core_app;

const GAME: &str = "recommended.tile.github.com/aetherforge/terraria-server";

#[gpui::test]
async fn a_chip_chooses_its_tag_and_the_first_one_every_arrow(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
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
async fn a_tag_leaves_out_the_arrows_without_it(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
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

async fn unreadable(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let app = app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| {
        app.home.store().update(|home| {
            home.data = None;
            home.error = Some("no answer".into());
        });
    });
    let shown = app.clone();
    let (_, window) = show(cx, |cx| RecommendedView::new(shown, cx));
    (app, window)
}

#[gpui::test]
async fn a_page_that_cannot_be_read_is_asked_for_again(cx: &mut TestAppContext) {
    let (app, window) = unreadable(cx).await;
    let asked = |window: &mut VisualTestContext| {
        app.read_with(window, |app, _| app.services.queries.epoch(&home_key()))
    };
    let before = asked(window);
    click(window, "recommended.error.retry");
    assert!(asked(window) > before);
}

#[gpui::test]
async fn view_all_lists_what_fits_the_host_and_everything_once_that_is_asked_for(
    cx: &mut TestAppContext
) {
    let (app, core) = core_app(cx).await;
    let arrows = [
        made_for("mac", &[MAC]),
        made_for("both", &[MAC, LINUX]),
        made_for("unknown", &[]),
    ];
    recommend(&app, &arrows, cx);
    go_to(&app, &core, LOCAL_CONNECTION_ID, LINUX, cx).await;
    let shown = app.clone();
    let (view, window) = show(cx, |cx| RecommendedView::new(shown, cx));
    for (is_listed, wanted) in [
        (false, vec!["both", "unknown"]),
        (true, vec!["mac", "both", "unknown"]),
    ] {
        app.update(window, |app, cx| app.list_unfit(is_listed, cx));
        window.run_until_parked();
        view.read_with(window, |view, _| {
            let arrows = view.model.arrows.iter();
            let names: Vec<&str> = arrows.map(|listed| listed.found.name.as_str()).collect();
            assert_eq!(names, wanted);
        });
    }
}
