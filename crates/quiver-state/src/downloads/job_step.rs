use crate::arrow_details::steps::{StepKind, StepTitle};
use crate::domain::{ActiveRun, StepProgress, StepStatus};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobStep {
    pub number: usize,
    pub total: usize,
    pub title: StepTitle,
}

fn title_of(step: &StepProgress) -> StepTitle {
    StepTitle::own(&step.title).unwrap_or(StepTitle::Kind(StepKind::named(&step.step_type)))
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
            title: title_of(run.steps.get(index)?),
        })
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let params = Params::new()
            .with("index", self.number)
            .with("total", self.total)
            .with("title", self.title.read(tr));
        tr.t_with(downloads::STEP, &params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::example_steps;

    fn run(statuses: &[StepStatus]) -> ActiveRun {
        ActiveRun {
            steps: example_steps(statuses),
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

    #[test]
    fn a_step_without_a_title_is_called_by_what_its_kind_does() {
        for (title, step_type, expected) in [
            ("Copying", "run", StepTitle::Own("Copying".into())),
            ("", "run", StepTitle::Kind(StepKind::Run)),
            ("  ", "fetch", StepTitle::Kind(StepKind::Fetch)),
            ("", "signal", StepTitle::Kind(StepKind::Signal)),
            ("", "mount", StepTitle::Kind(StepKind::Other)),
        ] {
            let mut run = run(&[StepStatus::Running]);
            run.steps[0].title = title.into();
            run.steps[0].step_type = step_type.into();
            let expected = JobStep {
                number: 1,
                total: 1,
                title: expected,
            };
            assert_eq!(JobStep::of(&run), Some(expected), "{title:?} {step_type}");
        }
        let untitled = JobStep {
            number: 1,
            total: 2,
            title: StepTitle::Kind(StepKind::Fetch),
        };
        let text = untitled.text(&Translator::default());
        assert_eq!(text, "1/2 - Downloads a file.");
    }
}
