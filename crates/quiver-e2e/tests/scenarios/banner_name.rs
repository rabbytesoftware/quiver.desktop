use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::desktop::ink::Ink;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;
use crate::support::screen::Rect;

const OF_THREE_WORDS: &str = "github.com/rabbytesoftware/e2e-needs-tool";
const WIDER_THAN_HIGH: u32 = 4;

async fn above_the_button(app: &mut App) -> Rect {
    let page = app.node("arrow.back").await;
    let button = app.node("arrow.action.install").await;
    let art = app.node("arrow.hero.banner").await;
    Rect {
        x: page.x as i32,
        y: art.y as i32,
        width: (art.x - page.x) as i32,
        height: (button.y - button.h - art.y) as i32,
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_name_of_three_words_stands_on_one_row() {
    let env = Env::load("banner_name");
    let home = Home::fresh(&env, "banner_name");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    register(&core, OF_THREE_WORDS).await;

    app.click(&format!("sidebar.row.{OF_THREE_WORDS}")).await;
    let words = above_the_button(&mut app).await;
    let picture = app.bridge.screenshot_png().await.expect("a picture");
    app.shot("banner").await;
    let name = Ink::of_the_white_in(&picture, words);
    let is_one_row = name.width >= name.height * WIDER_THAN_HIGH;
    assert!(is_one_row, "{} x {} of ink", name.width, name.height);
}
