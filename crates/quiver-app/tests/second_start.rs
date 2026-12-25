use std::collections::BTreeMap;
use std::error::Error;
use std::future::pending;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::time::SystemTime;

use quiver_app::instance::{claim_folder, Instance, Start};
#[cfg(unix)]
use quiver_platform::instance::doorbell_address;
use quiver_platform::paths::Os;
use quiver_platform::{AppPaths, PathEnv};
use tokio::process::Command;
use tokio::runtime::Handle;

type Files = BTreeMap<PathBuf, (SystemTime, Vec<u8>)>;

struct Person {
    home: tempfile::TempDir,
}

impl Person {
    fn new() -> io::Result<Self> {
        let home = tempfile::tempdir()?;
        #[cfg(unix)]
        make_private(home.path())?;
        Ok(Self { home })
    }

    fn folder(
        &self,
        name: &str,
    ) -> Option<PathBuf> {
        Some(self.home.path().join(name))
    }

    fn data(&self) -> quiver_platform::Result<PathBuf> {
        let env = PathEnv {
            os: Os::current(),
            home: self.folder("home"),
            xdg_data_home: self.folder("share"),
            xdg_cache_home: self.folder("cache"),
            xdg_state_home: self.folder("state"),
            appdata: self.folder("roaming"),
            local_appdata: self.folder("local"),
            username: None,
            quiver_home: self.folder("core"),
        };
        AppPaths::from_env(&env).map(|paths| paths.data_dir().to_path_buf())
    }

    async fn starts_quiver(&self) -> io::Result<ExitStatus> {
        let mut quiver = Command::new(env!("CARGO_BIN_EXE_quiver"));
        for (name, folder) in [
            ("HOME", "home"),
            ("XDG_DATA_HOME", "share"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_STATE_HOME", "state"),
            ("APPDATA", "roaming"),
            ("LOCALAPPDATA", "local"),
            ("QUIVER_HOME", "core"),
        ] {
            quiver.env(name, self.home.path().join(folder));
        }
        quiver.kill_on_drop(true).status().await
    }
}

#[cfg(unix)]
fn make_private(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
}

fn first(folder: &Path) -> Instance {
    match claim_folder(folder).start {
        Start::First(Ok(instance)) => instance,
        other => panic!("nobody else is here: {other:?}"),
    }
}

fn files_under(folder: &Path) -> io::Result<Files> {
    let mut files = Files::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(files_under(&path)?);
            continue;
        }
        let changed = path.metadata()?.modified()?;
        let content = std::fs::read(&path).unwrap_or_default();
        files.insert(path, (changed, content));
    }
    Ok(files)
}

#[tokio::test]
async fn a_second_start_calls_the_first_and_ends_without_changing_a_file(
) -> Result<(), Box<dyn Error>> {
    let person = Person::new()?;
    std::env::set_var("XDG_RUNTIME_DIR", person.home.path());
    let data = person.data()?;
    let instance = first(&data);
    let mut calls = instance.calls(&Handle::current());
    std::fs::write(data.join("state.json"), r#"{"sidebar":"wide"}"#)?;
    std::fs::write(data.join("connections.json"), "not even json")?;
    let before = files_under(person.home.path())?;

    let mut answered = None;
    let ended = tokio::select! {
        ended = person.starts_quiver() => ended,
        never = async {
            answered = calls.recv().await.map(|call| call.send(()));
            pending().await
        } => never,
    };

    assert!(ended?.success());
    assert_eq!(answered, Some(Ok(())));
    assert!(calls.try_recv().is_err());
    assert_eq!(files_under(person.home.path())?, before);
    #[cfg(unix)]
    assert!(doorbell_address(&data)?.starts_with(person.home.path()));
    Ok(())
}
