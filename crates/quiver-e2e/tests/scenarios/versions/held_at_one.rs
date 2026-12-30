use serde_json::json;

use crate::support::arrows::{arrow, check_now};
use crate::support::family::Family;
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-app";
const APP: &str = "github.com/rabbytesoftware/e2e-app";
const APP_NAME: &str = "E2E App";
const HELD: &str = "stable-1.0";
const NEWER: &str = "stable-1.1";
const STATUS: &str = "arrow.settings.status";
const OK: u16 = 200;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_app_held_at_one_version_names_the_newer_one_and_offers_no_update() {
    Upstream::load().publish_repo_tag(REPO, NEWER);
    let mut family = Family::launch("held_at_one").await;
    let held = family.install(&format!("{APP}@{HELD}")).await;
    assert_eq!(check_now(&family.core, &held).await, OK);

    family.app.click(&format!("sidebar.row.{APP}")).await;
    family.wait_page(APP_NAME).await;
    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.version").await;
    let newer = json!({"id": STATUS, "label_contains": NEWER});
    let status = family.app.matching(newer).await;
    assert_eq!(status.label, format!("{NEWER} available"));
    let update = family.app.find("arrow.settings.update").await;
    assert!(update.is_none(), "an update doesn't move a pin");
    family.app.shot("held").await;

    let (_, row) = arrow(&family.core, &held).await;
    let row = row.expect("the app that is held");
    assert_eq!(row.selector_kind.as_deref(), Some("pin"));
    assert_eq!(row.resolved_ref.as_deref(), Some(HELD));
}
