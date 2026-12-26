use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::support::events::folder_events::FolderEvents;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;

const OWNER: &str = "github.com/rabbytesoftware";
const NAME: &str = "e2e-app";
const ENTRY: &str = "e2e-app.desktop";
const OPENS: &str = "Exec=";
const FILES_TO_OPEN: &str = "%U";

pub struct PlacedApp {
    entries: PathBuf,
    commands: PathBuf,
    folders: PathBuf,
}

impl PlacedApp {
    pub fn of(home: &Home) -> Self {
        Self {
            entries: home.root.join(".local/share/applications"),
            commands: home.quiver().join("bin"),
            folders: home.quiver().join("namespaces").join(OWNER),
        }
    }

    pub async fn wait_in(
        &self,
        folder: &Path,
    ) {
        let what = format!(
            "the entry and the command to lead into {}",
            folder.display()
        );
        self.until(&what, || self.leads_into(folder)).await;
    }

    pub async fn wait_gone(&self) {
        let is_gone = || self.entry().is_none() && !self.command().is_symlink();
        self.until("the entry and the command to be gone", is_gone)
            .await;
    }

    pub async fn wait_no_folder(&self) {
        let what = format!("no folder of {NAME} in {}", self.folders.display());
        self.until(&what, || !self.has_a_folder()).await;
    }

    pub async fn assert_opens(
        &self,
        release: &str,
    ) {
        let entry = self.opened_by_the_entry().expect("a desktop entry");
        assert_eq!(first_words(&entry).await, release, "{entry} opens another");
        let command = self.command().display().to_string();
        assert_eq!(first_words(&command).await, release, "the command");
    }

    async fn until(
        &self,
        what: &str,
        holds: impl Fn() -> bool,
    ) {
        within(what, SHORT, self.first_time(holds)).await;
    }

    async fn first_time(
        &self,
        holds: impl Fn() -> bool,
    ) {
        let folders = [&self.entries, &self.commands, &self.folders];
        let changes = FolderEvents::of(folders.map(PathBuf::clone).to_vec());
        loop {
            changes.watch_what_is_there();
            if holds() {
                return;
            }
            changes.next().await;
        }
    }

    fn leads_into(
        &self,
        folder: &Path,
    ) -> bool {
        let command = std::fs::read_link(self.command());
        let entry = self.opened_by_the_entry().unwrap_or_default();
        command.is_ok_and(|target| target.starts_with(folder))
            && entry.contains(&format!("{}/", folder.display()))
    }

    fn has_a_folder(&self) -> bool {
        let folders = match std::fs::read_dir(&self.folders) {
            Err(error) if error.kind() == ErrorKind::NotFound => return false,
            folders => folders.expect("the folders of the arrows"),
        };
        let mut names = folders.flatten().map(|folder| folder.file_name());
        names.any(|name| name.to_string_lossy().starts_with(NAME))
    }

    fn command(&self) -> PathBuf {
        self.commands.join(NAME)
    }

    fn entry(&self) -> Option<PathBuf> {
        let entries = std::fs::read_dir(&self.entries).ok()?;
        let mut paths = entries.flatten().map(|entry| entry.path());
        paths.find(|path| path.to_string_lossy().ends_with(ENTRY))
    }

    fn opened_by_the_entry(&self) -> Option<String> {
        let entry = std::fs::read_to_string(self.entry()?).ok()?;
        let line = entry.lines().find_map(|line| line.strip_prefix(OPENS))?;
        Some(line.replace(FILES_TO_OPEN, ""))
    }
}

async fn first_words(line: &str) -> String {
    let mut opened = Command::new("sh")
        .args(["-c", &format!("exec {line}")])
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("open the app");
    let printed = BufReader::new(opened.stdout.take().expect("what it prints"));
    let mut lines = printed.lines();
    let first = within("the app to say its release", SHORT, lines.next_line()).await;
    opened.kill().await.expect("close the app");
    first.expect("a line").unwrap_or_default()
}
