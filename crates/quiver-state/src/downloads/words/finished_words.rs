use super::line;
use crate::console::frames::parse_rfc3339_ms;
use crate::downloads::{size_text, Clock, FinishedDownload, FinishedResult};
use crate::i18n::Translator;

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
            return on_one_line(&reason.text(translator));
        }
        let size = size_text(self.job.total.unwrap_or(self.job.received));
        let finished_at = self.job.finished_at.as_deref().and_then(parse_rfc3339_ms);
        match finished_at {
            Some(at) => format!("{size} · {}", clock.when(at, translator)),
            None => size,
        }
    }
}

fn on_one_line(message: &str) -> String {
    let words: Vec<&str> = message.split_whitespace().collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadFailure, DownloadJob, DownloadStage};
    use crate::downloads::HostDownloads;

    const FIVE_MINUTES_LATER: Clock = Clock {
        now_ms: 1_772_721_300_000,
        has_24_hours: false,
        offset_ms: |_| 0,
    };

    fn finished(
        stage: DownloadStage,
        finished_at: Option<&str>,
    ) -> FinishedDownload {
        let job = DownloadJob {
            stage,
            total: Some(98_100_000),
            finished_at: finished_at.map(Into::into),
            failure: (stage == DownloadStage::Failed).then(|| DownloadFailure {
                message: "The checksum\n  does not match.".into(),
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        };
        FinishedDownload::of(&job, &HostDownloads::default(), |_| None)
            .expect("a job that has ended")
    }

    #[test]
    fn it_says_its_size_and_when_or_why_it_failed() {
        let at = Some("2026-03-05T14:30:00Z");
        for (stage, at, said) in [
            (DownloadStage::Done, at, "98.1 MB · Today 2:30 PM"),
            (DownloadStage::Done, None, "98.1 MB"),
            (DownloadStage::Failed, at, "The checksum does not match."),
        ] {
            let text =
                finished(stage, at).outcome_text(&FIVE_MINUTES_LATER, &Translator::default());
            assert_eq!(text, said);
        }
    }
}
