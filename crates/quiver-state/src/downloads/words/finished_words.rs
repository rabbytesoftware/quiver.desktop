use super::line;
use crate::console::frames::parse_rfc3339_ms;
use crate::downloads::{size_text, FinishedDownload, FinishedResult};
use crate::i18n::format::format_relative_time;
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
        now_ms: i64,
    ) -> String {
        if let FinishedResult::Failed { message } = &self.result {
            return message.clone();
        }
        let size = size_text(self.job.total.unwrap_or(self.job.received));
        let finished_at = self.job.finished_at.as_deref().and_then(parse_rfc3339_ms);
        match finished_at {
            Some(at) => format!("{size} · {}", format_relative_time(at, now_ms)),
            None => size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadFailure, DownloadJob, DownloadStage};

    const FIVE_MINUTES_LATER: i64 = 1_772_721_300_000;

    fn finished(
        stage: DownloadStage,
        finished_at: Option<&str>,
    ) -> FinishedDownload {
        let job = DownloadJob {
            stage,
            total: Some(98_100_000),
            finished_at: finished_at.map(Into::into),
            failure: (stage == DownloadStage::Failed).then(|| DownloadFailure {
                message: "The checksum does not match.".into(),
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        };
        FinishedDownload::of(&job, None).expect("a job that has ended")
    }

    #[test]
    fn it_says_its_size_and_when_or_why_it_failed() {
        let at = Some("2026-03-05T14:30:00Z");
        for (stage, at, said) in [
            (DownloadStage::Done, at, "98.1 MB · 5 minutes ago"),
            (DownloadStage::Done, None, "98.1 MB"),
            (DownloadStage::Failed, at, "The checksum does not match."),
        ] {
            let text = finished(stage, at).outcome_text(FIVE_MINUTES_LATER);
            assert_eq!(text, said);
        }
    }
}
