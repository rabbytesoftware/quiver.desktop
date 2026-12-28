use crate::support::arrows::wait_arrow;
use crate::support::checks::queue::jobs;
use crate::support::desktop::native_alert::{close, shown};
use crate::support::family::{Family, MAP, MAP_NAME, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::runtime_of;

const BEFORE: &str = "stable-1.0";
const NOT_UPDATED: &str = "Couldn't update E2E Parent";
const OK: &str = "OK";

async fn update_that_strands(
    scenario: &str,
    manifest: &str,
    extension: &str,
    name: &str,
) {
    let mut family = Family::launch(scenario).await;
    let parent = family.install(PARENT).await;
    let extension = family.install(extension).await;
    family.offer(&parent, manifest).await;
    family.open_parent().await;
    family.app.click("arrow.action.update").await;
    let reason = format!("{name} would no longer fit.");
    shown(&mut family.app, &[NOT_UPDATED, &reason, OK]).await;
    family.app.shot("refused").await;
    let kept = wait_arrow(&family.core, &parent, "as it was", |arrow| {
        arrow.state == "outdated"
    });
    assert_eq!(kept.await.resolved_ref.as_deref(), Some(BEFORE));
    assert!(family.is_installed(&extension).await, "{name} is gone");
    let jobs = jobs(&family.core).await;
    let begun = jobs.iter().find(|job| job["verb"] == "update");
    assert_eq!(begun, None, "the update began");
    let last = runtime_of(&family.core, &parent).await["last_return"].clone();
    assert_eq!(last["method"], "_install", "a step of it ran: {last}");
    close(&mut family.app).await;
    family.app.gone("arrow.notice").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_update_that_drops_a_type_names_the_extension_before_it_begins() {
    let scenario = "parent_update_drops";
    update_that_strands(scenario, "ARROW.without-maps.md", MAP, MAP_NAME).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_update_an_extension_does_not_fit_names_it_before_it_begins() {
    let scenario = "parent_update_unfit";
    update_that_strands(scenario, "ARROW.other-themes.md", THEME, THEME_NAME).await;
}
