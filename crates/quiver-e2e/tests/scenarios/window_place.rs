use crate::support::app::App;
use crate::support::desktop::window_manager::place;
use crate::support::env::Env;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::screen::{until_shown, window_titled, Rect, TitledWindow};

const QUIVER: &str = "Quiver";
const RESTARTS: usize = 2;
const ELSEWHERE: Rect = Rect {
    x: 140,
    y: 90,
    width: 1010,
    height: 640,
};

fn has_the_size(window: &Rect) -> bool {
    (window.width, window.height) == (ELSEWHERE.width, ELSEWHERE.height)
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn quiver_opens_where_it_was_closed() {
    let env = Env::load("window_place");
    let home = Home::fresh(&env, "window_place");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let first = window_titled(QUIVER).rect;
    place(QUIVER, ELSEWHERE);
    let moved = until_shown(QUIVER, |windows| match windows {
        [window] => has_the_size(&window.rect) && window.rect.x != first.x,
        _ => false,
    });
    within("the window to be moved", SHORT, moved).await;
    app.shot("moved").await;
    let left = window_titled(QUIVER).rect;
    app.quit().await;

    for again in 1..=RESTARTS {
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let what = format!("Quiver to be where it was after restart {again}");
        let is_back = |windows: &[TitledWindow]| matches!(windows, [only] if only.rect == left);
        within(&what, SHORT, until_shown(QUIVER, is_back)).await;
        app.shot(&format!("restart-{again}")).await;
        app.quit().await;
    }
}
