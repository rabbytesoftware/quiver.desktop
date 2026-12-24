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
fn a_run_first_read_after_the_click_is_the_older_one() {
    let sent = Ok(StartAnswer::Sent);
    let question = Err(Error::Replaced {
        namespace: ROW.into(),
    });
    for (answer, state, is_told) in [
        (&sent, ArrowState::Ready, false),
        (&sent, ArrowState::Updating, true),
        (&question, ArrowState::Ready, true),
    ] {
        for is_read_first in [true, false] {
            let mut card = shown_card();
            card.begin_update();
            let read = |card: &mut UpdateCard| {
                card.read_anew(detail("a1", Some(failed_run("1"))));
            };
            if is_read_first && state == ArrowState::Ready {
                read(&mut card);
            }
            card.answered(answer);
            card.show(entry(state, "v1"));
            card.show(entry(ArrowState::Ready, "v1"));
            read(&mut card);
            assert_eq!(problem(&card).is_some(), is_told, "{answer:?} {state:?}");
        }
    }
}
