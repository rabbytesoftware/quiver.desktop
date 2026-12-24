use super::*;
use crate::domain::{example_steps, LastReturn, Outcome, StepStatus};

fn facts() -> UpdateFacts<'static> {
    UpdateFacts {
        installed: "stable-26.5",
        available: None,
        state: ArrowState::Ready,
        is_checked: false,
        is_update_sent: false,
        is_check_sent: false,
        update_error: None,
        check_error: None,
        failed_run: None,
    }
}

fn up_to_date() -> UpdateRows {
    UpdateRows {
        installed: Some("stable-26.5".into()),
        available: None,
        note: UpdateNote::None,
        retry: None,
        can_check: true,
        can_update: true,
    }
}

fn failure(status: Option<u16>) -> ActionFailure {
    ActionFailure {
        status,
        message: "nope".into(),
    }
}

#[test]
fn only_a_failure_that_may_pass_is_worth_another_try() {
    for (status, wanted) in [
        (None, true),
        (Some(429), true),
        (Some(503), true),
        (Some(422), false),
        (Some(404), false),
    ] {
        assert_eq!(is_retryable(&failure(status)), wanted, "{status:?}");
    }
}

#[test]
fn a_release_counts_as_available_only_when_it_is_another_one() {
    for (available, wanted) in [
        (None, None),
        (Some("stable-26.6"), Some("stable-26.6")),
        (Some("stable-26.5"), None),
        (Some("v26.5"), None),
        (Some("github.com/a/b@stable-26.5"), None),
    ] {
        let rows = update_rows(&UpdateFacts {
            available,
            ..facts()
        });
        let wanted = UpdateRows {
            available: wanted.map(Into::into),
            ..up_to_date()
        };
        assert_eq!(rows, wanted, "{available:?}");
    }
}

#[test]
fn nothing_can_be_pressed_while_it_updates() {
    let running = UpdateFacts {
        state: ArrowState::Updating,
        ..facts()
    };
    let sent = UpdateFacts {
        is_update_sent: true,
        ..facts()
    };
    for facts in [running, sent] {
        let wanted = UpdateRows {
            can_check: false,
            can_update: false,
            ..up_to_date()
        };
        assert_eq!(update_rows(&facts), wanted);
    }
}

#[test]
fn a_check_locks_only_the_check() {
    let rows = update_rows(&UpdateFacts {
        is_check_sent: true,
        ..facts()
    });
    let wanted = UpdateRows {
        can_check: false,
        ..up_to_date()
    };
    assert_eq!(rows, wanted);
}

#[test]
fn retry_repeats_what_failed() {
    let (busy, refused) = (failure(Some(500)), failure(Some(422)));
    for (update_error, check_error, retry) in [
        (Some(&busy), None, Some(UpdateStep::Update)),
        (None, Some(&busy), Some(UpdateStep::Check)),
        (Some(&busy), Some(&busy), Some(UpdateStep::Update)),
        (Some(&refused), None, None),
        (None, Some(&refused), None),
    ] {
        let rows = update_rows(&UpdateFacts {
            update_error,
            check_error,
            ..facts()
        });
        let wanted = UpdateRows {
            note: UpdateNote::Failure("nope".into()),
            retry,
            ..up_to_date()
        };
        assert_eq!(rows, wanted);
    }
}

#[test]
fn a_run_that_failed_is_told_once_nothing_else_goes_on() {
    let mut steps = example_steps(&[StepStatus::Failed]);
    steps[0].error = Some("exit 1".into());
    let run = LastReturn {
        outcome: Outcome::Failed,
        steps,
        ..LastReturn::default()
    };
    let failed = UpdateFacts {
        failed_run: Some(&run),
        ..facts()
    };
    let note = UpdateNote::FailedRun(Some("exit 1".into()));
    assert_eq!(update_rows(&failed).note, note);
    let updating = UpdateFacts {
        state: ArrowState::Updating,
        ..failed
    };
    assert_eq!(update_rows(&updating).note, UpdateNote::None);
}

#[test]
fn it_says_up_to_date_only_after_a_check_that_found_nothing() {
    for (is_checked, available, wanted) in [
        (false, None, UpdateNote::None),
        (true, None, UpdateNote::UpToDate),
        (true, Some("stable-26.6"), UpdateNote::None),
    ] {
        let rows = update_rows(&UpdateFacts {
            is_checked,
            available,
            ..facts()
        });
        assert_eq!(rows.note, wanted);
    }
}
