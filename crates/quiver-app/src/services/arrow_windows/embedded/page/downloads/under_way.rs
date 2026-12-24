use std::path::Path;

use quiver_platform::downloads::DownloadPlace;

use super::ended_download::EndedDownload;
use super::ends::Ends;
use super::started_download::StartedDownload;

#[derive(Debug, Default)]
pub(super) struct UnderWay {
    started: Vec<StartedDownload>,
    failed: Vec<String>,
    is_over: bool,
}

impl UnderWay {
    pub fn begin(
        &mut self,
        download: StartedDownload,
    ) {
        self.started.push(download);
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
                self.failed.push(ended.from.clone());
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
        Some(self.started.remove(at).place)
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
        Some(self.started.remove(longest).place)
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
