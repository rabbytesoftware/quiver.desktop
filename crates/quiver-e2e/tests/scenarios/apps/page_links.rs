use crate::support::app::App;
use crate::support::arrow_windows::{until, wait_window};
use crate::support::daemon::Daemon;
use crate::support::desktop::browser::Browser;
use crate::support::desktop::window_manager::click_at;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::open_in_app;
use crate::support::screen::window_titled;

const LINKS: &str = "github.com/rabbytesoftware/e2e-links";
const TITLE: &str = "E2E Links";
const DRAWN: &str = "/drawn";
const CLICKED_WEB: &str = "/clicked-web";
const CLICKED_UNKNOWN: &str = "/clicked-unknown";
const WEB: &str = "https://quiver.example/opened";

async fn wait_fetched(
    app: &mut App,
    path: &str,
) {
    until(app, &format!("the page to fetch {path}"), |windows| {
        let mut asked = windows["protocol"].as_array().into_iter().flatten();
        asked.any(|exchange| exchange["path"] == path)
    })
    .await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_web_link_opens_the_browser_and_an_unknown_one_does_nothing() {
    let env = Env::load("page_links");
    let home = Home::fresh(&env, "page_links");
    let browser = Browser::standing_in(&home);
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    open_in_app(&mut app, &core, LINKS).await;
    wait_window(TITLE).await;
    wait_fetched(&mut app, DRAWN).await;

    let window = window_titled(TITLE);
    let page = window.pages.first().expect("its page");
    let middle = page.x + page.width / 2;
    let quarter = page.height / 4;
    click_at(middle, page.y + page.height - quarter);
    wait_fetched(&mut app, CLICKED_UNKNOWN).await;
    click_at(middle, page.y + quarter);
    wait_fetched(&mut app, CLICKED_WEB).await;
    assert_eq!(browser.wait_opened().await, [WEB]);
    wait_window(TITLE).await;
}
