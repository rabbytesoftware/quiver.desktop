use super::{CardStage, HostDownloads};
use crate::arrow_details::StatusGlyph;
use crate::domain::{DownloadJob, DownloadVerb};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::{Params, Translator};

const NAME: &str = "{name}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardJob {
    pub stage: CardStage,
    pub verb: DownloadVerb,
    pub waits_for: Option<String>,
}

impl CardJob {
    pub fn of(
        job: &DownloadJob,
        paused: bool,
        name_of: impl Fn(&str) -> String,
    ) -> Self {
        let stage = CardStage::of(job, paused);
        let waits_for = job.waiting_for.as_deref();
        Self {
            stage,
            verb: job.verb,
            waits_for: waits_for.filter(|_| stage.has_started()).map(name_of),
        }
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self.waits_for.as_deref() {
            Some(name) => tr.t_with(downloads::WAITING_FOR, &Params::new().with("name", name)),
            None => tr.t(self.stage.label(self.verb)),
        }
    }

    pub fn short_text(
        &self,
        tr: &Translator,
    ) -> String {
        tr.t(self.stage_now().label(self.verb))
    }

    pub fn glyph(&self) -> StatusGlyph {
        self.stage_now().glyph()
    }

    fn stage_now(&self) -> CardStage {
        match self.waits_for {
            Some(_) => CardStage::Waiting,
            None => self.stage,
        }
    }

    pub fn kept_end(
        &self,
        tr: &Translator,
    ) -> Option<String> {
        self.waits_for.as_ref()?;
        let sentence = tr.t(downloads::WAITING_FOR);
        let (_, end) = sentence.split_once(NAME)?;
        Some(end.to_owned())
    }

    pub fn has_started(&self) -> bool {
        self.stage.has_started()
    }
}

impl HostDownloads {
    pub fn card_job(
        &self,
        namespace: &str,
        name_of: impl Fn(&str) -> String,
    ) -> Option<CardJob> {
        let job = self.active_job(namespace)?;
        Some(CardJob::of(job, self.is_paused(job), name_of))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadJob, DownloadQueue, DownloadStage};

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
                waits_for: None,
            });
            assert_eq!(
                downloads.card_job("github.com/a/b", str::to_owned),
                job,
                "{stage:?}"
            );
            assert_eq!(downloads.card_job("github.com/a/c", str::to_owned), None);
        }
    }

    #[test]
    fn a_job_that_waits_for_an_app_to_close_says_so_until_it_goes_on() {
        let text = |stage, waiting_for: Option<&str>| {
            let job = DownloadJob {
                verb: DownloadVerb::Switch,
                stage,
                waiting_for: waiting_for.map(Into::into),
                ..DownloadJob::default()
            };
            let (job, tr) = (
                CardJob::of(&job, false, |_| "Game".into()),
                Translator::default(),
            );
            (job.text(&tr), job.short_text(&tr), job.kept_end(&tr))
        };
        let game = Some("github.com/a/b@v1");
        for (stage, waiting_for, expected, short, end) in [
            (
                DownloadStage::Installing,
                game,
                "Waiting for Game to close",
                "Waiting",
                Some(" to close"),
            ),
            (
                DownloadStage::Installing,
                None,
                "Switching",
                "Switching",
                None,
            ),
            (
                DownloadStage::Downloading,
                game,
                "Downloading",
                "Downloading",
                None,
            ),
        ] {
            let said = (expected.into(), short.into(), end.map(Into::into));
            assert_eq!(text(stage, waiting_for), said);
        }
    }
}
