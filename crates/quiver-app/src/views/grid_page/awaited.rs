use std::collections::HashMap;

use gpui::TestAppContext;
use quiver_state::domain::{DownloadQueue, LOCAL_CONNECTION_ID};

use crate::demo::{apply_scenario, downloads, popular, Scenario};
use crate::model::{AppModel, Route};
use crate::views::open_app::OpenApp;

type Pair = (&'static str, &'static str);

const OF_A_ROW: [Pair; 2] = [
    (
        "sidebar.unread.0.picture",
        "sidebar.row.github.com/rabbyte/a-very-long-repository-name-for-one-arrow.picture",
    ),
    (
        "sidebar.unread.0.name",
        "sidebar.row.github.com/rabbyte/a-very-long-repository-name-for-one-arrow.name",
    ),
];
const OF_A_CARD: Pair = (
    "library.awaited.0",
    "library.tile.github.com/rabbyte/a-very-long-repository-name-for-one-arrow",
);
const OF_DISCOVER: [Pair; 5] = [
    ("home.awaited.source", "home.featured.source"),
    ("home.awaited.name", "home.featured.name"),
    ("home.awaited.description", "home.featured.description"),
    ("home.awaited.actions", "home.featured.actions"),
    ("home.awaited.banner", "home.featured.banner"),
];
const OF_DOWNLOADS: [Pair; 6] = [
    (
        "downloads.current.awaited.source",
        "downloads.current.source",
    ),
    ("downloads.current.awaited.name", "downloads.current.name"),
    (
        "downloads.current.awaited.description",
        "downloads.current.description",
    ),
    (
        "downloads.current.awaited.actions",
        "downloads.current.actions",
    ),
    (
        "downloads.current.awaited.banner",
        "downloads.current.banner",
    ),
    ("downloads.awaited.0", "downloads.tile.redis"),
];

async fn assert_no_jump(
    route: Route,
    pairs: &[Pair],
    [forget, read]: [fn(&AppModel); 2],
    cx: &mut TestAppContext,
) {
    let open = OpenApp::on(route, cx).await;
    for width in [800.0, 1000.0, 1280.0, 1384.0] {
        let mut open = OpenApp {
            app: open.app.clone(),
            window: &mut *open.window,
        };
        open.app.read_with(open.window, |app, _| forget(app));
        open.is_as_large_as((width, 2400.0));
        let place =
            |open: &mut OpenApp<'_>, name| open.window.debug_bounds(name).expect(name).origin;
        let awaited: Vec<_> = pairs
            .iter()
            .map(|(name, _)| place(&mut open, name))
            .collect();
        open.app.read_with(open.window, |app, _| read(app));
        open.window.run_until_parked();
        let come: Vec<_> = pairs
            .iter()
            .map(|(_, name)| place(&mut open, name))
            .collect();
        assert_eq!(awaited, come, "at {width}");
    }
}

#[gpui::test]
async fn the_library_and_its_rows_come_where_their_placeholders_stood(cx: &mut TestAppContext) {
    let pairs = [OF_A_ROW[0], OF_A_ROW[1], OF_A_CARD];
    let states: [fn(&AppModel); 2] = [
        |app| app.services.arrows.reset(),
        |app| {
            apply_scenario(app, Scenario::Normal);
            let downloads = &app.services.downloads;
            downloads.set_queue(LOCAL_CONNECTION_ID, DownloadQueue::default());
        },
    ];
    assert_no_jump(Route::Library, &pairs, states, cx).await;
}

#[gpui::test]
async fn the_large_card_of_discover_comes_where_its_placeholder_stood(cx: &mut TestAppContext) {
    let states: [fn(&AppModel); 2] = [
        |app| app.home.store().update(|home| *home = Default::default()),
        |app| {
            app.home
                .store()
                .update(|home| home.data = Some(popular::home()));
        },
    ];
    assert_no_jump(Route::Home, &OF_DISCOVER, states, cx).await;
}

#[gpui::test]
async fn the_downloads_come_where_their_placeholders_stood(cx: &mut TestAppContext) {
    let states: [fn(&AppModel); 2] = [
        |app| app.services.downloads.store().update(HashMap::clear),
        downloads::seed,
    ];
    assert_no_jump(Route::Downloads, &OF_DOWNLOADS, states, cx).await;
}
