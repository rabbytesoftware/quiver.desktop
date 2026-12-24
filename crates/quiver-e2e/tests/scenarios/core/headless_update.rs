use std::process::Command;

use crate::support::arrows::{check_now, library, runtime, wait_arrow, ArrowDetail};
use crate::support::core_update::{daemons, leftovers, sha256};
use crate::support::env::Env;
use crate::support::events::wait::SHORT;
use crate::support::headless_core::HeadlessCore;
use crate::support::home::Home;
use crate::support::procs::daemon_version;
use crate::support::upstream::Upstream;
use crate::support::NS_CORE;

const STABLE: &str = "stable";

fn runs(
    arrow: &ArrowDetail,
    release: &str,
) -> bool {
    arrow.state == "ready" && arrow.resolved_ref.as_deref() == Some(release)
}

fn version_of_the_installed(home: &Home) -> String {
    let said = Command::new(home.self_binary())
        .arg("version")
        .envs(home.env())
        .output()
        .expect("run the installed Core");
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    let own = said.lines().find_map(|line| line.strip_prefix("client "));
    own.expect("its own version").trim().to_owned()
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_core_without_an_app_lists_itself_and_updates_itself() {
    let env = Env::load("headless_update");
    let upstream = Upstream::load();
    let tags = Upstream::core_tags();
    let (old, new) = (&tags[0], &tags[1]);
    let binary = upstream.built_asset(old);
    let mut core = HeadlessCore::on_its_socket(&env, "headless_update", &binary).await;
    let before = daemons();
    assert_eq!(before.len(), 1, "{before:?}");

    let identity = format!("{NS_CORE}@{STABLE}");
    let own = wait_arrow(&core.api, &identity, "in its own list", |arrow| {
        arrow.user_installed && runs(arrow, old)
    })
    .await;
    assert_eq!(own.selector_kind.as_deref(), Some("channel"));
    assert!(own.available.is_none(), "{own:?}");

    upstream.publish_core_release(new);
    assert_eq!(check_now(&core.api, &identity).await, 200);
    let behind = wait_arrow(&core.api, &identity, "behind", |arrow| {
        arrow
            .available
            .as_ref()
            .is_some_and(|ahead| ahead.name == *new)
    })
    .await;
    assert_eq!(behind.resolved_ref.as_ref(), Some(old));

    assert_eq!(runtime(&core.api, &identity, "update").await, 202);
    core.ended().await;
    let after = wait_arrow(&core.api, &identity, "the new release", |arrow| {
        runs(arrow, new) && arrow.available.is_none()
    })
    .await;
    assert!(after.user_installed, "{after:?}");
    assert_eq!(daemon_version(&core.api).await.as_ref(), Some(new));
    assert_eq!(daemons().len(), 1, "{:?}", daemons());
    assert_eq!(version_of_the_installed(&core.home), *new);
    let installed = sha256(&core.home.self_binary());
    assert_eq!(installed, sha256(&upstream.built_asset(new)));
    core.home
        .until("the old binary to go", SHORT, || async {
            leftovers(&core.home).is_empty().then_some(())
        })
        .await;
    let rows = library(&core.api).await;
    assert_eq!(rows, [(NS_CORE.to_owned(), vec![STABLE.to_owned()])]);
}
