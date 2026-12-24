use std::collections::BTreeMap;
use std::path::Path;

use quiver_platform::downloads::DownloadPlace;

use super::ended_download::EndedDownload;
use super::ends::Ends;
use super::started_download::StartedDownload;
use super::tally::Tally;
use super::turn::Turn;

#[derive(Debug, Default)]
pub(super) struct UnderWay {
    started: Vec<StartedDownload>,
    tallies: BTreeMap<String, Tally>,
    last_turn: Option<Turn>,
    is_over: bool,
}

impl UnderWay {
    pub fn begin(
        &mut self,
        download: StartedDownload,
    ) {
        self.started.push(download);
    }

    pub fn give_a_turn_to(
        &mut self,
        turn: Turn,
    ) {
        self.last_turn = Some(turn);
    }

    pub fn repeats_the_last(
        &self,
        turn: &Turn,
    ) -> bool {
        self.last_turn
            .as_ref()
            .is_some_and(|last| turn.repeats(last))
    }

    pub fn has_a_file_named(
        &self,
        name: &str,
    ) -> bool {
        self.started
            .iter()
            .any(|one| one.place.file.ends_with(name))
    }

    pub fn refuse(
        &mut self,
        from: &str,
    ) {
        if self.runs(from) {
            self.tallies.entry(from.to_owned()).or_default().refused += 1;
        }
    }

    pub fn end(
        &mut self,
        ended: &EndedDownload,
    ) -> Ends {
        if self.is_over {
            return Ends::default();
        }
        match (&ended.written, ended.is_whole) {
            (Some(written), true) => Ends {
                whole: self.take_file(written),
                ..Ends::default()
            },
            (Some(written), false) => {
                let failed: Vec<_> = self.take_file(written).into_iter().collect();
                Ends {
                    whole: None,
                    discarded: failed.clone(),
                    told: failed,
                }
            }
            (None, true) => Ends {
                whole: self.take_longest_from(&ended.from),
                ..self.take_all_that_failed(&ended.from)
            },
            (None, false) => self.fail(&ended.from),
        }
    }

    pub fn is_over(&self) -> bool {
        self.is_over
    }

    pub fn close(&mut self) {
        self.is_over = true;
    }

    pub fn take_what_is_left(&mut self) -> Ends {
        let tallies = std::mem::take(&mut self.tallies);
        let told = tallies
            .iter()
            .flat_map(|(from, tally)| self.held(from, *tally))
            .collect();
        Ends {
            whole: None,
            discarded: self.started.drain(..).map(|one| one.place).collect(),
            told,
        }
    }

    pub fn take_file(
        &mut self,
        written: &Path,
    ) -> Option<DownloadPlace> {
        let at = self
            .started
            .iter()
            .position(|one| one.place.written == written)?;
        Some(self.take(at))
    }

    fn take_longest_from(
        &mut self,
        from: &str,
    ) -> Option<DownloadPlace> {
        let (longest, _) = self
            .started
            .iter()
            .enumerate()
            .filter(|(_, one)| one.from == from)
            .max_by_key(|(_, one)| length_of(&one.place.written))?;
        Some(self.take(longest))
    }

    fn take(
        &mut self,
        at: usize,
    ) -> DownloadPlace {
        let StartedDownload { from, place, .. } = self.started.remove(at);
        if !self.runs(&from) {
            self.tallies.remove(&from);
        }
        place
    }

    fn runs(
        &self,
        from: &str,
    ) -> bool {
        self.started.iter().any(|one| one.from == from)
    }

    fn held(
        &self,
        from: &str,
        tally: Tally,
    ) -> Vec<DownloadPlace> {
        let (told, untold): (Vec<_>, Vec<_>) = self
            .started
            .iter()
            .filter(|one| one.from == from)
            .partition(|one| one.is_told);
        let held = (tally.excused + tally.failed).saturating_sub(told.len());
        let held = untold.into_iter().take(held);
        held.map(|one| one.place.clone()).collect()
    }

    fn fail(
        &mut self,
        from: &str,
    ) -> Ends {
        let tally = self.tallies.entry(from.to_owned()).or_default();
        if tally.refused > 0 {
            tally.refused -= 1;
            tally.excused += 1;
            return Ends::default();
        }
        tally.failed += 1;
        let ends = self.take_all_that_failed(from);
        if !ends.discarded.is_empty() {
            return ends;
        }
        self.tell_the_newest(from)
    }

    fn take_all_that_failed(
        &mut self,
        from: &str,
    ) -> Ends {
        let failed = self.tallies.get(from).map_or(0, |tally| tally.failed);
        let running = self.started.iter().filter(|one| one.from == from);
        if failed < running.count() {
            return Ends::default();
        }
        self.tallies.remove(from);
        let taken: Vec<_> = self
            .started
            .extract_if(.., |one| one.from == from)
            .collect();
        let untold = taken.iter().filter(|one| !one.is_told);
        Ends {
            whole: None,
            told: untold.map(|one| one.place.clone()).collect(),
            discarded: taken.into_iter().map(|one| one.place).collect(),
        }
    }

    fn tell_the_newest(
        &mut self,
        from: &str,
    ) -> Ends {
        let is_in_doubt = self
            .tallies
            .get(from)
            .is_some_and(|tally| tally.excused > 0);
        let mut untold = self
            .started
            .iter_mut()
            .filter(|one| one.from == from && !one.is_told);
        let Some(newest) = untold.next_back().filter(|_| is_in_doubt) else {
            return Ends::default();
        };
        newest.is_told = true;
        Ends {
            told: vec![newest.place.clone()],
            ..Ends::default()
        }
    }
}

fn length_of(file: &Path) -> u64 {
    file.metadata().map_or(0, |found| found.len())
}

#[cfg(test)]
mod tests;
