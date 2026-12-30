use super::progress::share_done;
use super::ProgressBlock;
use crate::domain::{ActiveRun, DownloadJob};
use crate::downloads::{amounts, job_buttons, Amounts, CardJob, CardStage, DownloadFacts, JobStep};
use crate::i18n::Translator;

const SEPARATOR: &str = " · ";
const OF: &str = " / ";

fn amounts_line(amounts: &Amounts) -> String {
    let size = match &amounts.total {
        Some(total) => format!("{}{OF}{total}", amounts.received),
        None => amounts.received.clone(),
    };
    [Some(size), amounts.rate.clone(), amounts.time_left.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(SEPARATOR)
}

fn step_line(
    run: Option<&ActiveRun>,
    tr: &Translator,
) -> String {
    let step = run.and_then(JobStep::of);
    step.map(|step| step.text(tr)).unwrap_or_default()
}

pub fn job_block(
    job: &DownloadJob,
    run: Option<&ActiveRun>,
    tr: &Translator,
) -> ProgressBlock {
    let card_job = CardJob::of(job);
    let (stage, verb) = (card_job.stage, card_job.text(tr));
    let facts = DownloadFacts::of(job);
    let amounts = amounts(&facts, tr);
    let line = match stage {
        CardStage::Installing => step_line(run, tr),
        CardStage::Waiting => amounts.total.clone().unwrap_or_default(),
        CardStage::Downloading | CardStage::Paused => amounts.short_text(),
    };
    let (details, share) = match stage {
        CardStage::Installing => (line.clone(), run.and_then(share_done)),
        CardStage::Waiting => (line.clone(), None),
        CardStage::Downloading | CardStage::Paused => (amounts_line(&amounts), amounts.share),
    };
    ProgressBlock {
        verb,
        line,
        details,
        share,
        job_id: Some(job.id.clone()),
        buttons: job_buttons(job),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, DownloadStage, DownloadVerb, StepStatus};
    use crate::downloads::JobButton;

    const TOTAL: Option<u64> = Some(176_000_000);

    fn job(stage: DownloadStage) -> DownloadJob {
        DownloadJob {
            id: "1".into(),
            verb: DownloadVerb::Update,
            stage,
            total: TOTAL,
            ..DownloadJob::default()
        }
    }

    fn block(
        job: &DownloadJob,
        run: Option<&ActiveRun>,
    ) -> ProgressBlock {
        job_block(job, run, &Translator::default())
    }

    #[test]
    fn a_download_shows_its_numbers() {
        let loading = |total, seconds_left| DownloadJob {
            received: 44_000_000,
            total,
            rate: Some(3_000_000),
            seconds_left,
            ..job(DownloadStage::Downloading)
        };
        assert_eq!(
            block(&loading(TOTAL, Some(44)), None),
            ProgressBlock {
                verb: "Downloading".into(),
                line: "25%".into(),
                details: "44.0 MB / 176.0 MB · 3.0 MB/s · 44 s left".into(),
                share: Some(0.25),
                job_id: Some("1".into()),
                buttons: vec![JobButton::Pause, JobButton::Cancel],
            }
        );
        let unknown = block(&loading(None, None), None);
        let (line, details) = (unknown.line.as_str(), unknown.details.as_str());
        assert_eq!((line, details), ("44.0 MB", "44.0 MB · 3.0 MB/s"));
        assert_eq!(unknown.share, None);
    }

    #[test]
    fn a_waiting_job_shows_its_size_and_can_go_first() {
        assert_eq!(
            block(&job(DownloadStage::Waiting), None),
            ProgressBlock {
                verb: "Waiting".into(),
                line: "176.0 MB".into(),
                details: "176.0 MB".into(),
                share: None,
                job_id: Some("1".into()),
                buttons: vec![JobButton::DownloadNow, JobButton::Cancel],
            }
        );
    }

    #[test]
    fn an_installing_job_shows_the_step_and_no_buttons() {
        let run = ActiveRun {
            steps: example_steps(&[StepStatus::Completed, StepStatus::Running]),
            ..ActiveRun::default()
        };
        assert_eq!(
            block(&job(DownloadStage::Installing), Some(&run)),
            ProgressBlock {
                verb: "Updating".into(),
                line: "2/2 - Step 2".into(),
                details: "2/2 - Step 2".into(),
                share: Some(0.75),
                job_id: Some("1".into()),
                buttons: vec![],
            }
        );
    }
}
