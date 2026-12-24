use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use quiver_platform::links::LinkRule;

use super::pace::Pace;
use super::started_download::StartedDownload;
use crate::services::arrow_windows::embedded::Places;

#[derive(Clone)]
pub(super) struct PageDownloads {
    rule: LinkRule,
    pace: Pace,
    places: Places,
    started: Arc<Mutex<Vec<StartedDownload>>>,
}

impl PageDownloads {
    pub fn of(
        page: &str,
        places: Places,
    ) -> Self {
        Self {
            rule: LinkRule::of_page(page),
            pace: Pace::default(),
            places,
            started: Arc::default(),
        }
    }

    pub fn place(
        &self,
        from: String,
        suggested: &Path,
        now: Instant,
    ) -> Option<PathBuf> {
        if !self.rule.may_save(&from) || !self.pace.allows(now) {
            log::warn!("an arrow's page asked for a download Quiver does not make");
            return None;
        }
        let to = self.free_place(suggested)?;
        self.started().push(StartedDownload {
            from,
            to: to.clone(),
        });
        Some(to)
    }

    pub fn saved(
        &self,
        from: &str,
    ) -> Option<PathBuf> {
        let mut started = self.started();
        let ended = started.iter().position(|download| download.from == from)?;
        let to = started.remove(ended).to;
        to.is_file().then_some(to)
    }

    fn free_place(
        &self,
        suggested: &Path,
    ) -> Option<PathBuf> {
        let name = suggested.file_name().unwrap_or_default().to_string_lossy();
        let mut places = self.places.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(places) = places.as_mut() else {
            log::warn!("there is no folder for downloads");
            return None;
        };
        places
            .next(&name)
            .inspect_err(|error| log::warn!("a download has no place: {error}"))
            .ok()
    }

    fn started(&self) -> MutexGuard<'_, Vec<StartedDownload>> {
        self.started.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(super) fn has_ended(file: Option<PathBuf>) {
    match file {
        Some(file) => announce(&file),
        None => log::warn!("a download of an arrow's page ended without a file"),
    }
}

#[cfg(target_os = "macos")]
fn announce(file: &Path) {
    quiver_platform::macos::announce_finished_download(file);
}

#[cfg(not(target_os = "macos"))]
fn announce(_: &Path) {}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use quiver_platform::downloads::DownloadPlaces;

    use super::*;

    const PAGE: &str = "arrow-app://0123abcd.localhost/";
    const FILE: &str = "blob:arrow-app://0123abcd.localhost/7f";
    const SECOND: Duration = Duration::from_secs(1);

    fn places_in(folder: &Path) -> Places {
        let places = DownloadPlaces::inside(folder.to_owned());
        Arc::new(Mutex::new(Some(places)))
    }

    #[test]
    fn a_page_saves_its_own_file_under_a_free_name_in_downloads() {
        let folder = tempfile::tempdir().unwrap();
        let downloads = PageDownloads::of(PAGE, places_in(folder.path()));
        let now = Instant::now();
        let ask = |from: &str, name: &str, now| {
            let suggested = Path::new("/somewhere/else").join(name);
            downloads.place(from.to_owned(), &suggested, now)
        };

        let place = ask(FILE, "a.txt", now).unwrap();
        assert_eq!(place, folder.path().join("a.txt"));
        assert_eq!(ask(FILE, "b.txt", now), None);
        assert_eq!(ask("https://example.com/c", "c", now + SECOND), None);

        std::fs::write(&place, "text").unwrap();
        assert_eq!(downloads.saved(FILE), Some(place));
        assert_eq!(downloads.saved(FILE), None);
        let next = ask(FILE, "a.txt", now + SECOND);
        assert_eq!(next, Some(folder.path().join("a (1).txt")));
        assert_eq!(downloads.saved(FILE), None);
    }

    #[test]
    fn two_pages_never_get_the_same_place() {
        let folder = tempfile::tempdir().unwrap();
        let places = places_in(folder.path());
        let now = Instant::now();
        let [one, other] = [(); 2].map(|()| {
            PageDownloads::of(PAGE, places.clone()).place(FILE.to_owned(), Path::new("a.txt"), now)
        });
        assert_eq!(one, Some(folder.path().join("a.txt")));
        assert_eq!(other, Some(folder.path().join("a (1).txt")));
    }

    #[test]
    fn without_a_folder_nothing_is_saved() {
        let downloads = PageDownloads::of(PAGE, Places::default());
        let place = downloads.place(FILE.to_owned(), Path::new("a.txt"), Instant::now());
        assert_eq!(place, None);
    }
}
