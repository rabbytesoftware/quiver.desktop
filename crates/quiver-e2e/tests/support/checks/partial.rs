use std::fs::DirEntry;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

use crate::support::events::folder_events::FolderEvents;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;

const PARTIAL: &str = "part";

pub async fn wait_kept(
    home: &Home,
    arrow: &str,
    bytes: u64,
) {
    let what = format!("Core to keep {bytes} bytes of {arrow}");
    let downloads = home.quiver().join("downloads");
    within(&what, SHORT, kept(&downloads, arrow, bytes)).await;
}

async fn kept(
    downloads: &Path,
    arrow: &str,
    bytes: u64,
) {
    loop {
        let folders = folders_in(downloads);
        let changes = FolderEvents::of(folders.clone());
        changes.watch_what_is_there();
        if folders_in(downloads) != folders {
            continue;
        }
        if folders.iter().any(|folder| holds(folder, arrow, bytes)) {
            return;
        }
        changes.next().await;
    }
}

fn if_there<T>(read: Result<T>) -> Option<T> {
    match read {
        Ok(found) => Some(found),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => panic!("read Core's downloads: {error}"),
    }
}

fn entries(folder: &Path) -> Vec<DirEntry> {
    let read = if_there(std::fs::read_dir(folder));
    read.into_iter().flatten().filter_map(if_there).collect()
}

fn folders_in(top: &Path) -> Vec<PathBuf> {
    let mut folders = vec![top.to_owned()];
    let mut read = 0;
    while let Some(folder) = folders.get(read) {
        let below = entries(folder).into_iter().map(|entry| entry.path());
        folders.extend(below.filter(|path| path.is_dir()));
        read += 1;
    }
    folders
}

fn holds(
    folder: &Path,
    arrow: &str,
    bytes: u64,
) -> bool {
    let is_of_the_arrow = folder.to_string_lossy().contains(arrow);
    let is_partial = |file: &DirEntry| file.path().extension().is_some_and(|end| end == PARTIAL);
    let mut partial = entries(folder).into_iter().filter(is_partial);
    let has_the_bytes =
        partial.any(|file| if_there(file.metadata()).is_some_and(|partial| partial.len() == bytes));
    is_of_the_arrow && has_the_bytes
}
