use super::progress::share_done;
use super::ProgressBlock;
use crate::domain::{ActiveRun, DownloadJob};
use crate::downloads::{
    amounts, job_buttons, Amounts, CardJob, CardStage, DownloadFacts, HostDownloads, JobStep,
};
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

fn short_line(amounts: &Amounts) -> String {
    let percent = amounts.percent.as_ref();
    percent.unwrap_or(&amounts.received).clone()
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
    downloads: &HostDownloads,
    run: Option<&ActiveRun>,
    name_of: impl Fn(&str) -> String,
    tr: &Translator,
) -> ProgressBlock {
    let paused = downloads.is_paused(job);
    let card_job = CardJob::of(job, paused, name_of);
    let (stage, verb) = (card_job.stage, card_job.text(tr));
    if card_job.waits_for.is_some() {
        return ProgressBlock {
            details: verb.clone(),
            verb,
            kept_end: card_job.kept_end(tr),
            share: run.and_then(share_done),
            job_id: Some(job.id.clone()),
            ..ProgressBlock::default()
        };
    }
    let facts = DownloadFacts::of(job, downloads.progress.as_ref(), paused);
    let amounts = amounts(&facts, tr);
    let line = match stage {
        CardStage::Installing => step_line(run, tr),
        CardStage::Waiting => amounts.total.clone().unwrap_or_default(),
        CardStage::Downloading | CardStage::Paused => short_line(&amounts),
    };
    let (details, share) = match stage {
        CardStage::Installing => (line.clone(), run.and_then(share_done)),
        CardStage::Waiting => (line.clone(), None),
        CardStage::Downloading | CardStage::Paused => (amounts_line(&amounts), amounts.share),
    };
    ProgressBlock {
        verb,
        kept_end: None,
        line,
        details,
        share,
        job_id: Some(job.id.clone()),
        buttons: job_buttons(job, paused),
    }
}

pub fn has_started(job: &DownloadJob) -> bool {
    CardStage::of(job, false).has_started()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, DownloadProgress, DownloadStage, DownloadVerb, StepStatus};
    use crate::downloads::JobButton;

    fn job(
        stage: DownloadStage,
        position: Option<u32>,
    ) -> DownloadJob {
        DownloadJob {
            id: "1".into(),
            verb: DownloadVerb::Update,
            stage,
            position,
            total: Some(176_000_000),
            ..DownloadJob::default()
        }
    }

    fn block(
        job: &DownloadJob,
        downloads: &HostDownloads,
        run: Option<&ActiveRun>,
    ) -> ProgressBlock {
        job_block(
            job,
            downloads,
            run,
            |_| "Game".into(),
            &Translator::default(),
        )
    }

    #[test]
    fn a_download_shows_its_numbers() {
        let mut downloads = HostDownloads {
            progress: Some(DownloadProgress {
                job_id: "1".into(),
                received: 44_000_000,
                total: Some(176_000_000),
                rate: 3_000_000,
                eta_seconds: Some(44),
            }),
            ..HostDownloads::default()
        };
        let front = job(DownloadStage::Downloading, Some(0));
        assert_eq!(
            block(&front, &downloads, None),
            ProgressBlock {
                verb: "Downloading".into(),
                kept_end: None,
                line: "25%".into(),
                details: "44.0 MB / 176.0 MB · 3.0 MB/s · 44 s left".into(),
                share: Some(0.25),
                job_id: Some("1".into()),
                buttons: vec![JobButton::Pause, JobButton::Cancel],
            }
        );
        downloads.progress = Some(DownloadProgress {
            job_id: "1".into(),
            received: 44_000_000,
            total: None,
            rate: 3_000_000,
            eta_seconds: None,
        });
        let unknown = block(&front, &downloads, None);
        assert_eq!(
            (
                unknown.line.as_str(),
                unknown.details.as_str(),
                unknown.share
            ),
            ("44.0 MB", "44.0 MB · 3.0 MB/s", None)
        );
    }

    #[test]
    fn a_waiting_job_shows_its_size_and_can_go_first() {
        let waiting = job(DownloadStage::Queued, Some(2));
        assert_eq!(
            block(&waiting, &HostDownloads::default(), None),
            ProgressBlock {
                verb: "Waiting".into(),
                kept_end: None,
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
        let installing = job(DownloadStage::Installing, None);
        assert_eq!(
            block(&installing, &HostDownloads::default(), Some(&run)),
            ProgressBlock {
                verb: "Updating".into(),
                kept_end: None,
                line: "2/2 - Step 2".into(),
                details: "2/2 - Step 2".into(),
                share: Some(0.75),
                job_id: Some("1".into()),
                buttons: vec![],
            }
        );
    }

    #[test]
    fn a_job_that_waits_for_an_app_to_close_says_only_that_and_its_bar_stays() {
        let run = ActiveRun {
            steps: example_steps(&[StepStatus::Completed, StepStatus::Running]),
            ..ActiveRun::default()
        };
        let waiting = DownloadJob {
            waiting_for: Some("github.com/a/game@v1".into()),
            ..job(DownloadStage::Installing, None)
        };
        assert_eq!(
            block(&waiting, &HostDownloads::default(), Some(&run)),
            ProgressBlock {
                verb: "Waiting for Game to close".into(),
                kept_end: Some(" to close".into()),
                line: String::new(),
                details: "Waiting for Game to close".into(),
                share: Some(0.75),
                job_id: Some("1".into()),
                buttons: vec![],
            }
        );
    }
}
