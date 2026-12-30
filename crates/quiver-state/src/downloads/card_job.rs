use super::{CardStage, HostDownloads};
use crate::arrow_details::StatusGlyph;
use crate::domain::{DownloadJob, DownloadVerb};
use crate::i18n::Translator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardJob {
    pub stage: CardStage,
    pub verb: DownloadVerb,
}

impl CardJob {
    pub fn of(job: &DownloadJob) -> Self {
        Self {
            stage: CardStage::of(job),
            verb: job.verb,
        }
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        tr.t(self.stage.label(self.verb))
    }

    pub fn glyph(&self) -> StatusGlyph {
        self.stage.glyph()
    }

    pub fn has_started(&self) -> bool {
        self.stage.has_started()
    }
}

impl HostDownloads {
    pub fn card_job(
        &self,
        namespace: &str,
    ) -> Option<CardJob> {
        self.active_job(namespace).map(CardJob::of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage;

    #[test]
    fn a_card_shows_the_job_of_its_arrow_only_while_it_goes_on() {
        for (stage, expected) in [
            (DownloadStage::Waiting, Some(CardStage::Waiting)),
            (DownloadStage::Downloading, Some(CardStage::Downloading)),
            (DownloadStage::Paused, Some(CardStage::Paused)),
            (DownloadStage::Installing, Some(CardStage::Installing)),
            (DownloadStage::Failed, None),
            (DownloadStage::Done, None),
        ] {
            let downloads = HostDownloads {
                jobs: vec![DownloadJob {
                    namespace: "github.com/a/b@stable".into(),
                    stage,
                    ..DownloadJob::default()
                }],
                ..HostDownloads::default()
            };
            let expected = expected.map(|stage| CardJob {
                stage,
                verb: DownloadVerb::Install,
            });
            assert_eq!(downloads.card_job("github.com/a/b"), expected, "{stage:?}");
            assert_eq!(downloads.card_job("github.com/a/c"), None);
        }
    }
}
