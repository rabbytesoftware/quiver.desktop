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
    pub fn fresh(
        env: &Env,
        name: &str,
    ) -> Self {
        let root = env.tmp.join(name);
        assert!(!root.exists(), "{} is left of another run", root.display());
        std::fs::create_dir_all(root.join(".quiver")).expect("create the test home");
        let evidence = env.evidence_dir();
        let home = Self { root, evidence };
        if let Some(ttl) = optional("QUIVER_E2E_VERSION_CHECK_TTL") {
            std::fs::write(
                home.quiver().join("config.yaml"),
                format!("config:\n  arrows:\n    version_check_ttl: {ttl}\n"),
            )
            .expect("write config.yaml");
        }
        home.prefer(r#"{"quiver.firstLaunchSeen":"true"}"#);
        home
    }

    pub fn show_own_components(&self) {
        self.prefer(r#"{"quiver.firstLaunchSeen":"true","quiver.catalogVisibility":"true"}"#);
    }

    fn prefer(
        &self,
        preferences: &str,
    ) {
        let data = self.root.join(".local/share/com.rabbytesoftware.quiver");
        std::fs::create_dir_all(&data).expect("create the app data dir");
        std::fs::write(data.join("state.json"), preferences).expect("seed the preferences");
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

    pub fn self_binary(&self) -> PathBuf {
        self.quiver().join("self").join("quiver")
    }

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

    fn keep_what_core_logged(&self) -> std::io::Result<()> {
        let logs = self.quiver().join("logs");
        match &self.evidence {
            Some(evidence) if logs.is_dir() => keep_logs(&logs, &evidence.join("daemon-logs")),
            _ => Ok(()),
        }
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
        if let Err(error) = self.keep_what_core_logged() {
            eprintln!("the logs of Core are lost: {error}");
        }
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            eprintln!("{} is still there: {error}", self.root.display());
        }
    }
}

fn keep_logs(
    logs: &Path,
    evidence: &Path,
) -> std::io::Result<()> {
    std::fs::create_dir_all(evidence)?;
    for log in std::fs::read_dir(logs)? {
        let log = log?;
        std::fs::copy(log.path(), evidence.join(log.file_name()))?;
    }
    Ok(())
}

impl AsRef<Path> for Home {
    fn as_ref(&self) -> &Path {
        &self.root
    }
}
