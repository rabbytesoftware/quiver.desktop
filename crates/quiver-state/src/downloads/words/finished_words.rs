use super::line;
use crate::downloads::{size_text, Clock, FinishedDownload, FinishedResult};
use crate::i18n::Translator;

const SEPARATOR: &str = " · ";

impl FinishedDownload {
    pub fn line(
        &self,
        translator: &Translator,
    ) -> String {
        line(self.job.verb, &self.job.target_ref, translator)
    }

    pub fn outcome_text(
        &self,
        clock: &Clock,
        translator: &Translator,
    ) -> String {
        if let FinishedResult::Failed(reason) = &self.result {
            return on_one_line(reason.as_deref().unwrap_or_default());
        }
        let size = Some(self.job.received).filter(|size| *size > 0);
        let when = self.job.finished_at.map(|at| clock.when(at, translator));
        let known = [size.map(size_text), when].into_iter().flatten();
        known.collect::<Vec<_>>().join(SEPARATOR)
    }
}

fn on_one_line(message: &str) -> String {
    let words: Vec<&str> = message.split_whitespace().collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        example_step, DownloadJob, DownloadStage, LastReturn, Outcome, StepProgress, StepStatus,
    };
    use crate::downloads::HostDownloads;

    const FIVE_MINUTES_LATER: Clock = Clock {
        now_ms: 1_772_721_300_000,
        has_24_hours: false,
        offset_ms: |_| 0,
    };

    fn finished(
        stage: DownloadStage,
        received: u64,
        finished_at: Option<i64>,
    ) -> FinishedDownload {
        let step = StepProgress {
            error: Some("The checksum\n  does not match.".into()),
            ..example_step(0, "Downloading", StepStatus::Failed)
        };
        let job = DownloadJob {
            stage,
            received,
            finished_at,
            last: (stage == DownloadStage::Failed).then(|| LastReturn {
                outcome: Outcome::Failed,
                steps: vec![step],
                ..LastReturn::default()
            }),
            ..DownloadJob::default()
        };
        FinishedDownload::of(&job, &HostDownloads::default(), |_| None)
            .expect("a job that has ended")
    }

    #[test]
    fn it_says_what_is_known_of_its_size_and_when_or_why_it_failed() {
        const LOADED: u64 = 98_100_000;
        let at = Some(1_772_721_000_000);
        for (stage, received, at, said) in [
            (DownloadStage::Done, LOADED, at, "98.1 MB · Today 2:30 PM"),
            (DownloadStage::Done, LOADED, None, "98.1 MB"),
            (DownloadStage::Done, 0, at, "Today 2:30 PM"),
            (
                DownloadStage::Failed,
                LOADED,
                at,
                "The checksum does not match.",
            ),
        ] {
            let finished = finished(stage, received, at);
            let text = finished.outcome_text(&FIVE_MINUTES_LATER, &Translator::default());
            assert_eq!(text, said);
        }
    }
}
