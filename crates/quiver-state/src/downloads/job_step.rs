use crate::domain::{ActiveRun, StepStatus};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobStep {
    pub number: usize,
    pub total: usize,
    pub title: String,
}

impl JobStep {
    pub fn of(run: &ActiveRun) -> Option<Self> {
        let total = run.steps.len();
        let index = run
            .steps
            .iter()
            .position(|step| step.status == StepStatus::Running)
            .or_else(|| {
                run.steps
                    .iter()
                    .position(|step| step.status == StepStatus::Pending)
            })
            .or(total.checked_sub(1))?;
        Some(Self {
            number: index + 1,
            total,
            title: run.steps.get(index)?.title.clone(),
        })
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let params = Params::new()
            .with("index", self.number)
            .with("total", self.total)
            .with("title", self.title.as_str());
        tr.t_with(downloads::STEP, &params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::StepProgress;

    fn run(statuses: &[StepStatus]) -> ActiveRun {
        ActiveRun {
            steps: statuses
                .iter()
                .enumerate()
                .map(|(index, status)| StepProgress {
                    index: index as u32,
                    title: format!("Step {}", index + 1),
                    status: *status,
                    step_type: "run".into(),
                    error: None,
                    note: None,
                    output: None,
                })
                .collect(),
            ..ActiveRun::default()
        }
    }

    fn text(statuses: &[StepStatus]) -> Option<String> {
        JobStep::of(&run(statuses)).map(|step| step.text(&Translator::default()))
    }

    #[test]
    fn it_is_the_step_that_runs_then_the_next_one_then_the_last() {
        use StepStatus::{Completed, Pending, Running};
        assert_eq!(
            text(&[Completed, Running, Pending, Pending]).as_deref(),
            Some("2/4 - Step 2")
        );
        assert_eq!(
            text(&[Completed, Completed, Pending]).as_deref(),
            Some("3/3 - Step 3")
        );
        assert_eq!(
            text(&[Completed, Completed]).as_deref(),
            Some("2/2 - Step 2")
        );
        assert_eq!(text(&[]), None);
    }
}
