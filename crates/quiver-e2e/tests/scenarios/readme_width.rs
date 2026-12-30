use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::register;

const NARROW: (u32, u32) = (1000, 520);
const READABLE: f32 = 500.0;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_readme_stays_readable_in_a_narrow_window() {
    let env = Env::load("readme_width");
    let home = Home::fresh(&env, "readme_width");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let long = required("QUIVER_E2E_UPDATABLE_NS");
    register(&core, &long).await;
    app.resize(NARROW).await;
    app.click(&format!("sidebar.row.{long}")).await;
    let readme = app.node("arrow.readme").await;
    app.shot("narrow").await;
    assert!(readme.w >= READABLE, "it is {} px wide", readme.w);
}
