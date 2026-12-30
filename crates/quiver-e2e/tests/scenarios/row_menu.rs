use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::desktop::native_menu::{choose, opened};
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;
use serde_json::json;

const SLOW: &str = "github.com/rabbytesoftware/e2e-slow";
const STEPS: [(&str, &str, &str); 3] = [
    ("Install", "ready", "arrow.action.start"),
    ("Start", "running", "arrow.action.stop"),
    ("Stop", "ready", "arrow.action.start"),
];

async fn open_menu(
    app: &mut App,
    row: &str,
    first: &str,
    nth: usize,
) -> Vec<String> {
    if let Err(e) = app.bridge.right_click(row).await {
        app.fail(&format!("right-click {row}: {e}")).await;
    }
    let items = opened(app, nth).await;
    assert_eq!(items[0], first, "{items:?}");
    let starts = items.iter().any(|item| item == "Start");
    assert_eq!(starts, first == "Start", "{items:?}");
    for other in ["Settings…", "Inspect…"] {
        assert!(items.iter().any(|item| item == other), "{items:?}");
    }
    items
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_row_menu_is_the_os_menu_and_runs_what_the_page_offers() {
    let env = Env::load("row_menu");
    let home = Home::fresh(&env, "row_menu");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let slow = register(&core, SLOW).await;
    let row = format!("sidebar.row.{SLOW}");
    app.node(&row).await;

    let link = app.node("home.library.view-all").await;
    let shelf = app.node("section.home-library").await;
    let main = app.node("screen.home").await;
    if link.x + link.w < shelf.x + shelf.w - 1. || shelf.w < main.w - 120. {
        app.fail(&format!(
            "the Library link {link:?} does not end a full-width row {shelf:?} in {main:?}"
        ))
        .await;
    }

    let tile = format!("home.library.tile.{SLOW}");
    app.scroll_to(&tile, "screen.home").await;
    if let Err(e) = app.bridge.hover(&tile).await {
        app.fail(&format!("hover {tile}: {e}")).await;
    }
    app.matching(json!({"id": tile, "state_contains": "lifted"}))
        .await;
    app.shot("tile-lifted").await;
    if let Err(e) = app.bridge.hover("home.library.view-all").await {
        app.fail(&format!("hover away: {e}")).await;
    }
    app.gone_matching(json!({"id": tile, "state_contains": "lifted"}))
        .await;

    open_menu(&mut app, &row, "Install", 1).await;
    app.shot("menu-open").await;
    if let Err(e) = app.bridge.os_key("Escape").await {
        app.fail(&format!("escape: {e}")).await;
    }
    app.signal("menu.native.closed.1").await;
    assert!(app.find("screen.home").await.is_some());

    app.click(&row).await;
    app.node("screen.arrow").await;

    for (nth, (action, state, then)) in STEPS.into_iter().enumerate() {
        let nth = nth + 2;
        let items = open_menu(&mut app, &row, action, nth).await;
        choose(&mut app, &items, action, nth).await;
        wait_arrow(&core, &slow, state, |arrow| arrow.state == state).await;
        app.node(then).await;
        app.gone("arrow.progress").await;
    }
}
