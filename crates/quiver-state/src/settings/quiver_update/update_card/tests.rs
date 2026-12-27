use super::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
use crate::consent::ConsentQuestion;
use crate::domain::{
    example_steps, AvailableVersion, DownloadFailure, DownloadJob, DownloadStage, DownloadVerb,
    StepStatus,
};
use crate::library::fixtures::plain;
use crate::settings::AvailableVersion as Said;

mod card_with_queue;
mod newer_jobs;
mod older_runs;

use self::card_with_queue::CardWithQueue;

fn failure() -> ActionFailure {
    ActionFailure {
        status: None,
        message: "nope".into(),
    }
}

fn entry(
    state: ArrowState,
    version: &str,
) -> Option<ArrowEntry> {
    Some(ArrowEntry {
        state,
        version: version.into(),
        ..plain("github.com/acme/app@v1")
    })
}

const ROW: &str = "github.com/acme/app@v1";

impl UpdateCard {
    fn read_anew(
        &mut self,
        detail: ArrowDetail,
    ) {
        let number = self.reads.begin();
        self.read(number, Some(detail));
    }
}

fn detail(
    commit: &str,
    last_return: Option<LastReturn>,
) -> ArrowDetail {
    ArrowDetail {
        installed_commit: commit.into(),
        last_return,
        ..ArrowDetail::default()
    }
}

fn job(
    number: usize,
    namespace: &str,
) -> DownloadJob {
    DownloadJob {
        id: number.to_string(),
        namespace: namespace.into(),
        queued_at: format!("2026-12-24T10:0{number}:00Z"),
        ..DownloadJob::default()
    }
}

fn failed_run(job: &str) -> LastReturn {
    let mut steps = example_steps(&[StepStatus::Failed]);
    steps[0].error = Some("exit 1".into());
    LastReturn {
        execution_id: Some(format!("run of {job}")),
        job_id: Some(job.into()),
        method: "_update".into(),
        outcome: Outcome::Failed,
        steps,
        ..LastReturn::default()
    }
}

fn shown_card() -> CardWithQueue {
    let mut card = CardWithQueue::default();
    card.show(entry(ArrowState::Ready, "v1"));
    card
}

fn problem(card: &UpdateCard) -> Option<String> {
    card.rows().unwrap().problem
}

fn failed_job(number: usize) -> DownloadJob {
    DownloadJob {
        verb: DownloadVerb::Update,
        stage: DownloadStage::Failed,
        failure: Some(DownloadFailure {
            message: "wrong checksum".into(),
            ..DownloadFailure::default()
        }),
        ..job(number, ROW)
    }
}

fn card_with_errors() -> UpdateCard {
    UpdateCard {
        update_error: Some(failure()),
        check_error: Some(failure()),
        ..UpdateCard::default()
    }
}

fn has_errors(card: &UpdateCard) -> bool {
    card.update_error.is_some()
}

#[test]
fn the_last_run_is_read_again_only_when_the_version_or_its_state_changes() {
    let mut card = UpdateCard::default();
    let read = Some("github.com/acme/app@v1".to_owned());
    for (entry, wanted) in [
        (None, None),
        (entry(ArrowState::Ready, "v1"), read.clone()),
        (entry(ArrowState::Ready, "v1"), None),
        (entry(ArrowState::Updating, "v1"), read.clone()),
        (entry(ArrowState::Ready, "v2"), read),
    ] {
        assert_eq!(card.show(entry), wanted);
    }
}

#[test]
fn an_update_that_failed_is_told_unless_core_lost_the_arrow() {
    use ArrowState::{Detached, Ready};
    for (method, outcome, state, is_told) in [
        ("_update", Outcome::Failed, Ready, true),
        ("_install", Outcome::Failed, Ready, false),
        ("_update", Outcome::Failed, Detached, false),
        ("_update", Outcome::Success, Ready, false),
        ("_update", Outcome::Cancelled, Ready, false),
        ("_update", Outcome::Unknown, Ready, false),
    ] {
        let mut card = UpdateCard {
            entry: entry(state, "v1"),
            ..UpdateCard::default()
        };
        let last = LastReturn {
            method: method.into(),
            outcome,
            ..failed_run("1")
        };
        card.read_anew(detail("", Some(last)));
        let told = card.rows().unwrap().problem.is_some();
        assert_eq!(told, is_told, "{method} {outcome:?} {state:?}");
    }
}

#[test]
fn a_check_forgets_what_failed_and_an_update_hides_it() {
    let failed = UpdateCard {
        update_error: Some(failure()),
        check_error: Some(failure()),
        ..UpdateCard::default()
    };
    let (mut updating, mut checking) = (failed.clone(), failed.clone());
    updating.begin_update();
    checking.begin_check();
    let sent = UpdateCard {
        is_update_sent: true,
        ..failed
    };
    assert_eq!(updating, sent);
    let sent = UpdateCard {
        is_check_sent: true,
        ..UpdateCard::default()
    };
    assert_eq!(checking, sent);
}

#[test]
fn an_older_failure_is_over_only_when_an_update_has_begun_or_told_something_else() {
    let question = || ConsentQuestion {
        arrow: "Quiver Core".into(),
        action: Action::Update,
        groups: Vec::new(),
        permissions: Vec::new(),
    };
    for (answer, update_error, check_error) in [
        (Ok(StartAnswer::Sent), None, None),
        (Ok(StartAnswer::UnderWay), None, None),
        (Ok(StartAnswer::UpToDate), None, None),
        (
            Ok(StartAnswer::AskConsent(question())),
            Some(failure()),
            Some(failure()),
        ),
        (
            Err(Error::Replaced {
                namespace: "github.com/acme/app@v1".into(),
            }),
            Some(failure()),
            Some(failure()),
        ),
        (
            Err(Error::HostChanged),
            Some(ActionFailure::from(&Error::HostChanged)),
            None,
        ),
    ] {
        let mut card = UpdateCard {
            update_error: Some(failure()),
            check_error: Some(failure()),
            is_update_sent: true,
            ..UpdateCard::default()
        };
        card.answered(&answer);
        let errors = (card.update_error, card.check_error);
        assert_eq!(errors, (update_error, check_error), "{answer:?}");
    }
}

#[test]
fn a_row_that_could_not_be_read_is_asked_for_again_only_when_it_changes() {
    let mut card = shown_card();
    let number = card.reads.begin();
    card.read(number, None);
    for (version, is_asked) in [("v1", false), ("v1", false), ("v2", true)] {
        let asked = card.show(entry(ArrowState::Ready, version));
        assert_eq!(asked.is_some(), is_asked, "{version}");
    }
}

#[test]
fn only_the_newest_read_counts() {
    let mut card = UpdateCard::default();
    let [older, newer] = [(); 2].map(|()| card.reads.begin());
    card.read(newer, Some(detail("b2", None)));
    card.read(older, Some(detail("a1", None)));
    card.read(older, None);
    assert_eq!(card.reads.row().unwrap().commit, "b2");
    assert!(!card.reads.has_failed());
}

#[test]
fn a_row_that_moved_takes_the_errors_and_the_older_offer_along() {
    for (commit, is_kept) in [("a1", true), ("b2", false)] {
        let mut card = card_with_errors();
        card.read_anew(detail("a1", None));
        card.available = Some(Release::at("nightly-latest", "x9"));
        card.read_anew(detail(commit, None));
        assert_eq!(card.available.is_some(), is_kept, "{commit}");
        assert_eq!(has_errors(&card), is_kept, "{commit}");
    }
}

#[test]
fn what_a_check_found_goes_with_another_version_though_one_commit_made_both() {
    let newest = || AvailableVersion {
        reference: "v5".into(),
        commit: "a1".into(),
    };
    for (version, offered, wanted) in [
        ("v2", None, Some("v3")),
        ("v4", None, None),
        ("v4", Some(newest()), Some("v5")),
    ] {
        let mut card = UpdateCard::default();
        card.show(entry(ArrowState::Ready, "v2"));
        card.read_anew(detail("a1", None));
        card.checked(Ok(Some(Release::at("v3", "a1"))));
        card.show(entry(ArrowState::Ready, version));
        let number = card.reads.begin();
        card.read(number, None);
        card.read_anew(ArrowDetail {
            available: offered,
            ..detail("a1", None)
        });
        let shown = card.available.as_ref().map(|release| release.name.as_str());
        assert_eq!(shown, wanted, "{version}");
    }
}

#[test]
fn the_errors_go_when_the_row_updates_or_has_another_version() {
    for (state, version, is_kept) in [
        (ArrowState::Ready, "v1", true),
        (ArrowState::Outdated, "v1", true),
        (ArrowState::Updating, "v1", false),
        (ArrowState::Ready, "v2", false),
    ] {
        let mut card = shown_card();
        card.update_error = Some(failure());
        card.show(entry(state, version));
        assert_eq!(has_errors(&card), is_kept, "{state:?} {version}");
    }
}

#[test]
fn a_failure_that_was_closed_stays_closed_when_its_job_has_left_the_queue() {
    let last = failed_run("1");
    let by_run = BTreeSet::from([ClosedRun::of(&last)]);
    for (closed_jobs, closed_runs, is_told) in [
        (&[][..], BTreeSet::new(), true),
        (&["2"], BTreeSet::new(), true),
        (&["1"], BTreeSet::new(), false),
        (&[], by_run, false),
    ] {
        let mut card = UpdateCard::default();
        card.show(entry(ArrowState::Ready, "v1"));
        card.read_anew(detail("a1", Some(last.clone())));
        let downloads = HostDownloads {
            closed_failures: closed_jobs.iter().map(|id| (*id).into()).collect(),
            ..HostDownloads::default()
        };
        card.hear(
            Some(&downloads),
            &closed_runs,
            |_| None,
            &Translator::default(),
        );
        let told = card.rows().unwrap().problem.is_some();
        assert_eq!(told, is_told, "{closed_jobs:?} {closed_runs:?}");
    }
}

#[test]
fn a_check_that_failed_keeps_what_was_found_before() {
    let mut card = UpdateCard::default();
    card.checked(Ok(Some(Release::named("v2"))));
    card.begin_check();
    card.checked(Err(failure()));
    let wanted = UpdateCard {
        available: Some(Release::named("v2")),
        is_checked: true,
        check_error: Some(failure()),
        ..UpdateCard::default()
    };
    assert_eq!(card, wanted);
}

fn after(answer: &Result<StartAnswer>) -> UpdateCard {
    let mut card = UpdateCard {
        available: Some(Release::named("v2")),
        is_update_sent: true,
        ..UpdateCard::default()
    };
    card.answered(answer);
    card
}

#[test]
fn the_card_tells_what_came_of_an_update_and_leaves_the_rest_to_others() {
    let ahead = || UpdateCard {
        available: Some(Release::named("v2")),
        ..UpdateCard::default()
    };
    let failed = |update_error: ActionFailure| UpdateCard {
        update_error: Some(update_error),
        ..ahead()
    };
    let current = UpdateCard {
        is_checked: true,
        ..UpdateCard::default()
    };
    let no_asset = StartAnswer::ReleaseFailed(ReleaseFailure {
        kind: ReleaseResolveErrorKind::NoAsset,
        detail: "nope".into(),
    });
    let question = StartAnswer::AskConsent(ConsentQuestion {
        arrow: "Quiver Core".into(),
        action: Action::Update,
        groups: Vec::new(),
        permissions: Vec::new(),
    });
    let namespace = "github.com/acme/app@v1".to_owned();
    let changed = ActionFailure::from(&Error::HostChanged);
    for (answer, card, is_all_told) in [
        (Ok(StartAnswer::Sent), ahead(), false),
        (Ok(StartAnswer::UnderWay), ahead(), false),
        (Ok(question), ahead(), false),
        (Ok(StartAnswer::UpToDate), current, true),
        (Ok(no_asset), failed(failure()), true),
        (Err(Error::Replaced { namespace }), ahead(), true),
        (Err(Error::HostChanged), failed(changed), true),
    ] {
        let told = (after(&answer), UpdateCard::is_all_told(&answer));
        assert_eq!(told, (card, is_all_told), "{answer:?}");
    }
}

#[test]
fn another_version_ends_the_errors_whatever_came_between() {
    let lost: fn(&mut UpdateCard) = |card| {
        card.show(None);
    };
    let unread: fn(&mut UpdateCard) = |card| {
        let number = card.reads.begin();
        card.read(number, None);
    };
    for (what, between) in [("the list was emptied", lost), ("a read failed", unread)] {
        for (version, is_kept) in [("v1", true), ("v2", false)] {
            let mut card = shown_card();
            card.update_error = Some(failure());
            between(&mut card);
            card.show(entry(ArrowState::Ready, version));
            assert_eq!(has_errors(&card), is_kept, "{what} {version}");
        }
    }
}

#[test]
fn what_the_row_knows_of_a_newer_release_is_said_before_any_check() {
    let row = |available: Option<&str>| ArrowDetail {
        available: available.map(|reference| AvailableVersion {
            reference: reference.into(),
            commit: "b2".into(),
        }),
        ..detail("a1", None)
    };
    let said = |card: &UpdateCard| card.rows().unwrap().available;
    let mut card = UpdateCard::default();
    card.show(entry(ArrowState::Ready, "v1"));
    assert_eq!(said(&card), Said::Unknown, "neither knows");
    card.read_anew(row(None));
    assert_eq!(said(&card), Said::UpToDate, "the row has nothing newer");
    card.show(entry(ArrowState::Outdated, "v1"));
    card.read_anew(row(Some("v2")));
    assert_eq!(said(&card), Said::Ahead("v2".into()), "the row knows it");
    card.checked(Ok(None));
    assert_eq!(said(&card), Said::UpToDate, "a check is newer");
    card.checked(Ok(Some(Release::named("v2"))));
    card.show(entry(ArrowState::Ready, "v1"));
    card.read_anew(row(None));
    assert_eq!(said(&card), Said::UpToDate, "it was withdrawn");
    card.show(entry(ArrowState::Outdated, "v1"));
    card.read_anew(row(Some("v3")));
    assert_eq!(said(&card), Said::Ahead("v3".into()), "the row is newer");
}
