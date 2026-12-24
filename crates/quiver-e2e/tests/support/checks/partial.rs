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

fn folders_in(top: &Path) -> Vec<PathBuf> {
    let mut folders = vec![top.to_owned()];
    let mut read = 0;
    while let Some(folder) = folders.get(read) {
        let below = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let below: Vec<PathBuf> = below.map(|entry| entry.path()).collect();
        folders.extend(below.into_iter().filter(|path| path.is_dir()));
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
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut partial =
        files.filter(|file| file.path().extension().is_some_and(|end| end == PARTIAL));
    is_of_the_arrow && partial.any(|file| file.metadata().is_ok_and(|file| file.len() == bytes))
}
