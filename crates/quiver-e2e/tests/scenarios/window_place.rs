use crate::support::app::App;
use crate::support::arrow_windows::until_shown;
use crate::support::desktop::window_manager::place;
use crate::support::env::Env;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::sandbox::{window_titled, Rect, TitledWindow};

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
async fn quiver_opens_where_it_was_closed() {
    let Some(env) = Env::load("window_place") else {
        return;
    };
    let home = Home::fresh(&env, "window_place");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let first = window_titled(QUIVER).expect("Quiver's window").rect;
    place(QUIVER, ELSEWHERE);
    let moved = until_shown(QUIVER, |window| {
        window.is_some_and(|window| has_the_size(&window.rect) && window.rect.x != first.x)
    });
    within("the window to be moved", SHORT, moved).await;
    app.shot("moved").await;
    let left = window_titled(QUIVER).expect("Quiver's window").rect;
    app.quit().await;

    for again in 1..=RESTARTS {
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let what = format!("Quiver to be where it was after restart {again}");
        let is_back = |window: Option<&TitledWindow>| window.is_some_and(|w| w.rect == left);
        within(&what, SHORT, until_shown(QUIVER, is_back)).await;
        app.shot(&format!("restart-{again}")).await;
        app.quit().await;
    }
}
