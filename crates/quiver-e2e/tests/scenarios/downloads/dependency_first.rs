use serde_json::json;

use crate::support::arrows::wait_arrow;
use crate::support::checks::runs::{run_of, wait_download, wait_ended};
use crate::support::family::Family;
use crate::support::lifecycle::register;
use crate::support::upstream::Upstream;

const ARROW: &str = "github.com/rabbytesoftware/e2e-needs-tool";
const NAME: &str = "E2E Needs Tool";
const TOOL: &str = "github.com/rabbytesoftware/e2e-tool";
const TOOL_REPO: &str = "rabbytesoftware/e2e-tool";
const PAYLOAD: &str = "payload.bin";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_installs_while_what_it_needs_has_a_download_of_its_own() {
    let gate = Upstream::load().hold(TOOL_REPO, "v1", PAYLOAD);
    let mut family = Family::launch("dependency_first").await;
    let arrow = register(&family.core, ARROW).await;
    family.app.click(&format!("sidebar.row.{ARROW}")).await;
    family.wait_page(NAME).await;
    family.app.click("arrow.action.install").await;
    gate.reached().await;
    wait_download(&family.core, TOOL, "loading").await;
    assert!(run_of(&family.core, ARROW).await["active_run"].is_null());
    let installing = json!({"id": "arrow.progress", "label_contains": "Installing"});
    family.app.matching(installing).await;
    family.app.shot("the-arrow-installs").await;
    family.app.click("sidebar.mode.downloads").await;
    let downloading = json!({"id": "downloads.progress", "label_contains": "Downloading"});
    family.app.matching(downloading).await;
    family.app.shot("what-it-needs-downloads").await;

    let _through = gate.open();
    let ended = wait_ended(&family.core, ARROW, "_install").await;
    assert_eq!(ended["outcome"], "success", "{ended}");
    wait_arrow(&family.core, &arrow, "installed", |arrow| {
        arrow.state == "ready"
    })
    .await;
    let tool = wait_arrow(&family.core, TOOL, "installed", |tool| {
        tool.state == "ready"
    });
    let tool = tool.await;
    assert!(!tool.user_installed, "nobody asked for it: {tool:?}");
    family.app.click(&format!("sidebar.row.{ARROW}")).await;
    family.app.gone("arrow.progress").await;
    family.app.gone("arrow.action.install").await;
}
