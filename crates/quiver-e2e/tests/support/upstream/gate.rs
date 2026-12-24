use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support::events::folder_events::FolderEvents;
use crate::support::events::wait::{within, SHORT};

pub struct Gate {
    pipe: PathBuf,
}

impl Gate {
    pub fn before_the_second_half(
        release: &Path,
        asset: &str,
    ) -> Self {
        Self::at(release.join(format!(".{asset}.gate")))
    }

    pub fn at(pipe: PathBuf) -> Self {
        let made = Command::new("mkfifo").arg(&pipe).status();
        assert!(made.expect("run mkfifo").success(), "make {pipe:?}");
        Self { pipe }
    }

    pub async fn reached(&self) {
        let what = format!("a download to reach {}", self.pipe.display());
        within(&what, SHORT, self.mark_left()).await;
    }

    async fn mark_left(&self) {
        let mark = self.pipe.with_extension("reached");
        let release = mark.parent().expect("the folder of the release");
        let changes = FolderEvents::of(vec![release.to_owned()]);
        changes.watch_what_is_there();
        while std::fs::remove_file(&mark).is_err() {
            changes.next().await;
        }
    }

    pub fn open(&self) -> File {
        let through = OpenOptions::new().read(true).write(true).open(&self.pipe);
        let through = through.expect("open the gate");
        std::fs::remove_file(&self.pipe).expect("take the gate away");
        through
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        if self.pipe.exists() {
            drop(self.open());
        }
    }
}
