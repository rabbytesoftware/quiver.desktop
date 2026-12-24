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

    #[cfg(any(test, not(target_os = "linux")))]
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
                    unnamed: 0,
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
        let mut left = Ends::default();
        for (from, tally) in std::mem::take(&mut self.tallies) {
            let ends = self.take_all_from(&from, tally);
            left.discarded.extend(ends.discarded);
            left.told.extend(ends.told);
            left.unnamed += ends.unnamed;
        }
        let others = self.started.drain(..).map(|one| one.place);
        left.discarded.extend(others);
        left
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
        let StartedDownload { from, place } = self.started.remove(at);
        if !self.runs(&from) {
            self.tallies.remove(&from);
        }
        place
    }

    fn runs(
        &self,
        from: &str,
    ) -> bool {
        self.count(from) > 0
    }

    fn count(
        &self,
        from: &str,
    ) -> usize {
        self.started.iter().filter(|one| one.from == from).count()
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
        self.tell_without_a_name(from)
    }

    fn take_all_that_failed(
        &mut self,
        from: &str,
    ) -> Ends {
        let tally = self.tallies.get(from).copied().unwrap_or_default();
        if tally.failed < self.count(from) {
            return Ends::default();
        }
        self.tallies.remove(from);
        self.take_all_from(from, tally)
    }

    fn take_all_from(
        &mut self,
        from: &str,
        tally: Tally,
    ) -> Ends {
        let taken: Vec<_> = self
            .started
            .extract_if(.., |one| one.from == from)
            .map(|one| one.place)
            .collect();
        let untold = tally.untold_of(taken.len());
        if untold < taken.len() {
            return Ends {
                discarded: taken,
                unnamed: untold,
                ..Ends::default()
            };
        }
        Ends {
            told: taken.clone(),
            discarded: taken,
            ..Ends::default()
        }
    }

    fn tell_without_a_name(
        &mut self,
        from: &str,
    ) -> Ends {
        let held = self.tallies.get_mut(from).filter(|tally| tally.excused > 0);
        let Some(tally) = held else {
            return Ends::default();
        };
        tally.unnamed += 1;
        Ends {
            unnamed: 1,
            ..Ends::default()
        }
    }
}

fn length_of(file: &Path) -> u64 {
    file.metadata().map_or(0, |found| found.len())
}

#[cfg(test)]
mod tests;
