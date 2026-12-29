use crate::support::arrows::{runtime, wait_arrow};
use crate::support::family::{Family, MAP, PARENT, THEME};

const NEXT: &str = "stable-1.1";
const ACCEPTED: u16 = 202;

async fn update_that_strands(
    scenario: &str,
    manifest: &str,
    extension: &str,
) {
    let mut family = Family::launch(scenario).await;
    let parent = family.install(PARENT).await;
    let identity = family.install(extension).await;
    family.offer(&parent, manifest).await;
    family.open_parent().await;
    family.app.click("arrow.action.update").await;
    wait_arrow(&family.core, &parent, "updated", |arrow| {
        arrow.state == "ready" && arrow.resolved_ref.as_deref() == Some(NEXT)
    })
    .await;
    family.app.gone("arrow.action.update").await;
    family.app.gone("arrow.notice").await;
    let row = format!("sidebar.row.{extension}");
    family.app.node(&row).await;
    assert!(family.is_installed(&identity).await, "{extension} is gone");
    family.app.shot("updated").await;

    let asked = runtime(&family.core, &identity, "uninstall").await;
    assert_eq!(asked, ACCEPTED, "it can't be uninstalled");
    family.wait_gone(&identity).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_stays_when_an_update_drops_its_type() {
    update_that_strands("parent_update_drops", "ARROW.without-maps.md", MAP).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_stays_when_it_does_not_fit_the_update_of_its_parent() {
    update_that_strands("parent_update_unfit", "ARROW.other-themes.md", THEME).await;
}
