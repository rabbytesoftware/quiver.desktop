use std::collections::BTreeMap;

use crate::arrow_details::run_failure::{error_of, has_failed_program};
use crate::domain::LastReturn;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrintedLines {
    by_run: BTreeMap<String, Option<String>>,
}

impl PrintedLines {
    pub(super) fn note(
        &mut self,
        run: &str,
        line: Option<String>,
    ) {
        self.by_run.insert(run.into(), line);
    }

    pub fn is_to_read(
        &self,
        last: &LastReturn,
    ) -> bool {
        let is_unread = |run: &String| !self.by_run.contains_key(run);
        has_failed_program(last) && last.execution_id.as_ref().is_some_and(is_unread)
    }

    pub fn reason_of(
        &self,
        last: &LastReturn,
    ) -> Option<String> {
        let run = last.execution_id.as_ref();
        let printed = run.and_then(|run| self.by_run.get(run)?.clone());
        printed.or_else(|| error_of(last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_step, Outcome, StepProgress, StepStatus};

    fn failed(
        execution_id: Option<&str>,
        step_type: &str,
    ) -> LastReturn {
        LastReturn {
            execution_id: execution_id.map(Into::into),
            outcome: Outcome::Failed,
            steps: vec![StepProgress {
                step_type: step_type.into(),
                error: Some("exit status 1".into()),
                ..example_step(0, "Unpacking", StepStatus::Failed)
            }],
            ..LastReturn::default()
        }
    }

    #[test]
    fn what_a_program_printed_is_read_once_and_only_for_a_run_that_has_a_name() {
        let mut printed = PrintedLines::default();
        let is_to_read = |printed: &PrintedLines| {
            let runs = [
                failed(Some("1"), "run"),
                failed(Some("1"), "fetch"),
                failed(None, "run"),
            ];
            runs.map(|run| printed.is_to_read(&run))
        };
        assert_eq!(is_to_read(&printed), [true, false, false]);
        printed.note("1", None);
        assert_eq!(is_to_read(&printed), [false; 3]);
    }

    #[test]
    fn the_reason_is_what_the_program_printed_last_or_else_the_error_of_the_step() {
        let mut printed = PrintedLines::default();
        let reason = |printed: &PrintedLines| printed.reason_of(&failed(Some("1"), "run"));
        assert_eq!(reason(&printed).as_deref(), Some("exit status 1"));
        printed.note("1", None);
        assert_eq!(reason(&printed).as_deref(), Some("exit status 1"));
        printed.note("1", Some("No space left".into()));
        assert_eq!(reason(&printed).as_deref(), Some("No space left"));
        assert_eq!(printed.reason_of(&LastReturn::default()), None);
    }
}
