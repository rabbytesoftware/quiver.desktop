use super::{open_engine, value, Run};
use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install};
use crate::support::procs::daemon_version;
use crate::support::upstream::{ReleaseOptions, Upstream};
use crate::support::NS_CORE;

pub struct Setup {
    pub app: App,
    pub core: Daemon,
    pub home: Home,
    pub upstream: Upstream,
    pub tags: Vec<String>,
    pub identity: String,
    pub app_pid: u32,
    pub supervised_pid: u32,
}

impl Setup {
    pub async fn start(name: &str) -> Self {
        let env = Env::load("update_core");
        let home = Home::fresh(&env, name);
        home.show_own_components();
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        let tags = Upstream::core_tags();
        let identity = wait_arrow(&core, NS_CORE, "a settled quiver.core", |a| {
            a.state == "ready" || a.state == "outdated"
        })
        .await
        .namespace;
        assert_eq!(
            daemon_version(&core).await.as_deref(),
            Some(tags[0].as_str())
        );
        let supervised = install(&core, &required("QUIVER_E2E_FIXTURE_NS")).await;
        execute(&core, &supervised).await;
        let running = wait_arrow(&core, &supervised, "running", |a| {
            a.state == "running" && a.active_run.as_ref().and_then(|r| r.pid).unwrap_or(0) > 0
        })
        .await;
        let app_pid = app.proc.pid().expect("app pid");
        Self {
            app,
            core,
            home,
            upstream: Upstream::load(),
            tags,
            identity,
            app_pid,
            supervised_pid: running.active_run.and_then(|r| r.pid).expect("pid"),
        }
    }

    pub fn run(&self) -> Run<'_> {
        Run {
            home: &self.home,
            core: &self.core,
            upstream: &self.upstream,
            identity: self.identity.clone(),
            app_pid: self.app_pid,
            supervised_pid: self.supervised_pid,
        }
    }

    pub async fn offer(
        &mut self,
        tag: &str,
        options: ReleaseOptions<'_>,
    ) {
        self.upstream.publish_core_release_with(tag, options);
        open_engine(&mut self.app).await;
        self.app.click("settings.core.check").await;
        value(&mut self.app, "available", tag).await;
    }
}
