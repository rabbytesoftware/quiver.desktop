use super::{daemons, leftovers, sha256};
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::events::wait::{LONG, SHORT};
use crate::support::home::Home;
use crate::support::procs::{alive, daemon_version};
use crate::support::upstream::Upstream;

pub struct Run<'a> {
    pub home: &'a Home,
    pub core: &'a Daemon,
    pub upstream: &'a Upstream,
    pub identity: String,
    pub app_pid: u32,
    pub supervised_pid: u32,
}

impl Run<'_> {
    pub async fn swapped_to(
        &self,
        tag: &str,
    ) {
        let reported = format!("the daemon to report {tag}");
        self.core
            .until(&reported, LONG * 2, || async {
                (daemon_version(self.core).await.as_deref() == Some(tag)).then_some(())
            })
            .await;
        self.core
            .until("the new daemon to answer", LONG, || async {
                self.core.healthy().await.then_some(())
            })
            .await;
        wait_arrow(self.core, &self.identity, &format!("{tag} settled"), |a| {
            a.resolved_ref.as_deref() == Some(tag) && a.available.is_none() && a.state == "ready"
        })
        .await;
        assert_eq!(daemons().len(), 1, "daemons: {:?}", daemons());
        assert_eq!(
            sha256(&self.home.self_binary()),
            sha256(&self.upstream.built_asset(tag))
        );
        self.home
            .until("the previous binary to be removed", SHORT, || async {
                leftovers(self.home).is_empty().then_some(())
            })
            .await;
        assert!(self.home.socket().exists());
        assert!(
            alive(self.app_pid),
            "the app died with the daemon it replaced"
        );
        assert!(alive(self.supervised_pid), "the supervised process died");
    }
}
