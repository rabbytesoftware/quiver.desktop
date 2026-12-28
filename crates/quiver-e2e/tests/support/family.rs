use std::path::PathBuf;

use serde_json::json;

use super::app::App;
use super::arrows::{arrow, check_now, library, wait_arrow};
use super::daemon::Daemon;
use super::env::{required, Env};
use super::events::wait::LONG;
use super::home::Home;
use super::lifecycle::install;
use super::upstream::Upstream;

pub const PARENT: &str = "github.com/rabbytesoftware/e2e-parent";
pub const THEME: &str = "github.com/rabbytesoftware/e2e-plain-theme";
pub const MAP: &str = "github.com/rabbytesoftware/e2e-small-map";
pub const THEME_NAME: &str = "E2E Plain Theme";
pub const MAP_NAME: &str = "E2E Small Map";

const PARENT_REPO: &str = "rabbytesoftware/e2e-parent";
const PARENT_NAME: &str = "E2E Parent";
const NEXT: &str = "stable-1.1";
const OK: u16 = 200;

pub struct Family {
    pub app: App,
    pub core: Daemon,
    pub home: Home,
}

impl Family {
    pub async fn launch(scenario: &str) -> Self {
        let env = Env::load(scenario);
        let home = Home::fresh(&env, scenario);
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        Self { app, core, home }
    }

    pub async fn install(
        &self,
        arrow: &str,
    ) -> String {
        install(&self.core, arrow).await
    }

    pub async fn is_installed(
        &self,
        identity: &str,
    ) -> bool {
        let (status, row) = arrow(&self.core, identity).await;
        let row = row.unwrap_or_else(|| panic!("{identity} answered {status}"));
        assert_ne!(row.state, "", "{identity} has no state");
        row.state != "absent"
    }

    pub fn is_kept(
        &self,
        parent: &str,
        piece: &str,
    ) -> bool {
        let folder = self.home.quiver().join("namespaces").join(parent);
        folder.join("kept").join(piece).is_file()
    }

    pub async fn wait_gone(
        &self,
        identity: &str,
    ) {
        wait_arrow(&self.core, identity, "uninstalled", |arrow| {
            arrow.state == "absent"
        })
        .await;
    }

    pub async fn wait_left(
        &self,
        arrow: &str,
    ) {
        let what = format!("{arrow} to leave the library");
        let left = || async {
            let kept = library(&self.core).await;
            (!kept.iter().any(|(row, _)| row == arrow)).then_some(())
        };
        self.core.until(&what, LONG, left).await;
    }

    pub async fn find_by_address(
        &mut self,
        address: &str,
        name: &str,
    ) {
        self.app.enter_text("sidebar.search", address).await;
        self.wait_page(name).await;
    }

    pub async fn wait_page(
        &mut self,
        name: &str,
    ) {
        let banner = json!({"id": "arrow.hero.banner", "label_contains": name});
        self.app.matching(banner).await;
    }

    pub async fn wait_parent_page(&mut self) {
        self.wait_page(PARENT_NAME).await;
    }

    pub async fn open_parent(&mut self) {
        self.app.click(&format!("sidebar.row.{PARENT}")).await;
        self.wait_parent_page().await;
    }

    pub fn publish(
        &self,
        manifest: &str,
    ) {
        let arrows = PathBuf::from(required("QUIVER_E2E_ARROWS"));
        let manifest = arrows.join("e2e-parent").join(manifest);
        Upstream::load().publish_manifest(PARENT_REPO, NEXT, &manifest);
    }

    pub async fn offer(
        &self,
        parent: &str,
        manifest: &str,
    ) {
        self.publish(manifest);
        assert_eq!(check_now(&self.core, parent).await, OK);
    }
}
