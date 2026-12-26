use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::core_update::daemons;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::install;
use crate::support::switching::{
    open_during_the_switch, wait_switched, wait_told, wait_until_it_waits,
};
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-desktop";
const DESKTOP: &str = "github.com/rabbytesoftware/e2e-desktop";
const NEXT: &str = "github.com/rabbytesoftware/e2e-desktop@beta";
const NAME: &str = "E2E Desktop";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_switch_waits_for_the_open_app_and_goes_on_once_it_is_closed() {
    let env = Env::load("switch_waits");
    let upstream = Upstream::load();
    let home = Home::fresh(&env, "switch_waits");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let desktop = install(&core, DESKTOP).await;
    upstream.publish_repo_tag(REPO, "beta-1.0");

    let folder = home.quiver().join("namespaces").join(&desktop);
    let program = folder.join("e2e-desktop");
    let mut opened = open_during_the_switch(&core, &desktop, &folder, &program).await;
    wait_until_it_waits(&core, DESKTOP, &desktop).await;
    wait_told(&mut app, DESKTOP, NAME).await;
    app.shot("waiting").await;

    let cores = daemons();
    assert_eq!(cores.len(), 1, "{cores:?}");
    app.quit().await;
    within("Core to end", SHORT, end_of(cores[0])).await;
    let ended = opened.try_wait().expect("look at the open app");
    assert_eq!(ended, None, "the open app ended with Quiver");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    wait_told(&mut app, DESKTOP, NAME).await;
    app.shot("waiting-after-the-restart").await;

    opened.kill().await.expect("close the app");
    wait_switched(&core, DESKTOP).await;
    wait_arrow(&core, NEXT, "the version it was switched to", |arrow| {
        arrow.state == "ready" && arrow.resolved_ref.as_deref() == Some("beta-1.0")
    })
    .await;
    wait_arrow(&core, &desktop, "out of the library", |arrow| {
        !arrow.user_installed
    })
    .await;
    app.gone("arrow.progress").await;
}
