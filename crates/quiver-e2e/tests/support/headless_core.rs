use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};

use super::daemon::Daemon;
use super::env::Env;
use super::events::wait::{within, LONG};
use super::home::Home;

pub struct HeadlessCore {
    process: Child,
    pub api: Daemon,
    pub home: Home,
}

impl HeadlessCore {
    pub async fn on_its_socket(
        env: &Env,
        name: &str,
        binary: &Path,
    ) -> Self {
        let home = Home::fresh(env, name);
        let api = Daemon::unix(home.socket());
        Self::start(home, api, binary, &["daemon"]).await
    }

    pub async fn on_a_port(
        env: &Env,
        name: &str,
        binary: &Path,
        port: u16,
    ) -> Self {
        let home = Home::fresh(env, name);
        let host = format!("tcp://127.0.0.1:{port}");
        Self::start(
            home,
            Daemon::tcp(port),
            binary,
            &["daemon", "--host", &host],
        )
        .await
    }

    async fn start(
        home: Home,
        api: Daemon,
        binary: &Path,
        arguments: &[&str],
    ) -> Self {
        let log = File::create(log_in(&home)).expect("a log for Core");
        let process = Command::new(binary)
            .args(arguments)
            .envs(home.env())
            .stdout(Stdio::from(log.try_clone().expect("the log once more")))
            .stderr(Stdio::from(log))
            .kill_on_drop(true)
            .spawn()
            .expect("start Core");
        home.until("Core to answer", LONG, || async {
            api.healthy().await.then_some(())
        })
        .await;
        Self { process, api, home }
    }

    pub async fn ended(&mut self) {
        let end = within("Core to end", LONG, self.process.wait()).await;
        assert!(end.expect("its end").success(), "{}", self.printed());
    }

    pub fn printed(&self) -> String {
        std::fs::read_to_string(log_in(&self.home)).expect("the log of Core")
    }
}

fn log_in(home: &Home) -> PathBuf {
    home.root.join("daemon.out")
}
