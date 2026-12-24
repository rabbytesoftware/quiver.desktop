#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::time::SystemTime;

use quiver_app::instance::{claim_folder, Instance, Start};
use quiver_platform::paths::Os;
use quiver_platform::{AppPaths, PathEnv};
use tokio::process::Command;
use tokio::runtime::Handle;

type Files = BTreeMap<PathBuf, (SystemTime, Vec<u8>)>;

struct Person {
    home: tempfile::TempDir,
}

impl Person {
    fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
        }
    }

    fn folder(
        &self,
        name: &str,
    ) -> Option<PathBuf> {
        Some(self.home.path().join(name))
    }

    fn data(&self) -> PathBuf {
        let env = PathEnv {
            os: Os::current(),
            home: self.folder("home"),
            xdg_data_home: self.folder("share"),
            xdg_cache_home: self.folder("cache"),
            appdata: self.folder("roaming"),
            local_appdata: self.folder("local"),
            username: None,
            quiver_home: self.folder("core"),
        };
        AppPaths::from_env(&env).unwrap().data_dir().to_path_buf()
    }

    async fn starts_quiver(&self) -> ExitStatus {
        let mut quiver = Command::new(env!("CARGO_BIN_EXE_quiver"));
        for (name, folder) in [
            ("HOME", "home"),
            ("XDG_DATA_HOME", "share"),
            ("XDG_CACHE_HOME", "cache"),
            ("APPDATA", "roaming"),
            ("LOCALAPPDATA", "local"),
            ("QUIVER_HOME", "core"),
        ] {
            quiver.env(name, self.home.path().join(folder));
        }
        quiver.kill_on_drop(true).status().await.unwrap()
    }
}

fn first(folder: &Path) -> Instance {
    match claim_folder(folder) {
        Start::First(Ok(instance)) => instance,
        other => panic!("nobody else is here: {other:?}"),
    }
}

fn files_under(folder: &Path) -> Files {
    let mut files = Files::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(files_under(&path));
            continue;
        }
        let changed = path.metadata().unwrap().modified().unwrap();
        let content = std::fs::read(&path).unwrap_or_default();
        files.insert(path, (changed, content));
    }
    files
}

#[tokio::test]
async fn a_second_start_calls_the_first_and_ends_without_changing_a_file() {
    let person = Person::new();
    let data = person.data();
    let instance = first(&data);
    let mut calls = instance.calls(&Handle::current());
    std::fs::write(data.join("state.json"), r#"{"sidebar":"wide"}"#).unwrap();
    std::fs::write(data.join("connections.json"), "not even json").unwrap();
    let before = files_under(person.home.path());

    let (ended, ()) = tokio::join!(person.starts_quiver(), async {
        calls.recv().await.unwrap().send(()).unwrap();
    });

    assert!(ended.success());
    assert!(calls.try_recv().is_err());
    assert_eq!(files_under(person.home.path()), before);
}
