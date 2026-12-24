use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Gate {
    pipe: PathBuf,
}

impl Gate {
    pub fn before_the_second_half(
        release: &Path,
        asset: &str,
    ) -> Self {
        let pipe = release.join(format!(".{asset}.gate"));
        let made = Command::new("mkfifo").arg(&pipe).status();
        assert!(made.expect("run mkfifo").success(), "make {pipe:?}");
        Self { pipe }
    }

    pub fn open(self) -> File {
        let through = OpenOptions::new().read(true).write(true).open(&self.pipe);
        let through = through.expect("open the gate");
        std::fs::remove_file(&self.pipe).expect("take the gate away");
        through
    }
}
