use super::{CardStage, HostDownloads};
use crate::arrow_details::ArrowActionKind;
use crate::domain::DownloadVerb;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardJob {
    pub stage: CardStage,
    pub verb: DownloadVerb,
}

impl CardJob {
    pub fn label(self) -> Key {
        self.stage.label(self.verb)
    }

    pub fn has_started(self) -> bool {
        self.stage == CardStage::Installing
    }

    pub fn allows(
        self,
        kind: ArrowActionKind,
    ) -> bool {
        match kind {
            ArrowActionKind::Execute => !self.has_started() && self.verb != DownloadVerb::Switch,
            ArrowActionKind::Stop => !self.has_started(),
            _ => false,
        }
    }
}

impl HostDownloads {
    pub fn card_job(
        &self,
        namespace: &str,
    ) -> Option<CardJob> {
        let job = self.active_job(namespace)?;
        Some(CardJob {
            stage: CardStage::of(job, self.is_paused(job)),
            verb: job.verb,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadJob, DownloadQueue, DownloadStage};

    #[test]
    fn a_job_that_waits_leaves_the_start_and_the_stop_and_a_switch_only_the_stop() {
        use ArrowActionKind::{Execute, Install, Reinstall, Restart, Stop, Update};
        use DownloadVerb::Switch;
        for (stage, verb, allowed) in [
            (
                CardStage::Waiting,
                DownloadVerb::Update,
                vec![Execute, Stop],
            ),
            (
                CardStage::Downloading,
                DownloadVerb::Update,
                vec![Execute, Stop],
            ),
            (CardStage::Paused, Switch, vec![Stop]),
            (CardStage::Installing, DownloadVerb::Update, vec![]),
        ] {
            let job = CardJob { stage, verb };
            let mut kinds = vec![Install, Reinstall, Update, Restart, Execute, Stop];
            kinds.retain(|kind| job.allows(*kind));
            assert_eq!(kinds, allowed, "{job:?}");
        }
    }

    #[test]
    fn a_card_has_the_job_of_its_arrow_until_the_job_ends() {
        let downloads = |stage, paused| HostDownloads {
            queue: DownloadQueue {
                paused,
                jobs: vec![DownloadJob {
                    namespace: "github.com/a/b@v2".into(),
                    stage,
                    position: Some(0),
                    ..DownloadJob::default()
                }],
            },
            ..HostDownloads::default()
        };
        for (stage, paused, expected) in [
            (DownloadStage::Queued, false, Some(CardStage::Waiting)),
            (DownloadStage::Downloading, true, Some(CardStage::Paused)),
            (
                DownloadStage::Installing,
                false,
                Some(CardStage::Installing),
            ),
            (DownloadStage::Failed, false, None),
            (DownloadStage::Done, false, None),
        ] {
            let downloads = downloads(stage, paused);
            let job = expected.map(|stage| CardJob {
                stage,
                verb: DownloadVerb::Install,
            });
            assert_eq!(downloads.card_job("github.com/a/b"), job, "{stage:?}");
            assert_eq!(downloads.card_job("github.com/a/c"), None);
        }
    }
}
