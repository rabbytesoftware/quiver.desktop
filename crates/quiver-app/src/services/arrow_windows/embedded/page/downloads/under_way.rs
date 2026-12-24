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
            .flat_map(|(from, tally)| {
                let running: Vec<_> = self.places_from(from).collect();
                running.into_iter().take(tally.held(self.count(from)))
            })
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
        self.places_from(from).count()
    }

    fn places_from(
        &self,
        from: &str,
    ) -> impl DoubleEndedIterator<Item = DownloadPlace> + '_ {
        let from = from.to_owned();
        self.started
            .iter()
            .filter(move |one| one.from == from)
            .map(|one| one.place.clone())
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
        let tally = self.tallies.get(from).copied().unwrap_or_default();
        let running: Vec<_> = self.places_from(from).collect();
        if tally.failed < running.len() {
            return Ends::default();
        }
        self.tallies.remove(from);
        self.started.retain(|one| one.from != from);
        let told = running.iter().take(tally.held(running.len())).cloned();
        Ends {
            whole: None,
            told: told.collect(),
            discarded: running,
        }
    }

    fn tell_the_newest(
        &mut self,
        from: &str,
    ) -> Ends {
        let tally = self.tallies.get(from).copied().unwrap_or_default();
        if tally.excused == 0 {
            return Ends::default();
        }
        let newest = self.places_from(from).nth_back(tally.told);
        self.tallies.entry(from.to_owned()).or_default().told += 1;
        Ends {
            told: newest.into_iter().collect(),
            ..Ends::default()
        }
    }
}

fn length_of(file: &Path) -> u64 {
    file.metadata().map_or(0, |found| found.len())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const FILE: &str = "blob:arrow-app://0123abcd.localhost/7f";

    fn place(
        folder: &Path,
        name: &str,
    ) -> DownloadPlace {
        DownloadPlace {
            written: folder.join(format!("{name}.part")),
            file: folder.join(name),
        }
    }

    fn with_two(folder: &Path) -> (UnderWay, [DownloadPlace; 2]) {
        let mut under_way = UnderWay::default();
        let places = ["a", "a (1)"].map(|name| place(folder, name));
        for place in &places {
            under_way.begin(StartedDownload {
                from: FILE.to_owned(),
                place: place.clone(),
            });
        }
        (under_way, places)
    }

    fn ended(
        written: Option<PathBuf>,
        is_whole: bool,
    ) -> EndedDownload {
        EndedDownload {
            from: FILE.to_owned(),
            written,
            is_whole,
        }
    }

    fn ends(
        whole: Option<&DownloadPlace>,
        failed: &[&DownloadPlace],
    ) -> Ends {
        Ends {
            whole: whole.cloned(),
            discarded: failed.iter().copied().cloned().collect(),
            told: failed.iter().copied().cloned().collect(),
        }
    }

    #[test]
    fn a_file_that_is_named_is_the_one_that_ended() {
        let (mut under_way, [first, second]) = with_two(Path::new("/d"));
        let named = |place: &DownloadPlace| Some(place.written.clone());
        let end = under_way.end(&ended(named(&second), true));
        assert_eq!(end, ends(Some(&second), &[]));
        let end = under_way.end(&ended(named(&second), true));
        assert_eq!(end, ends(None, &[]));
        let end = under_way.end(&ended(named(&first), false));
        assert_eq!(end, ends(None, &[&first]));
    }

    #[test]
    fn of_two_with_one_address_the_whole_one_is_the_longest() {
        let folder = tempfile::tempdir().unwrap();
        let (mut under_way, [first, second]) = with_two(folder.path());
        std::fs::write(&first.written, "half").unwrap();
        std::fs::write(&second.written, "the whole").unwrap();
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&second), &[]));
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&first), &[]));
        assert_eq!(under_way.end(&ended(None, true)), ends(None, &[]));
    }

    #[test]
    fn a_failure_waits_until_it_is_sure_which_one_failed() {
        let folder = tempfile::tempdir().unwrap();
        let (mut under_way, [first, second]) = with_two(folder.path());
        std::fs::write(&first.written, "half").unwrap();
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        std::fs::write(&second.written, "the whole").unwrap();
        assert_eq!(
            under_way.end(&ended(None, true)),
            ends(Some(&second), &[&first])
        );

        let (mut under_way, [first, second]) = with_two(folder.path());
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        assert_eq!(
            under_way.end(&ended(None, false)),
            ends(None, &[&first, &second])
        );
    }

    fn with_one(refusals: usize) -> (UnderWay, DownloadPlace) {
        let mut under_way = UnderWay::default();
        let place = place(Path::new("/d"), "a");
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: place.clone(),
        });
        for _ in 0..refusals {
            under_way.refuse(FILE);
        }
        (under_way, place)
    }

    fn held_and_saved_again(folder: &Path) -> (UnderWay, [DownloadPlace; 2]) {
        let mut under_way = UnderWay::default();
        let [first, second] = ["a", "a (1)"].map(|name| place(folder, name));
        std::fs::write(&first.written, "half").unwrap();
        std::fs::write(&second.written, "the whole").unwrap();
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: first.clone(),
        });
        under_way.refuse(FILE);
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: second.clone(),
        });
        (under_way, [first, second])
    }

    #[test]
    fn a_refusal_that_is_reported_is_not_the_end_of_the_one_that_runs() {
        let (mut under_way, running) = with_one(1);
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));
    }

    #[test]
    fn a_refusal_that_is_not_reported_is_forgotten_with_the_one_that_ran() {
        let (mut under_way, running) = with_one(1);
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: running.clone(),
        });
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));
    }

    #[test]
    fn a_failure_after_a_refusal_counts_from_the_second_one_or_when_the_page_closes() {
        let (mut under_way, running) = with_one(1);
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));

        let (mut under_way, running) = with_one(1);
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        assert_eq!(under_way.take_what_is_left(), ends(None, &[&running]));
    }

    #[test]
    fn a_second_save_does_not_wait_behind_a_failure_that_is_held() {
        let folder = tempfile::tempdir().unwrap();
        let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
        let only_told = Ends {
            told: vec![second.clone()],
            ..Ends::default()
        };
        assert_eq!(under_way.end(&ended(None, false)), only_told);
        let left = Ends {
            whole: None,
            discarded: vec![first.clone(), second.clone()],
            told: vec![first],
        };
        assert_eq!(under_way.take_what_is_left(), left);
    }

    #[test]
    fn a_second_save_is_kept_while_a_failure_is_held_and_that_is_told_at_the_end() {
        let folder = tempfile::tempdir().unwrap();
        let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&second), &[]));
        assert_eq!(under_way.take_what_is_left(), ends(None, &[&first]));
    }

    #[test]
    fn of_two_that_run_the_one_that_goes_on_is_kept_and_one_failure_is_told_once() {
        let folder = tempfile::tempdir().unwrap();
        let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
        assert_eq!(under_way.end(&ended(None, false)).discarded, []);
        let kept = Ends {
            whole: Some(second),
            discarded: vec![first],
            told: Vec::new(),
        };
        assert_eq!(under_way.end(&ended(None, true)), kept);
    }

    #[test]
    fn each_of_two_refusals_may_be_reported() {
        let (mut under_way, running) = with_one(2);
        for _ in 0..2 {
            assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        }
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));

        let (mut under_way, running) = with_one(2);
        for _ in 0..2 {
            assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        }
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));
    }

    #[test]
    fn a_refusal_while_nothing_runs_excuses_nobody() {
        let mut under_way = UnderWay::default();
        under_way.refuse(FILE);
        let place = place(Path::new("/d"), "a");
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: place.clone(),
        });
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&place]));
    }

    #[test]
    fn what_never_started_leaves_nothing_behind_for_the_next() {
        let folder = Path::new("/d");
        let mut under_way = UnderWay::default();
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        let place = place(folder, "a");
        under_way.begin(StartedDownload {
            from: FILE.to_owned(),
            place: place.clone(),
        });
        assert_eq!(under_way.end(&ended(None, true)), ends(Some(&place), &[]));
    }

    #[test]
    fn everything_or_one_file_is_taken_out_at_once() {
        let (mut under_way, [first, second]) = with_two(Path::new("/d"));
        assert_eq!(under_way.take_file(&first.written), Some(first));
        assert!(!under_way.is_over());
        under_way.close();
        assert!(under_way.is_over());
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
        let left = Ends {
            discarded: vec![second],
            ..Ends::default()
        };
        assert_eq!(under_way.take_what_is_left(), left);
        assert_eq!(under_way.take_what_is_left(), Ends::default());
    }
}
