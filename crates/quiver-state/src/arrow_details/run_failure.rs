use crate::domain::{LastReturn, Outcome, StepProgress, StepStatus};

const PROGRAM: &str = "run";

fn failed_step(last: &LastReturn) -> Option<&StepProgress> {
    if last.outcome != Outcome::Failed {
        return None;
    }
    let mut steps = last.steps.iter();
    steps
        .find(|step| step.status == StepStatus::Failed)
        .or(last.steps.last())
}

pub fn error_of(last: &LastReturn) -> Option<String> {
    let error = failed_step(last)?.error.clone();
    error.filter(|error| !error.is_empty())
}

pub fn has_failed_program(last: &LastReturn) -> bool {
    failed_step(last).is_some_and(|step| step.step_type == PROGRAM)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_steps, StepStatus as S};

    #[test]
    fn a_failed_run_gives_the_error_of_the_step_that_failed() {
        for (outcome, statuses, place, expected) in [
            (
                Outcome::Failed,
                &[S::Completed, S::Failed][..],
                1,
                Some("no"),
            ),
            (Outcome::Failed, &[S::Failed, S::Pending], 0, Some("no")),
            (
                Outcome::Failed,
                &[S::Completed, S::Completed],
                1,
                Some("no"),
            ),
            (Outcome::Failed, &[S::Failed, S::Pending], 1, None),
            (Outcome::Success, &[S::Completed, S::Failed], 1, None),
            (Outcome::Cancelled, &[S::Failed], 0, None),
        ] {
            let mut steps = example_steps(statuses);
            steps[place].error = Some("no".into());
            let last = LastReturn {
                outcome,
                steps,
                ..LastReturn::default()
            };
            assert_eq!(error_of(&last).as_deref(), expected, "{statuses:?} {place}");
        }
        let without_steps = LastReturn {
            outcome: Outcome::Failed,
            ..LastReturn::default()
        };
        assert_eq!(error_of(&without_steps), None);
    }

    #[test]
    fn only_a_program_has_printed_why_it_failed() {
        for (step_type, outcome, expected) in [
            ("run", Outcome::Failed, true),
            ("fetch", Outcome::Failed, false),
            ("run", Outcome::Cancelled, false),
        ] {
            let mut steps = example_steps(&[S::Completed, S::Failed]);
            steps[1].step_type = step_type.into();
            let last = LastReturn {
                outcome,
                steps,
                ..LastReturn::default()
            };
            assert_eq!(
                has_failed_program(&last),
                expected,
                "{step_type} {outcome:?}"
            );
        }
    }
}
