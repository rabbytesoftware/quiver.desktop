use serde_json::json;

use crate::support::arrows::wait_arrow;
use crate::support::checks::queue::wait_job;
use crate::support::core_update::*;
use crate::support::env::required;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, LONG, SHORT};
use crate::support::procs::{alive, daemon_version};
use crate::support::upstream::ReleaseOptions;
use crate::support::NS_CORE;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn update_from_the_arrow_page_swaps_the_daemon_and_the_app_stays_up() {
    let mut s = Setup::start("update_core_page").await;
    let (v1, v2) = (s.tags[0].clone(), s.tags[1].clone());
    open_engine(&mut s.app).await;
    value(&mut s.app, "installed", &v1).await;
    value(&mut s.app, "available", UP_TO_DATE).await;
    s.app.click("settings.core.check").await;
    s.app
        .matching(json!({"id": "settings.core.check", "enabled": true}))
        .await;
    value(&mut s.app, "available", UP_TO_DATE).await;
    assert!(s.app.find("settings.core.update").await.is_none());
    s.app.shot("01-settings-up-to-date").await;

    s.offer(&v2, ReleaseOptions::default()).await;
    s.app.node("settings.core.update").await;
    s.app.shot("02-settings-update-available").await;

    let before = daemons();
    assert_eq!(before.len(), 1);
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    s.app.click("arrow.action.update").await;
    s.run().swapped_to(&v2).await;
    assert_ne!(daemons(), before);
    let served = format!("/rabbytesoftware/quiver.core/releases/download/{v2}");
    assert!(
        s.upstream
            .hits(&format!("{served}/{}", required("QUIVER_E2E_CORE_ASSET")))
            >= 1
    );
    assert!(s.upstream.hits(&format!("{served}/checksums.txt")) >= 1);
    open_engine(&mut s.app).await;
    value(&mut s.app, "installed", &v2).await;
    s.app.click("settings.core.check").await;
    value(&mut s.app, "available", UP_TO_DATE).await;
    s.app.shot("05-settings-after-swap").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn update_from_settings_swaps_the_daemon_and_settings_shows_the_new_version() {
    let mut s = Setup::start("update_core_settings").await;
    let v2 = s.tags[1].clone();
    s.offer(&v2, ReleaseOptions::default()).await;
    s.app.click("settings.core.update").await;
    s.app.shot("06-settings-updating").await;
    s.run().swapped_to(&v2).await;
    value(&mut s.app, "installed", &v2).await;
    s.app.gone("settings.core.update").await;
    s.app
        .matching(
            serde_json::json!({"id": "sidebar.build", "state_contains": v2.replacen('-', " ", 1)}),
        )
        .await;
    s.app.shot("07-settings-after-swap").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_update_that_went_well_leaves_a_job_that_is_done() {
    let mut s = Setup::start("update_core_job").await;
    let v2 = s.tags[1].clone();
    s.offer(&v2, ReleaseOptions::default()).await;
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    s.app.click("arrow.action.update").await;
    s.run().swapped_to(&v2).await;
    let job = wait_job(&s.core, NS_CORE, "over", |job| {
        !job["finished_at"].is_null()
    })
    .await;
    assert_eq!(job["stage"], "done", "{job}");
    assert_eq!(job["target_ref"], v2, "{job}");
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_second_update_can_be_offered_after_the_first_swap() {
    let mut s = Setup::start("update_core_twice").await;
    let (v2, v3) = (s.tags[1].clone(), s.tags[2].clone());
    s.offer(&v2, ReleaseOptions::default()).await;
    s.app.click("settings.core.update").await;
    s.run().swapped_to(&v2).await;
    s.offer(&v3, ReleaseOptions::default()).await;
    s.app.click("settings.core.update").await;
    s.run().swapped_to(&v3).await;
    value(&mut s.app, "installed", &v3).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_release_whose_checksum_does_not_match_is_refused_and_nothing_changes() {
    let mut s = Setup::start("update_core_checksum").await;
    let (v1, v2) = (s.tags[0].clone(), s.tags[1].clone());
    let (before, binary) = (daemons(), sha256(&s.home.self_binary()));
    let options = ReleaseOptions {
        binary_of: Some(&v1),
        wrong_checksum: true,
        ..Default::default()
    };
    s.offer(&v2, options).await;
    s.app.click("settings.core.update").await;
    let (core, identity) = (s.core.clone(), s.identity.clone());
    let refused = wait_job(&core, NS_CORE, "refused", |job| job["stage"] == "failed").await;
    assert_eq!(refused["failure"]["code"], "checksum_mismatch", "{refused}");
    let reason = refused["failure"]["message"].as_str().unwrap_or_default();
    assert!(!reason.is_empty(), "Core gave no reason: {refused}");
    wait_arrow(&core, &identity, "outdated again", |a| {
        a.state == "outdated"
    })
    .await;
    assert_eq!(daemon_version(&core).await.as_deref(), Some(v1.as_str()));
    assert_eq!(daemons(), before);
    assert_eq!(sha256(&s.home.self_binary()), binary);
    assert!(leftovers(&s.home).is_empty());
    assert!(alive(s.supervised_pid));
    let told = json!({"id": "settings.core.actions.description", "label_contains": reason});
    s.app.matching(told).await;
    s.app.shot("08-settings-wrong-checksum").await;
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    let told = json!({"id": "arrow.notice", "label_contains": reason});
    s.app.matching(told).await;
    s.app.shot("09-arrow-page-wrong-checksum").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_build_that_never_becomes_healthy_is_rolled_back() {
    let mut s = Setup::start("update_core_rollback").await;
    let (v1, v2) = (s.tags[0].clone(), s.tags[1].clone());
    let options = ReleaseOptions {
        binary_of: Some(&v1),
        unhealthy: true,
        ..Default::default()
    };
    s.offer(&v2, options).await;
    s.app.click("settings.core.update").await;
    let log = s.home.quiver().join("logs").join("self-update.log");
    s.home
        .until("the swap to give up on the new build", LONG * 2, || async {
            std::fs::read_to_string(&log)
                .ok()
                .filter(|l| l.contains("rolling back"))
                .map(|_| ())
        })
        .await;
    let core = s.core.clone();
    core.until("the daemon back on the old build", LONG, || async {
        (daemon_version(&core).await.as_deref() == Some(v1.as_str())).then_some(())
    })
    .await;
    let job = wait_job(&core, NS_CORE, "over", |job| !job["finished_at"].is_null()).await;
    wait_arrow(&core, &s.identity, "outdated on the old version", |a| {
        a.state == "outdated"
            && a.resolved_ref.as_deref() == Some(v1.as_str())
            && a.available.as_ref().is_some_and(|r| r.name == v2)
    })
    .await;
    assert_eq!(
        sha256(&s.home.self_binary()),
        sha256(&s.upstream.built_asset(&v1))
    );
    s.home
        .until("the aside binary to be gone", SHORT, || async {
            leftovers(&s.home).is_empty().then_some(())
        })
        .await;
    assert_eq!(daemons().len(), 1);
    assert!(alive(s.supervised_pid) && alive(s.app_pid));
    open_engine(&mut s.app).await;
    value(&mut s.app, "installed", &v1).await;
    s.app.click("settings.core.check").await;
    value(&mut s.app, "available", &v2).await;
    s.app
        .matching(json!({"id": "settings.core.update", "enabled": true}))
        .await;
    s.app.shot("10-settings-after-rollback").await;
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    s.app
        .matching(json!({"id": "arrow.action.update", "enabled": true}))
        .await;
    s.app.shot("11-offered-again").await;
    assert_eq!(job["stage"], "failed", "{job}");
    assert_eq!(job["failure"]["code"], "interrupted", "{job}");
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn closing_the_window_stops_the_daemon_and_leaves_no_quiver_process() {
    let s = Setup::start("update_core_quit").await;
    let current = daemons();
    assert_eq!(current.len(), 1);
    s.app.quit().await;
    within("the daemon to stop with the app", LONG, end_of(current[0])).await;
    assert_eq!(daemons(), Vec::<u32>::new());
    assert!(daemon_version(&s.core).await.is_none());
}
