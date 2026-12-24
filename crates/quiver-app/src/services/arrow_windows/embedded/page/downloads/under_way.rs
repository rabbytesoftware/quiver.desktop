use std::collections::HashMap;
use std::path::Path;

use quiver_platform::downloads::DownloadPlace;

use super::ended_download::EndedDownload;
use super::ends::Ends;
use super::started_download::StartedDownload;
use super::turn::Turn;

#[derive(Debug, Default)]
pub(super) struct UnderWay {
    started: Vec<StartedDownload>,
    failed: Vec<String>,
    refused: HashMap<String, usize>,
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
            *self.refused.entry(from.to_owned()).or_default() += 1;
        }
    }

    pub fn end(
        &mut self,
        ended: &EndedDownload,
    ) -> Ends {
        match (&ended.written, ended.is_whole) {
            (Some(written), true) => Ends {
                whole: self.take_file(written),
                failed: Vec::new(),
            },
            (Some(written), false) => Ends {
                whole: None,
                failed: self.take_file(written).into_iter().collect(),
            },
            (None, true) => Ends {
                whole: self.take_longest_from(&ended.from),
                failed: self.take_all_that_failed(&ended.from),
            },
            (None, false) => {
                self.fail(&ended.from);
                Ends {
                    whole: None,
                    failed: self.take_all_that_failed(&ended.from),
                }
            }
        }
    }

    pub fn is_over(&self) -> bool {
        self.is_over
    }

    pub fn stop(&mut self) -> Vec<DownloadPlace> {
        self.is_over = true;
        self.failed.clear();
        self.refused.clear();
        self.started.drain(..).map(|one| one.place).collect()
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
            self.refused.remove(&from);
        }
        place
    }

    fn runs(
        &self,
        from: &str,
    ) -> bool {
        self.started.iter().any(|one| one.from == from)
    }

    fn fail(
        &mut self,
        from: &str,
    ) {
        if let Some(refused) = self.refused.get_mut(from).filter(|left| **left > 0) {
            *refused -= 1;
            return;
        }
        self.failed.push(from.to_owned());
    }

    fn take_all_that_failed(
        &mut self,
        from: &str,
    ) -> Vec<DownloadPlace> {
        let failed = self.failed.iter().filter(|one| *one == from).count();
        let left = self.started.iter().filter(|one| one.from == from).count();
        if failed < left {
            return Vec::new();
        }
        self.failed.retain(|one| one != from);
        self.refused.remove(from);
        self.started
            .extract_if(.., |one| one.from == from)
            .map(|one| one.place)
            .collect()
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
            failed: failed.iter().copied().cloned().collect(),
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
        assert_eq!(under_way.stop(), [running]);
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
        assert_eq!(under_way.stop(), [second]);
        assert_eq!(under_way.stop(), []);
        assert!(under_way.is_over());
    }
}
