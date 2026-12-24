//! One wiped home per test, laid out the way the app and quiver.core agree on it.
//!
//! HOME, not QUIVER_HOME, is what moves: the app dials `$HOME/.quiver/quiver.sock` while core resolves its own
//! default under QUIVER_HOME, and they agree only while QUIVER_HOME is left at `$HOME/.quiver`.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::env::{optional, Env};
use super::events::folder_events::FolderEvents;
use super::events::wait::within;
use super::leftovers::end_everything_in;

pub struct Home {
    pub root: PathBuf,
    evidence: Option<PathBuf>,
}

impl Home {
    /// `<QUIVER_E2E_TMP>/<name>`, deleted and recreated: the "clean QUIVER_HOME" every test starts from.
    pub fn fresh(
        env: &Env,
        name: &str,
    ) -> Self {
        let root = env.tmp.join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".quiver")).expect("create the test home");
        let evidence = env.evidence_dir();
        let home = Self { root, evidence };
        // The version check is throttled to one remote call per arrow per hour, which no scenario that publishes
        // a release a minute in can live with.
        if let Some(ttl) = optional("QUIVER_E2E_VERSION_CHECK_TTL") {
            std::fs::write(
                home.quiver().join("config.yaml"),
                format!("config:\n  arrows:\n    version_check_ttl: {ttl}\n"),
            )
            .expect("write config.yaml");
        }
        home
    }

    /// Makes the app list Quiver's own components (quiver.core, quiver.desktop) in its sidebar and grids.
    ///
    /// They are hidden by default and the only switch for it is Settings > Developer, which exists in debug builds
    /// only, while the box runs the release profile (the production address of the daemon). So the preference the
    /// switch would save (`quiver.catalogVisibility` in `<data dir>/state.json`) is written before the app starts.
    pub fn show_own_components(&self) {
        let data = self.root.join(".local/share/com.rabbytesoftware.quiver");
        std::fs::create_dir_all(&data).expect("create the app data dir");
        std::fs::write(
            data.join("state.json"),
            r#"{"quiver.catalogVisibility":"true"}"#,
        )
        .expect("seed the preference");
    }

    pub async fn until<T, F, Fut>(
        &self,
        what: &str,
        limit: Duration,
        check: F,
    ) -> T
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        within(what, limit, self.first(check)).await
    }

    async fn first<T, F, Fut>(
        &self,
        mut check: F,
    ) -> T
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        let quiver = self.quiver();
        let inside = ["logs", "self"].map(|folder| quiver.join(folder));
        let mut folders = vec![self.root.clone(), quiver];
        folders.extend(inside);
        let changes = FolderEvents::of(folders);
        loop {
            changes.watch_what_is_there();
            if let Some(found) = check().await {
                return found;
            }
            changes.next().await;
        }
    }

    pub fn quiver(&self) -> PathBuf {
        self.root.join(".quiver")
    }

    pub fn socket(&self) -> PathBuf {
        self.quiver().join("quiver.sock")
    }

    /// quiver.core's stable self-install path (`paths.self`), where the running binary promotes itself on boot.
    pub fn self_binary(&self) -> PathBuf {
        self.quiver().join("self").join("quiver")
    }

    /// The daemon's own log file, one JSON record per line.
    pub fn daemon_log(&self) -> PathBuf {
        self.quiver().join("logs").join("Quiver.log")
    }

    pub fn stand_in(
        &self,
        program: &str,
        script: &str,
    ) {
        use std::os::unix::fs::PermissionsExt;

        std::fs::create_dir_all(self.programs()).expect("create a folder for stand-ins");
        let path = self.programs().join(program);
        std::fs::write(&path, script).expect("write the stand-in");
        let may_run = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&path, may_run).expect("let the stand-in run");
    }

    fn programs(&self) -> PathBuf {
        self.root.join("stand-ins")
    }

    pub fn env(&self) -> Vec<(String, String)> {
        let path = std::env::var("PATH").unwrap_or_default();
        vec![
            ("HOME".into(), self.root.display().to_string()),
            ("QUIVER_HOME".into(), self.quiver().display().to_string()),
            (
                "PATH".into(),
                format!("{}:{path}", self.programs().display()),
            ),
        ]
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        end_everything_in(&self.root);
        if let Some(evidence) = &self.evidence {
            keep_logs(&self.quiver().join("logs"), &evidence.join("daemon-logs"));
        }
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            eprintln!("{} is still there: {error}", self.root.display());
        }
    }
}

fn keep_logs(
    logs: &Path,
    evidence: &Path,
) {
    std::fs::create_dir_all(evidence).ok();
    for log in std::fs::read_dir(logs).into_iter().flatten().flatten() {
        std::fs::copy(log.path(), evidence.join(log.file_name())).ok();
    }
}

impl AsRef<Path> for Home {
    fn as_ref(&self) -> &Path {
        &self.root
    }
}
