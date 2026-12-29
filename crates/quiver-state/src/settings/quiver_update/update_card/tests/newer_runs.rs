use super::*;
use crate::core_api::ApiError;

fn hears_nothing_new(card: &mut UpdateCard) {
    card.hear(&BTreeSet::new(), &HostDownloads::default());
}

fn updates(card: &mut UpdateCard) {
    let run = ActiveRun {
        method: "_update".into(),
        ..ActiveRun::default()
    };
    let updating = entry(ArrowState::Updating, "v1").map(|entry| ArrowEntry {
        active_run: Some(run),
        ..entry
    });
    for entry in [updating, entry(ArrowState::Ready, "v1")] {
        card.show(entry);
        hears_nothing_new(card);
    }
}

#[test]
fn a_newer_run_ends_the_failure_of_the_one_before() {
    for (last, wanted) in [("1", None), ("2", Some("exit 1".to_owned()))] {
        let mut card = shown_card();
        card.read_anew(detail("a1", Some(failed_run("1"))));
        updates(&mut card);
        card.read_anew(detail("a1", Some(failed_run(last))));
        hears_nothing_new(&mut card);
        assert_eq!(problem(&card), wanted, "{last}");
    }
}

#[test]
fn a_run_is_over_once_the_row_moved_and_stays_so() {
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
        hears_nothing_new(&mut card);
        assert_eq!(problem(&card), wanted, "{commit} {last}");
    }
}

#[test]
fn only_a_run_the_row_told_of_before_the_click_is_the_older_one() {
    let sent = Ok(StartAnswer::Sent);
    let replaced = Err(Error::Replaced {
        namespace: "github.com/acme/app@v1".into(),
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
        hears_nothing_new(&mut card);
        let is_told_now = problem(&card).is_some();
        assert_eq!(is_told_now, is_told, "{is_asked_before} {is_known}");
    }
}

#[test]
fn a_run_that_began_overtakes_a_lost_answer_and_no_refusal() {
    let api = |status| Error::Api(ApiError::new("no answer", status));
    for (error, is_kept) in [(api(0), false), (api(422), true), (api(502), true)] {
        let mut card = shown_card();
        card.begin_update();
        let lost = Err(error);
        assert!(!card.is_overtaken(&lost));
        updates(&mut card);
        assert_eq!(card.is_overtaken(&lost), !is_kept);
    }
}

#[test]
fn a_failed_check_is_over_with_a_newer_run_of_the_row() {
    let mut card = shown_card();
    card.check_failed();
    hears_nothing_new(&mut card);
    assert!(card.has_check_failed);
    updates(&mut card);
    assert!(!card.has_check_failed);
}
