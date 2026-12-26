use super::*;

#[test]
fn the_run_of_a_job_first_heard_when_it_had_failed_is_not_the_older_one() {
    let answer = Ok(StartAnswer::Sent);
    for (is_heard_first, is_read_first) in [(true, false), (false, false), (false, true)] {
        let mut card = shown_card();
        card.hears(vec![]);
        card.begin_update();
        if is_heard_first {
            card.hears(vec![failed_job(1)]);
        }
        if is_read_first {
            card.read_anew(detail("a1", Some(failed_run("1"))));
        }
        card.answered(&answer);
        card.hears(vec![failed_job(1)]);
        card.read_anew(detail("a1", Some(failed_run("1"))));
        card.hears(vec![]);
        assert_eq!(
            problem(&card),
            Some("exit 1".into()),
            "{is_heard_first} {is_read_first}"
        );
    }
}

#[test]
fn a_run_is_over_once_the_row_moved_and_stays_so_without_its_job() {
    for (commit, last, wanted) in [
        ("a1", "1", Some("exit 1".to_owned())),
        ("b2", "1", None),
        ("b2", "2", Some("exit 1".to_owned())),
    ] {
        let mut card = shown_card();
        card.read_anew(detail("a1", Some(failed_run("1"))));
        for _ in 0..2 {
            card.read_anew(detail(commit, Some(failed_run(last))));
        }
        assert_eq!(problem(&card), wanted, "{commit} {last}");
    }
}

#[test]
fn a_run_is_over_with_its_job_when_the_row_was_installed_later() {
    let ended = |at: &str| DownloadJob {
        finished_at: Some(at.into()),
        ..failed_job(1)
    };
    for (at, wanted) in [
        ("2026-12-24T10:00:00Z", None),
        ("2026-12-24T12:00:00Z", Some("exit 1".to_owned())),
    ] {
        let mut card = shown_card();
        card.hears(vec![ended(at)]);
        card.read_anew(ArrowDetail {
            installed_at: Some("2026-12-24T11:00:00Z".into()),
            ..detail("a1", Some(failed_run("1")))
        });
        card.hears(vec![]);
        assert_eq!(problem(&card), wanted, "{at}");
    }
}

#[test]
fn only_a_run_the_row_told_of_before_the_click_is_the_older_one() {
    let sent = Ok(StartAnswer::Sent);
    let replaced = Err(Error::Replaced {
        namespace: ROW.into(),
    });
    for (answer, is_asked_before, is_known, is_told) in [
        (&sent, true, false, true),
        (&sent, false, true, false),
        (&sent, false, false, true),
        (&replaced, true, true, true),
    ] {
        let mut card = shown_card();
        let before = card.reads.begin();
        let run = || Some(failed_run("1"));
        card.entry.as_mut().unwrap().last_return = run().filter(|_| is_known);
        card.begin_update();
        let number = match is_asked_before {
            true => before,
            false => card.reads.begin(),
        };
        card.answered(answer);
        card.read(number, Some(detail("a1", run())));
        card.read_anew(detail("a1", run()));
        assert_eq!(
            problem(&card).is_some(),
            is_told,
            "{is_asked_before} {is_known}"
        );
    }
}

#[test]
fn a_newer_job_ends_the_run_of_an_older_one_also_when_it_made_none() {
    for (last, wanted) in [("1", None), ("2", Some("exit 1".to_owned()))] {
        for is_read_before in [true, false] {
            let mut card = shown_card();
            card.hears(vec![]);
            if is_read_before {
                card.read_anew(detail("a1", Some(failed_run("1"))));
            }
            card.hears(vec![failed_job(2)]);
            card.read_anew(detail("a1", Some(failed_run(last))));
            card.hears(vec![]);
            assert_eq!(problem(&card), wanted, "{last} {is_read_before}");
        }
    }
}

#[test]
fn a_run_without_a_job_is_over_only_when_it_was_there_before_the_newer_job() {
    let of_no_job = |execution: &str| LastReturn {
        execution_id: Some(execution.into()),
        job_id: None,
        ..failed_run("1")
    };
    for (known, later, wanted) in [
        (Some("a"), "a", None),
        (Some("a"), "b", Some("exit 1".to_owned())),
        (None, "b", Some("exit 1".to_owned())),
    ] {
        let mut card = shown_card();
        card.hears(vec![]);
        card.read_anew(detail("a1", known.map(of_no_job)));
        card.hears(vec![failed_job(2)]);
        card.hears(vec![]);
        for _ in 0..2 {
            card.read_anew(detail("a1", Some(of_no_job(later))));
            assert_eq!(problem(&card), wanted, "{known:?} {later}");
        }
    }
}

#[test]
fn the_first_hearing_of_the_queue_tells_nothing_of_a_run_without_a_job() {
    let run = LastReturn {
        job_id: None,
        ..failed_run("1")
    };
    let mut card = shown_card();
    card.read_anew(detail("a1", Some(run)));
    card.hears(vec![failed_job(2)]);
    card.hears(vec![]);
    assert_eq!(problem(&card), Some("exit 1".into()));
}
