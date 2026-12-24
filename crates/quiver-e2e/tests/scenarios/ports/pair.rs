use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::install;

pub const CLIENT: &str = "github.com/rabbytesoftware/e2e-needs-service";
pub const SERVICE: &str = "github.com/rabbytesoftware/e2e-service";

pub struct Pair {
    _home: Home,
    pub app: App,
    pub core: Daemon,
    pub client: String,
    pub service: String,
}

impl Pair {
    pub async fn installed(name: &str) -> Option<Self> {
        let env = Env::load(name)?;
        let home = Home::fresh(&env, name);
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        let client = install(&core, CLIENT).await;
        let service = wait_arrow(&core, SERVICE, "installed with it", |arrow| {
            arrow.state == "ready"
        })
        .await
        .namespace;
        app.click(&format!("sidebar.row.{CLIENT}")).await;
        Some(Self {
            _home: home,
            app,
            core,
            client,
            service,
        })
    }

    pub async fn stop_client(&mut self) {
        self.app.click("arrow.action.stop").await;
        wait_arrow(&self.core, &self.client, "stopped", |arrow| {
            arrow.state == "ready"
        })
        .await;
    }
}
