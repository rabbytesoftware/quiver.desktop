use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use quiver_arrow_host::WindowToHost;
use quiver_platform::downloads::{DownloadPlace, DownloadPlaces};
use quiver_platform::links::LinkRule;
use tokio::sync::mpsc::UnboundedSender;

use super::ended_download::EndedDownload;
use super::ends::Ends;
use super::started_download::StartedDownload;
use super::suggested_name::SuggestedName;
use super::turn::Turn;
use super::under_way::UnderWay;
use crate::services::arrow_windows::embedded::page::pace::Pace;
use crate::services::arrow_windows::embedded::page::PageWork;
use crate::services::arrow_windows::embedded::Places;

#[derive(Clone)]
pub(in crate::services::arrow_windows::embedded) struct PageDownloads {
    rule: LinkRule,
    pace: Pace,
    places: Places,
    under_way: Arc<Mutex<UnderWay>>,
    events: UnboundedSender<WindowToHost>,
}

impl PageDownloads {
    pub(in super::super) fn of(work: &PageWork) -> Self {
        Self {
            rule: LinkRule::of_page(&work.url),
            pace: Pace::default(),
            places: work.places.clone(),
            under_way: Arc::default(),
            events: work.events.clone(),
        }
    }

    pub fn begin(
        &self,
        from: String,
        suggested: &SuggestedName,
        now: Instant,
    ) -> Option<PathBuf> {
        if self.under_way().is_over() {
            return None;
        }
        if !self.rule.may_save(&from) {
            log::warn!("an arrow's page asked for a download Quiver does not make");
            return None;
        }
        let name = self.name_the_page_gave(suggested);
        let turn = Turn {
            from: from.clone(),
            name: DownloadPlaces::file_name(&name),
        };
        if !self.pace.allows(now) {
            self.came_too_soon(turn);
            return None;
        }
        self.under_way().give_a_turn_to(turn);
        match self.with_places(|places| places.promise(&name)) {
            Ok(place) => {
                let written = place.written.clone();
                self.under_way().begin(StartedDownload { from, place });
                Some(written)
            }
            Err(error) => {
                self.under_way().refuse(&from);
                self.has_failed(Some(DownloadPlaces::file_name(&name)), &error);
                None
            }
        }
    }

    pub fn has_ended(
        &self,
        ended: &EndedDownload,
    ) {
        let ends = self.under_way().end(ended);
        if let Some(place) = &ends.whole {
            self.keep(place);
        }
        self.let_go(&ends);
    }

    pub(in super::super) fn close(&self) {
        self.under_way().close();
    }

    #[cfg(any(test, windows))]
    pub fn was_given_up(
        &self,
        written: &Path,
    ) {
        let place = self.under_way().take_file(written);
        if let Some(place) = place {
            self.discard(&place);
        }
    }

    pub(super) fn cut_off(&self) {
        let left = self.under_way().take_what_is_left();
        self.let_go(&left);
    }

    pub(super) fn is_gone(&self) {
        self.events.send(WindowToHost::Gone).ok();
    }

    fn let_go(
        &self,
        ends: &Ends,
    ) {
        for place in &ends.discarded {
            self.discard(place);
        }
        for place in &ends.told {
            self.has_failed(Some(name_of(place)), &ErrorKind::Interrupted.into());
        }
        for _ in 0..ends.unnamed {
            self.has_failed(None, &ErrorKind::Interrupted.into());
        }
    }

    fn name_the_page_gave(
        &self,
        suggested: &SuggestedName,
    ) -> String {
        match suggested {
            #[cfg(any(test, target_os = "linux"))]
            SuggestedName::AsThePageGaveIt(name) => name.clone(),
            #[cfg(any(test, not(target_os = "linux")))]
            SuggestedName::FreeInItsFolder(file) => without_the_number(file, |name| {
                file.with_file_name(name).exists() || self.under_way().has_a_file_named(name)
            }),
        }
    }

    fn came_too_soon(
        &self,
        turn: Turn,
    ) {
        self.under_way().refuse(&turn.from);
        if self.under_way().repeats_the_last(&turn) {
            log::warn!("an arrow's page asked for the same file again at once");
            return;
        }
        let error = io::Error::other("another one began less than a second before");
        self.has_failed(Some(turn.name), &error);
    }

    fn keep(
        &self,
        place: &DownloadPlace,
    ) {
        match self.with_places(|places| places.keep(place)) {
            Ok(file) => announce(&file),
            Err(error) => {
                self.discard(place);
                self.has_failed(Some(name_of(place)), &error);
            }
        }
    }

    fn discard(
        &self,
        place: &DownloadPlace,
    ) {
        if let Err(error) = self.with_places(|places| places.discard(place)) {
            log::warn!("a download that ended early left something behind: {error}");
        }
    }

    fn has_failed(
        &self,
        name: Option<String>,
        error: &io::Error,
    ) {
        log::warn!("a download of an arrow's page failed: {error}");
        self.events.send(WindowToHost::NotSaved { name }).ok();
    }

    fn with_places<Answer>(
        &self,
        act: impl FnOnce(&mut DownloadPlaces) -> io::Result<Answer>,
    ) -> io::Result<Answer> {
        let mut places = self.places.lock().unwrap_or_else(PoisonError::into_inner);
        let places = places
            .as_mut()
            .ok_or_else(|| io::Error::other("there is no folder for downloads"))?;
        act(places)
    }

    fn under_way(&self) -> MutexGuard<'_, UnderWay> {
        self.under_way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(any(test, not(target_os = "linux")))]
fn without_the_number(
    suggested: &Path,
    is_taken: impl Fn(&str) -> bool,
) -> String {
    let name = suggested.file_name().unwrap_or_default().to_string_lossy();
    let dots = name.match_indices('.').map(|(dot, _)| dot);
    dots.chain([name.len()])
        .find_map(|end_of_stem| unnumbered(name.split_at(end_of_stem), &is_taken))
        .unwrap_or_else(|| name.to_string())
}

#[cfg(any(test, not(target_os = "linux")))]
fn unnumbered(
    (stem, ending): (&str, &str),
    is_taken: impl Fn(&str) -> bool,
) -> Option<String> {
    let (asked, number) = numbered(stem)?;
    let without = format!("{asked}{ending}");
    let was_numbered = is_taken(&without)
        && (1..number).all(|lower| is_taken(&format!("{asked} ({lower}){ending}")));
    was_numbered.then_some(without)
}

#[cfg(any(test, not(target_os = "linux")))]
fn numbered(stem: &str) -> Option<(&str, u32)> {
    let (asked, number) = stem.strip_suffix(')')?.rsplit_once(" (")?;
    let is_written_as_wry_does = number.starts_with(|digit| ('1'..='9').contains(&digit));
    if !is_written_as_wry_does {
        return None;
    }
    Some((asked, number.parse().ok()?))
}

fn name_of(place: &DownloadPlace) -> String {
    let name = place.file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

#[cfg(target_os = "macos")]
fn announce(file: &Path) {
    quiver_platform::macos::announce_finished_download(file);
}

#[cfg(not(target_os = "macos"))]
fn announce(_: &Path) {}

#[cfg(test)]
mod tests;
