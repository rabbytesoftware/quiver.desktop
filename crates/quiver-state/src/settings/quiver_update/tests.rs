use super::*;
use crate::domain::{example_steps, LastReturn, Outcome, StepStatus};

fn installed() -> Release {
    Release::named("stable-26.5")
}

fn facts<'a>(
    installed: &'a Release,
    reads: &'a RowReads,
) -> UpdateFacts<'a> {
    UpdateFacts {
        installed,
        available: None,
        state: ArrowState::Ready,
        is_checked: false,
        is_update_sent: false,
        is_check_sent: false,
        update_error: None,
        check_error: None,
        reads,
        newest_job: &NewestJob::NoneOfTheRow,
        failed_run: None,
    }
}

fn read(row: ReadRow) -> RowReads {
    let mut reads = RowReads::default();
    reads.answered(Some(row), None);
    reads
}

fn failed_update() -> FailedUpdate {
    FailedUpdate {
        job: "1".into(),
        finished_at: None,
        reason: "wrong checksum".into(),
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
            available: available.map(Release::named).as_ref(),
            is_checked: true,
            ..facts(&installed(), &RowReads::default())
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
    let (installed, reads) = (installed(), RowReads::default());
    let running = UpdateFacts {
        state: ArrowState::Updating,
        ..facts(&installed, &reads)
    };
    let sent = UpdateFacts {
        is_update_sent: true,
        ..facts(&installed, &reads)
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
        ..facts(&installed(), &RowReads::default())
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
            ..facts(&installed(), &RowReads::default())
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
    let (installed, reads) = (installed(), RowReads::default());
    let failed = UpdateFacts {
        failed_run: Some(&run),
        ..facts(&installed, &reads)
    };
    assert_eq!(update_rows(&failed).problem, Some("exit 1".into()));
    let updating = UpdateFacts {
        state: ArrowState::Updating,
        ..failed
    };
    assert_eq!(update_rows(&updating).problem, None);
}

#[test]
fn what_is_available_is_unknown_until_the_last_check_succeeded() {
    let refused = failure(None);
    for (is_checked, check_error, wanted) in [
        (false, None, AvailableVersion::Unknown),
        (false, Some(&refused), AvailableVersion::Unknown),
        (true, Some(&refused), AvailableVersion::Unknown),
        (true, None, AvailableVersion::UpToDate),
    ] {
        let rows = update_rows(&UpdateFacts {
            is_checked,
            check_error,
            ..facts(&installed(), &RowReads::default())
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
    let job = || NewestJob::UpdateFailed(failed_update());
    let reads = read(ReadRow::default());
    for (update_error, newest_job, is_update_sent, wanted) in [
        (Some(&answer), job(), false, Some("nope")),
        (None, job(), false, Some("wrong checksum")),
        (None, job(), true, None),
        (None, NewestJob::NothingToTell, false, None),
        (None, NewestJob::NoneOfTheRow, false, Some("exit 1")),
    ] {
        let rows = update_rows(&UpdateFacts {
            update_error,
            newest_job: &newest_job,
            is_update_sent,
            failed_run: Some(&run),
            ..facts(&installed(), &reads)
        });
        assert_eq!(rows.problem.as_deref(), wanted, "{newest_job:?}");
    }
}

#[test]
fn a_failed_job_is_told_once_the_row_was_asked_and_until_it_was_updated_since() {
    let at = |commit: &str| ReadRow {
        commit: commit.into(),
        ..ReadRow::default()
    };
    let told = Some("wrong checksum");
    for (answers, wanted) in [
        (vec![], None),
        (vec![None], told),
        (vec![Some(at("a1"))], told),
        (vec![Some(at("a1")), Some(at("a1"))], told),
        (vec![Some(at("a1")), Some(at("b2"))], None),
    ] {
        let (newest_job, mut reads) = (failed_update(), RowReads::default());
        for answer in answers.clone() {
            reads.answered(answer, Some(&newest_job));
        }
        let rows = update_rows(&UpdateFacts {
            newest_job: &NewestJob::UpdateFailed(newest_job),
            ..facts(&installed(), &reads)
        });
        assert_eq!(rows.problem.as_deref(), wanted, "{answers:?}");
    }
}

#[test]
fn up_to_date_never_stands_above_an_old_failure() {
    let reads = read(ReadRow::default());
    for (newest_job, wanted) in [
        (NewestJob::NothingToTell, AvailableVersion::UpToDate),
        (
            NewestJob::UpdateFailed(failed_update()),
            AvailableVersion::Unknown,
        ),
    ] {
        let rows = update_rows(&UpdateFacts {
            newest_job: &newest_job,
            is_checked: true,
            ..facts(&installed(), &reads)
        });
        assert_eq!(rows.available, wanted, "{newest_job:?}");
    }
}

#[test]
fn a_tag_that_moves_is_ahead_when_its_commit_is_another_one() {
    let nightly = |commit| Release::at("nightly-latest", commit);
    let ahead = || AvailableVersion::Ahead("nightly-latest".into());
    for (installed, available, wanted) in [
        (nightly("a1"), nightly("b2"), ahead()),
        (nightly(""), nightly("b2"), ahead()),
        (nightly("b2"), nightly("b2"), AvailableVersion::UpToDate),
    ] {
        let rows = update_rows(&UpdateFacts {
            available: Some(&available),
            is_checked: true,
            ..facts(&installed, &RowReads::default())
        });
        assert_eq!(rows.available, wanted, "{installed:?} {available:?}");
    }
}
