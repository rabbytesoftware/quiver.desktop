use super::{EndedRun, RunUnderWay, StartUnderWay, UnderWay};
use crate::domain::{DownloadJob, DownloadStage, DownloadState, DownloadVerb, Outcome};
use crate::namespace::is_row_of;

fn stage_of(run: &RunUnderWay) -> DownloadStage {
    match run.download().map(|download| download.state) {
        Some(DownloadState::Waiting) => DownloadStage::Waiting,
        Some(DownloadState::Loading) => DownloadStage::Downloading,
        Some(DownloadState::Paused) => DownloadStage::Paused,
        None => DownloadStage::Installing,
    }
}

fn job_of_run(run: &RunUnderWay) -> DownloadJob {
    let loaded = run.received_by_steps;
    let at_its_steps = DownloadJob {
        id: run.row.clone(),
        namespace: run.row.clone(),
        verb: run.verb,
        target_ref: run.version().to_owned(),
        stage: stage_of(run),
        received: loaded,
        total: Some(loaded).filter(|loaded| *loaded > 0),
        ..DownloadJob::default()
    };
    let Some(download) = run.download() else {
        return at_its_steps;
    };
    DownloadJob {
        position: Some(download.place),
        received: download.received,
        total: download.total,
        rate: run.rate(),
        seconds_left: run.seconds_left(),
        ..at_its_steps
    }
}

fn job_of_ended(ended: &EndedRun) -> DownloadJob {
    let id = ended.last.execution_id.as_ref();
    DownloadJob {
        id: id.unwrap_or(&ended.row).clone(),
        namespace: ended.row.clone(),
        verb: ended.verb,
        target_ref: ended.version.clone(),
        stage: match ended.last.outcome == Outcome::Success {
            true => DownloadStage::Done,
            false => DownloadStage::Failed,
        },
        received: ended.size,
        finished_at: Some(ended.ended_at),
        last: Some(ended.last.clone()),
        ..DownloadJob::default()
    }
}

impl UnderWay {
    fn installs_a_need_of(
        &self,
        start: &StartUnderWay,
    ) -> bool {
        let is_needed = |run: &RunUnderWay| {
            let mut needs = start.needs.iter();
            run.verb == DownloadVerb::Install && needs.any(|need| is_row_of(&run.row, need))
        };
        self.runs.values().any(is_needed)
    }

    fn job_of_start(
        &self,
        row: &str,
        start: &StartUnderWay,
    ) -> Option<DownloadJob> {
        let waits = !self.runs.contains_key(row) && self.installs_a_need_of(start);
        waits.then(|| DownloadJob {
            id: row.into(),
            namespace: row.into(),
            verb: start.verb,
            stage: DownloadStage::Installing,
            ..DownloadJob::default()
        })
    }

    pub fn jobs(&self) -> Vec<DownloadJob> {
        let mut active: Vec<DownloadJob> = self.runs.values().map(job_of_run).collect();
        active.sort_by_key(|job| job.position.unwrap_or(u32::MAX));
        let starts = self.starts.iter();
        let waiting = starts.filter_map(|(row, start)| self.job_of_start(row, start));
        active.extend(waiting);
        active.extend(self.ended.iter().map(job_of_ended));
        active
    }
}

#[cfg(test)]
mod tests;
