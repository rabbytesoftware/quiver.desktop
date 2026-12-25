use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_theme::Mode;

use crate::demo::testing::demo_app;
use crate::demo::{apply_scenario, route, Scenario};
use crate::model::AppModel;
use crate::shell::AppShell;
use crate::window::testing::{rooted, wear};

const WIDTH: f32 = 1384.0;
const TALL: f32 = 2400.0;
const ALLOWED: f32 = 1.0;
const ANY: f32 = f32::NAN;

type Place = (&'static str, [f32; 4]);

async fn open<'a>(
    page: &str,
    width: f32,
    cx: &'a mut TestAppContext,
) -> (Entity<AppModel>, &'a mut VisualTestContext) {
    let app = demo_app(cx).await;
    cx.update(|cx| wear(cx, Mode::Light));
    let shown = app.clone();
    let (_, window) = rooted(cx, |window, cx| AppShell::new(shown, window, cx));
    window.simulate_resize(size(px(width), px(TALL)));
    if let Some(route) = route::parse(page) {
        app.update(window, |app, cx| app.navigate(route, cx));
    }
    window.run_until_parked();
    (app, window)
}

fn compare(
    page: &str,
    expected: &[Place],
    window: &mut VisualTestContext,
) {
    let seen: Vec<_> = expected
        .iter()
        .map(|(name, wanted)| {
            let place = window.debug_bounds(name).expect(name);
            let sides = [
                place.left(),
                place.top(),
                place.size.width,
                place.size.height,
            ];
            let mut sides = sides.map(f32::from).into_iter().zip(*wanted);
            let is_right = sides.all(|(has, wants)| {
                let is_near = (has - wants).abs() <= ALLOWED;
                wants.is_nan() || is_near
            });
            (name, is_right, place)
        })
        .collect();
    let wrong: Vec<_> = seen.iter().filter(|(_, is_right, _)| !is_right).collect();
    assert!(wrong.is_empty(), "{page}: {wrong:#?}");
}

#[gpui::test]
async fn every_list_stands_where_the_design_has_it(cx: &mut TestAppContext) {
    for (page, places) in [
        (
            "home",
            &[
                ("page-title", [338.0, 30.0, ANY, 44.0]),
                ("home.featured", [338.0, 98.0, 1002.0, 280.5]),
                ("section.home-recents", [338.0, 418.5, 1002.0, 37.2]),
                (
                    "home.recents.tile.github.com/rabbyte/minecraft",
                    [338.0, 473.7, 324.7, 203.7],
                ),
                (
                    "home.recents.tile.github.com/rabbyte/postgres",
                    [676.7, 473.7, 324.7, 203.7],
                ),
                (
                    "home.recents.tile.github.com/rabbyte/syncthing",
                    [1015.3, 473.7, 324.7, 203.7],
                ),
                ("section.home-popular", [338.0, 717.4, 1002.0, 37.8]),
                ("home.chip.all", [338.0, 769.2, ANY, 28.0]),
            ][..],
        ),
        (
            "library",
            &[
                ("library.back", [338.0, 30.0, ANY, 24.0]),
                ("page-title", [338.0, 66.0, ANY, 44.0]),
                ("library.filter.all", [338.0, 128.0, ANY, 28.0]),
                (
                    "library.tile.github.com/rabbyte/a-very-long-repository-name-for-one-arrow",
                    [338.0, 184.0, 240.0, 161.4],
                ),
                (
                    "library.tile.github.com/rabbyte/caddy",
                    [592.0, 184.0, 240.0, 161.4],
                ),
                (
                    "library.tile.github.com/rabbyte/factorio",
                    [846.0, 184.0, 240.0, 161.4],
                ),
                (
                    "library.tile.github.com/rabbyte/grafana",
                    [1100.0, 184.0, 240.0, 161.4],
                ),
                (
                    "library.tile.github.com/rabbyte/jellyfin",
                    [338.0, 367.4, 240.0, 161.4],
                ),
            ],
        ),
        (
            "collections",
            &[(
                "collections.tile.github.com/rabbyte/game-servers",
                [338.0, 138.0, 240.0, 161.4],
            )],
        ),
        (
            "collection:github.com/rabbyte/game-servers",
            &[
                ("collection.hero", [338.0, 68.0, 1002.0, 280.5]),
                (
                    "collection.tile.github.com/rabbyte/minecraft",
                    [338.0, 443.7, 240.0, 161.4],
                ),
            ],
        ),
        (
            "search:server",
            &[
                ("search.for.label", [338.0, 70.0, 190.0, 13.0]),
                (
                    "search.for.github.com/rabbyte/minecraft",
                    [338.0, 123.0, 190.0, 30.0],
                ),
                ("search.count", [560.0, 76.0, ANY, 12.0]),
                ("search.shelf.vault", [560.0, 114.0, 780.0, 12.0]),
                (
                    "search.tile.github.com/rabbyte/minecraft",
                    [560.0, 140.0, 250.7, 166.7],
                ),
            ],
        ),
        (
            "search:zzzz",
            &[("search.empty", [560.0, 116.0, ANY, 18.2])],
        ),
        (
            "downloads",
            &[
                ("page-title", [338.0, 30.0, ANY, 44.0]),
                ("downloads.current", [338.0, 96.0, 1002.0, 280.5]),
                ("downloads.progress", [338.0, 376.5, 1002.0, 52.0]),
                ("downloads.heading.Queue", [338.0, 460.5, ANY, 24.0]),
                ("downloads.tile.redis", [338.0, 496.5, 324.7, ANY]),
            ],
        ),
    ] {
        let (_, window) = open(page, WIDTH, cx).await;
        compare(page, places, window);
    }
}

#[gpui::test]
async fn a_page_with_no_download_says_so_where_the_first_card_would_be(cx: &mut TestAppContext) {
    let (app, window) = open("downloads", WIDTH, cx).await;
    app.read_with(window, |app, _| {
        apply_scenario(app, Scenario::Empty);
        let host = app.services.host.id();
        app.services.downloads.set_queue(&host, Default::default());
    });
    window.run_until_parked();
    let empty = ("downloads.empty", [338.0, 102.0, ANY, 18.2]);
    compare("downloads", &[empty], window);
}

#[gpui::test]
async fn the_cards_keep_their_widths_at_every_width_of_the_window(cx: &mut TestAppContext) {
    const LIBRARY: &str = "library.tile.github.com/rabbyte/caddy";
    const RECENT: &str = "home.recents.tile.github.com/rabbyte/minecraft";
    for (width, three, four) in [
        (1000.0, 196.7, 196.7),
        (1280.0, 290.0, 214.0),
        (1384.0, 324.7, 240.0),
        (1920.0, 374.7, 277.5),
    ] {
        for (page, card, wanted) in [("home", RECENT, three), ("library", LIBRARY, four)] {
            let (_, window) = open(page, width, cx).await;
            compare(page, &[(card, [ANY, ANY, wanted, ANY])], window);
        }
    }
}

#[gpui::test]
async fn the_name_stands_under_the_icon_on_the_narrowest_cards_of_every_grid(
    cx: &mut TestAppContext
) {
    for page in [
        "home",
        "library",
        "recommended",
        "collections",
        "collection:github.com/rabbyte/game-servers",
        "search:server",
        "extensions:github.com/rabbyte/minecraft",
        "downloads",
    ] {
        for width in [800.0, 842.0, 998.0, 1202.0] {
            let (_, window) = open(page, width, cx).await;
            let [icon, name] = ["drawn-mark", "tile-drawn-name"]
                .map(|part| window.debug_bounds(part).expect(part));
            assert!(icon.bottom() <= name.top(), "{page} at {width}");
        }
    }
}
