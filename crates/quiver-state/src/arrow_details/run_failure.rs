use super::last_line::last_line;
use crate::domain::{LastReturn, Outcome, StepStatus};

pub fn reason_of(last: &LastReturn) -> Option<String> {
    if last.outcome != Outcome::Failed {
        return None;
    }
    let failed = last
        .steps
        .iter()
        .find(|step| step.status == StepStatus::Failed)
        .or(last.steps.last())?;
    let printed = failed.output.as_deref().and_then(last_line);
    printed.or_else(|| failed.error.clone().filter(|error| !error.is_empty()))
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
            assert_eq!(
                reason_of(&last).as_deref(),
                expected,
                "{statuses:?} {place}"
            );
        }
        let without_steps = LastReturn {
            outcome: Outcome::Failed,
            ..LastReturn::default()
        };
        assert_eq!(reason_of(&without_steps), None);
    }

    #[test]
    fn the_reason_is_what_the_step_printed_last_or_else_its_error() {
        const ERROR: &str = "run: process exited with non-zero code: 7";
        for (output, expected) in [
            (
                Some("starting\n\u{1b}[31mport 8080 is taken\u{1b}[0m\n\n"),
                "port 8080 is taken",
            ),
            (Some("10%\rdisk full\n"), "disk full"),
            (Some("\n \n\u{1b}[0m\n"), ERROR),
            (None, ERROR),
        ] {
            let mut steps = example_steps(&[S::Completed, S::Failed]);
            steps[1].error = Some(ERROR.into());
            steps[1].output = output.map(Into::into);
            let last = LastReturn {
                outcome: Outcome::Failed,
                steps,
                ..LastReturn::default()
            };
            assert_eq!(reason_of(&last).as_deref(), Some(expected), "{output:?}");
        }
    }
}
