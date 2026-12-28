use super::*;
use crate::core_api::ApiError;

#[test]
fn an_older_job_that_surfaces_is_no_newer_one() {
    let at = |id: usize, queued_at: &str| DownloadJob {
        queued_at: queued_at.into(),
        ..failed_job(id)
    };
    let first = || at(1, "2026-12-24T10:00:00Z");
    let second = || at(2, "2026-12-24T10:00:00.5Z");
    for between in [vec![first()], vec![]] {
        let mut card = shown_card();
        card.read_anew(detail("a1", None));
        card.hears(vec![first(), second()]);
        card.hears(vec![first()]);
        assert_eq!(problem(&card), None, "of a job that has left the queue");
        card.begin_update();
        card.hears(between);
        card.hears(vec![first()]);
        assert_eq!(problem(&card), None);
        card.answered(&Err(Error::HostChanged));
        card.hears(vec![first()]);
        assert_eq!(problem(&card), None);
        card.hears(vec![first(), at(3, "2026-12-24T10:00:01Z")]);
        assert_eq!(problem(&card), Some("wrong checksum".into()));
    }
}

#[test]
fn a_job_that_is_there_overtakes_a_lost_answer_and_no_refusal() {
    let api = |status| Error::Api(ApiError::new("no answer", status));
    for (error, is_kept) in [(api(0), false), (api(422), true), (api(502), true)] {
        let mut card = shown_card();
        card.hears(vec![]);
        card.begin_update();
        card.hears(vec![job(1, ROW)]);
        assert_eq!(card.is_overtaken(&Err(error)), !is_kept);
    }
}

#[test]
fn a_failed_check_is_over_with_a_newer_job_of_the_row_and_of_no_other() {
    for (jobs, is_kept) in [
        (vec![job(1, ROW)], true),
        (vec![job(1, ROW), job(2, "github.com/acme/other@v1")], true),
        (vec![job(1, ROW), job(2, ROW)], false),
        (vec![], true),
    ] {
        let mut card = shown_card();
        card.hears(vec![job(1, ROW)]);
        card.check_failed();
        card.hears(jobs.clone());
        assert_eq!(card.has_check_failed, is_kept, "{jobs:?}");
    }
}

#[test]
fn an_answer_that_was_lost_says_nothing_once_the_job_is_there() {
    let checksum = || Some("wrong checksum".to_owned());
    for (before, after, wanted) in [
        (vec![], vec![], None),
        (vec![job(1, ROW)], vec![failed_job(1)], checksum()),
        (vec![failed_job(1)], vec![failed_job(1)], checksum()),
        (vec![], vec![failed_job(1)], checksum()),
    ] {
        let mut card = shown_card();
        card.read_anew(detail("a1", None));
        card.hears(vec![]);
        card.begin_update();
        card.hears(before.clone());
        card.answered(&Err(Error::HostChanged));
        card.hears(after.clone());
        assert_eq!(problem(&card), wanted, "{before:?} {after:?}");
    }
}

#[test]
fn a_job_is_newer_though_the_clock_of_core_went_back() {
    let mut card = shown_card();
    card.read_anew(detail("a1", None));
    card.hears(vec![failed_job(2)]);
    card.check_failed();
    card.hears(vec![failed_job(2), job(1, ROW)]);
    assert_eq!(problem(&card), None);
    card.hears(vec![failed_job(2), failed_job(1)]);
    assert_eq!(card.newest_job.failed_update().unwrap().job, "1");
}

#[test]
fn a_job_that_fails_after_the_newer_one_has_left_is_told() {
    for between in [vec![], vec![vec![job(1, ROW)]]] {
        let mut card = shown_card();
        card.read_anew(detail("a1", None));
        card.hears(vec![job(1, ROW), job(2, ROW)]);
        for jobs in between {
            card.hears(jobs);
        }
        card.hears(vec![failed_job(1)]);
        assert_eq!(problem(&card), Some("wrong checksum".into()));
    }
}
