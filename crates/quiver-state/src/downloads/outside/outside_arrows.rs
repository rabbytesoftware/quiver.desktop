use std::collections::BTreeMap;

use super::{OutsideArrow, OutsideRead};
use crate::domain::{ArrowEntry, DownloadStage};
use crate::downloads::HostDownloads;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutsideArrows {
    reads: BTreeMap<String, OutsideRead>,
}

impl OutsideArrows {
    pub fn read_of(
        &self,
        namespace: &str,
    ) -> Option<&OutsideRead> {
        self.reads.get(bare_namespace(namespace))
    }

    pub fn get(
        &self,
        namespace: &str,
    ) -> Option<&OutsideArrow> {
        match self.read_of(namespace)? {
            OutsideRead::Answered(arrow) => Some(arrow),
            OutsideRead::UnderWay | OutsideRead::Unanswered => None,
        }
    }

    pub(in crate::downloads) fn note(
        &mut self,
        namespace: &str,
        read: OutsideRead,
    ) {
        self.reads
            .insert(bare_namespace(namespace).to_owned(), read);
    }

    pub(in crate::downloads) fn forget_unanswered(&mut self) {
        self.reads
            .retain(|_, read| *read != OutsideRead::Unanswered);
    }
}

pub fn outside_to_read(
    downloads: &HostDownloads,
    row: impl Fn(&str) -> Option<ArrowEntry>,
) -> Vec<String> {
    let mut found: BTreeMap<&str, &str> = BTreeMap::new();
    for job in &downloads.queue.jobs {
        if job.stage == DownloadStage::Cancelled
            || downloads.outside.read_of(&job.namespace).is_some()
        {
            continue;
        }
        let bare = bare_namespace(&job.namespace);
        if row(&job.namespace).or_else(|| row(bare)).is_none() {
            found.entry(bare).or_insert(&job.namespace);
        }
    }
    found.into_values().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadJob, DownloadQueue};
    use crate::library::fixtures::plain;

    const GAME: &str = "github.com/a/game@stable";
    const MAPS: &str = "github.com/a/maps@v1";

    fn job(
        namespace: &str,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            namespace: namespace.into(),
            stage,
            ..DownloadJob::default()
        }
    }

    fn downloads() -> HostDownloads {
        let jobs = vec![
            job(GAME, DownloadStage::Done),
            job("github.com/a/game@beta", DownloadStage::Failed),
            job(MAPS, DownloadStage::Done),
            job("github.com/a/gone@v1", DownloadStage::Cancelled),
        ];
        HostDownloads {
            queue: DownloadQueue {
                paused: false,
                jobs,
            },
            ..HostDownloads::default()
        }
    }

    #[test]
    fn each_arrow_without_a_row_is_read_once_whatever_its_jobs() {
        let mut downloads = downloads();
        assert_eq!(outside_to_read(&downloads, |_| None), [GAME, MAPS]);
        let in_library = |asked: &str| (asked == MAPS).then(|| plain(MAPS));
        assert_eq!(outside_to_read(&downloads, in_library), [GAME]);
        for read in [
            OutsideRead::UnderWay,
            OutsideRead::Unanswered,
            OutsideRead::Answered(Box::default()),
        ] {
            downloads.outside.note(GAME, read);
            assert_eq!(outside_to_read(&downloads, |_| None), [MAPS]);
        }
    }

    #[test]
    fn what_had_no_answer_is_asked_again_and_what_is_under_way_is_not() {
        let mut outside = OutsideArrows::default();
        let game = OutsideArrow::default();
        outside.note(GAME, OutsideRead::Unanswered);
        outside.note(MAPS, OutsideRead::UnderWay);
        outside.note(
            "github.com/a/b@v1",
            OutsideRead::Answered(Box::new(game.clone())),
        );
        outside.forget_unanswered();
        let asked = [GAME, MAPS, "github.com/a/b"].map(|arrow| outside.read_of(arrow).is_some());
        assert_eq!(asked, [false, true, true]);
        assert_eq!(outside.get("github.com/a/b@v2"), Some(&game));
        assert_eq!(outside.get(MAPS), None);
    }
}
