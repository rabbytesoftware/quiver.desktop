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
        last_job: &LastJob::Unknown,
        failed_run: None,
    }
}

fn unchecked() -> UpdateRows {
    UpdateRows {
        installed: Some("stable-26.5".into()),
        available: AvailableVersion::Unknown,
        problem: None,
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
    let ahead = AvailableVersion::Ahead("stable-26.6".into());
    for (available, wanted) in [
        (None, AvailableVersion::UpToDate),
        (Some("stable-26.6"), ahead),
        (Some("stable-26.5"), AvailableVersion::UpToDate),
        (Some("v26.5"), AvailableVersion::UpToDate),
        (
            Some("github.com/a/b@stable-26.5"),
            AvailableVersion::UpToDate,
        ),
    ] {
        let rows = update_rows(&UpdateFacts {
            available,
            is_checked: true,
            ..facts()
        });
        let wanted = UpdateRows {
            available: wanted,
            ..unchecked()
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
            ..unchecked()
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
        ..unchecked()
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
            problem: Some("nope".into()),
            retry,
            ..unchecked()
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
    assert_eq!(update_rows(&failed).problem, Some("exit 1".into()));
    let updating = UpdateFacts {
        state: ArrowState::Updating,
        ..failed
    };
    assert_eq!(update_rows(&updating).problem, None);
}

#[test]
fn what_is_available_is_unknown_until_a_check_succeeded() {
    let refused = failure(None);
    for (is_checked, check_error, wanted) in [
        (false, None, AvailableVersion::Unknown),
        (false, Some(&refused), AvailableVersion::Unknown),
        (true, None, AvailableVersion::UpToDate),
    ] {
        let rows = update_rows(&UpdateFacts {
            is_checked,
            check_error,
            ..facts()
        });
        assert_eq!(rows.available, wanted);
    }
}

#[test]
fn the_answer_comes_before_the_job_and_the_job_before_the_last_run() {
    let mut steps = example_steps(&[StepStatus::Failed]);
    steps[0].error = Some("exit 1".into());
    let run = LastReturn {
        outcome: Outcome::Failed,
        steps,
        ..LastReturn::default()
    };
    let answer = failure(None);
    let job = |target: &str| LastJob::Failed {
        id: "1".into(),
        target: target.into(),
        reason: "wrong checksum".into(),
    };
    for (update_error, last_job, is_update_sent, wanted) in [
        (Some(&answer), job("stable-26.6"), false, Some("nope")),
        (None, job("stable-26.6"), false, Some("wrong checksum")),
        (None, job("stable-26.6"), true, None),
        (None, job("stable-26.5"), false, None),
        (None, LastJob::NothingToTell, false, None),
        (None, LastJob::Unknown, false, Some("exit 1")),
    ] {
        let rows = update_rows(&UpdateFacts {
            update_error,
            last_job: &last_job,
            is_update_sent,
            failed_run: Some(&run),
            ..facts()
        });
        assert_eq!(rows.problem.as_deref(), wanted, "{last_job:?}");
    }
}
