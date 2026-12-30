use super::pace::Pace;
use super::EndedRun;
use crate::arrow_details::banner::{INSTALL, UPDATE};
use crate::domain::{
    ActiveRun, DownloadState, DownloadVerb, LastReturn, Outcome, RuntimeUpdate, StepDownload,
    StepProgress, StepStatus,
};

const RELEASE: &str = "REF";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunUnderWay {
    pub row: String,
    pub verb: DownloadVerb,
    pub run: ActiveRun,
    pub received_by_steps: u64,
    last_before: Option<LastReturn>,
    pace: Pace,
}

fn verb_of(run: &ActiveRun) -> Option<DownloadVerb> {
    match run.method_name() {
        INSTALL => Some(DownloadVerb::Install),
        UPDATE => Some(DownloadVerb::Update),
        _ => None,
    }
}

fn step_at_work(run: &ActiveRun) -> Option<&StepProgress> {
    let mut steps = run.steps.iter();
    steps.find(|step| step.status == StepStatus::Running)
}

fn size_of(download: &StepDownload) -> u64 {
    download.total.unwrap_or(download.received)
}

fn with_known_downloads(
    mut run: ActiveRun,
    before: &ActiveRun,
) -> ActiveRun {
    for step in &mut run.steps {
        let known = before.steps.iter().find(|known| known.index == step.index);
        step.download = step.download.or_else(|| known?.download);
    }
    run
}

impl RunUnderWay {
    pub fn begin(
        update: &RuntimeUpdate,
        last_before: Option<LastReturn>,
        now_ms: i64,
    ) -> Option<Self> {
        let run = update.active_run.clone()?;
        let mut begun = Self {
            row: update.namespace.clone(),
            verb: verb_of(&run)?,
            run: run.clone(),
            received_by_steps: 0,
            last_before,
            pace: Pace::default(),
        };
        begun.go_on(run, now_ms);
        Some(begun)
    }

    pub(super) fn of_a_switch(self) -> Self {
        Self {
            verb: DownloadVerb::Switch,
            ..self
        }
    }

    fn is_ended_by(
        &self,
        last: &LastReturn,
    ) -> bool {
        let known = self.last_before.as_ref();
        let is_new = known.is_none_or(|known| known.execution_id != last.execution_id);
        is_new && last.method == self.run.method
    }

    pub fn goes_on_in(
        &self,
        update: &RuntimeUpdate,
    ) -> bool {
        let run = update.active_run.as_ref();
        let last = update.last_return.as_ref();
        run.is_some_and(|run| run.method == self.run.method)
            && last.is_none_or(|last| !self.is_ended_by(last))
    }

    pub fn go_on(
        &mut self,
        run: ActiveRun,
        now_ms: i64,
    ) {
        let step_before = step_at_work(&self.run).map(|step| step.index);
        self.run = with_known_downloads(run, &self.run);
        self.received_by_steps = self
            .run
            .steps
            .iter()
            .filter_map(|step| step.download.as_ref())
            .map(size_of)
            .sum();
        let step = step_at_work(&self.run).map(|step| step.index);
        let loading = self
            .download()
            .filter(|download| download.state == DownloadState::Loading);
        let Some(received) = loading.map(|download| download.received) else {
            self.pace = Pace::default();
            return;
        };
        if step != step_before {
            self.pace = Pace::default();
        }
        self.pace.note(now_ms, received);
    }

    pub fn download(&self) -> Option<&StepDownload> {
        step_at_work(&self.run)?.download.as_ref()
    }

    pub fn version(&self) -> &str {
        let release = self.run.variables.get(RELEASE);
        release.map(String::as_str).unwrap_or_default()
    }

    pub fn rate(&self) -> Option<u64> {
        self.pace.rate()
    }

    pub fn seconds_left(&self) -> Option<u64> {
        let download = self.download()?;
        let left = download.total?.checked_sub(download.received)?;
        let rate = self.rate().filter(|rate| *rate > 0)?;
        Some(left.div_ceil(rate))
    }

    pub fn end(
        self,
        last: Option<&LastReturn>,
        now_ms: i64,
    ) -> Option<EndedRun> {
        let last = last.filter(|last| self.is_ended_by(last))?;
        let is_told = matches!(last.outcome, Outcome::Success | Outcome::Failed);
        is_told.then(|| EndedRun {
            row: self.row.clone(),
            verb: self.verb,
            version: self.version().to_owned(),
            size: self.received_by_steps,
            ended_at: now_ms,
            last: last.clone(),
        })
    }
}
