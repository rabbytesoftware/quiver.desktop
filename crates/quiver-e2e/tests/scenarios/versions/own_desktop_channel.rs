use std::path::{Path, PathBuf};

use crate::support::app::App;
use crate::support::arrows::{library, wait_arrow};
use crate::support::core_update::daemons;
use crate::support::daemon::Daemon;
use crate::support::desktop::native_menu::opened;
use crate::support::desktop::version_menu::{choose_channel, wait_channel, IN_SETTINGS};
use crate::support::desktop::window_manager::close;
use crate::support::env::Env;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, LONG};
use crate::support::home::Home;
use crate::support::procs::pgrep;
use crate::support::screen::until_shown;
use crate::support::upstream::Upstream;
use crate::support::NS_CORE;

const DESKTOP: &str = "github.com/rabbytesoftware/quiver.desktop";
const QUIVER: &str = "Quiver";
const OWN_CORE: &str = "stable";
const OTHER: &str = "beta";
const OTHER_RELEASE: &str = "beta-1.0";
const FIRST_MENU: usize = 1;

fn starting(app: &Path) -> String {
    format!("#!/bin/sh\nexec '{}'\n", app.display())
}

fn installed_in(home: &Home) -> PathBuf {
    home.root.join(".local/share/Quiver/Quiver.AppImage")
}

fn install_quiver(
    env: &Env,
    home: &Home,
) {
    use std::os::unix::fs::PermissionsExt;

    let app = installed_in(home);
    std::fs::create_dir_all(app.parent().expect("a folder")).expect("make the folder of Quiver");
    std::fs::write(&app, starting(&env.app_binary)).expect("write Quiver");
    let may_run = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(&app, may_run).expect("let Quiver run");
}

async fn open_versions(
    app: &mut App,
    arrow: &str,
) {
    app.click(&format!("sidebar.row.{arrow}")).await;
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.version").await;
    app.node(IN_SETTINGS).await;
}

async fn rows_of(
    core: &Daemon,
    arrow: &str,
) -> Vec<String> {
    let kept = library(core).await;
    let own = kept.into_iter().find(|(name, _)| name == arrow);
    own.map(|(_, versions)| versions).unwrap_or_default()
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn quiver_goes_to_another_channel_and_its_next_start_stays_on_it() {
    let env = Env::load("own_desktop_channel");
    let home = Home::fresh(&env, "own_desktop_channel");
    home.show_own_components();
    install_quiver(&env, &home);
    let upstream = Upstream::load();
    let release = starting(&env.app_binary);
    upstream.publish_desktop_release(OTHER_RELEASE, &release);
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    wait_arrow(&core, DESKTOP, "installed", |arrow| arrow.state == "ready").await;

    open_versions(&mut app, DESKTOP).await;
    app.shot("before").await;
    app.click(IN_SETTINGS).await;
    let offered = opened(&mut app, FIRST_MENU).await;
    choose_channel(&mut app, IN_SETTINGS, &offered, OTHER, FIRST_MENU).await;
    app.click("arrow.settings.apply").await;
    let exit = within("the old Quiver to end", LONG, app.proc.wait_exit()).await;
    exit.expect("the end of the old Quiver");

    let switched = format!("{DESKTOP}@{OTHER}");
    wait_arrow(&core, &switched, "installed", |arrow| {
        arrow.user_installed
            && arrow.state == "ready"
            && arrow.resolved_ref.as_deref() == Some(OTHER_RELEASE)
    })
    .await;
    assert_eq!(rows_of(&core, DESKTOP).await, [OTHER]);
    assert_eq!(rows_of(&core, NS_CORE).await, [OWN_CORE]);

    let relaunched = pgrep(&["-x", "quiverdesktop"]);
    assert_eq!(relaunched.len(), 1, "{relaunched:?}");
    let is_open = until_shown(QUIVER, |windows| windows.len() == 1);
    within("the window of the new Quiver", LONG, is_open).await;
    let cores = daemons();
    assert_eq!(cores.len(), 1, "{cores:?}");
    close(QUIVER);
    within("the new Quiver to end", LONG, end_of(relaunched[0])).await;
    within(
        "the Core that was left for it to end",
        LONG,
        end_of(cores[0]),
    )
    .await;
    assert_eq!(daemons(), Vec::<u32>::new());

    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    app.signal("connection.announced:local").await;
    assert_eq!(rows_of(&core, DESKTOP).await, [OTHER]);
    assert_eq!(rows_of(&core, NS_CORE).await, [OWN_CORE]);
    open_versions(&mut app, DESKTOP).await;
    wait_channel(&mut app, IN_SETTINGS, OTHER).await;
    app.shot("after").await;
}
