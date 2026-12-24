use std::collections::BTreeSet;

use serde_json::json;

use super::*;
use crate::arrow_details::banner::example_game::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::tries::{ClosedRun, FailedTry, Tried, TryFailure};
use crate::arrow_details::variable_form::FieldError;
use crate::domain::{
    example_step, AcceptedType, ArrowDetail, ArrowEntry, ArrowOrigin, ArrowRequirement, ArrowState,
    ConnectionStatus, DownloadStage, DownloadVerb, Extends, LastReturn, Outcome, StepStatus,
};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::page;
use crate::i18n::Translator;
use ArrowState as S;

const APP: &str = "github.com/char2cs/crowbar";
static NONE_CLOSED: BTreeSet<ClosedRun> = BTreeSet::new();

fn failed(
    method: &str,
    error: Option<&str>,
) -> LastReturn {
    let mut step = example_step(0, "Serve", StepStatus::Failed);
    step.error = error.map(Into::into);
    LastReturn {
        execution_id: Some("run-1".into()),
        method: method.into(),
        outcome: Outcome::Failed,
        steps: vec![step],
        ..LastReturn::default()
    }
}

fn input<'a>(
    detail: &'a ArrowDetail,
    downloads: &'a HostDownloads,
) -> PageInput<'a> {
    PageInput {
        detail,
        entries: &[],
        downloads,
        platform: PLATFORM,
        status: ConnectionStatus::Ready,
        failed_try: None,
        closed_runs: &NONE_CLOSED,
    }
}

fn page_of(input: &PageInput<'_>) -> ArrowPage {
    ArrowPage::of(input, &Translator::default())
}

fn line_of(detail: &ArrowDetail) -> Option<String> {
    let page = page_of(&input(detail, &HostDownloads::default()));
    page.notice.map(|notice| notice.line)
}

#[test]
fn a_failed_run_says_which_method_and_why_until_something_runs_again() {
    let after = |state, last| ArrowDetail {
        last_return: Some(last),
        ..game(state)
    };
    let why = Some("exit status 1");
    for (detail, expected) in [
        (
            after(S::Ready, failed("_execute", why)),
            Some("The last run of Game failed: exit status 1"),
        ),
        (
            after(S::Ready, failed("_execute", None)),
            Some("The last run of Game failed"),
        ),
        (
            after(S::Absent, failed("_install", why)),
            Some("Couldn't install Game: exit status 1"),
        ),
        (
            after(S::Ready, failed("backup", why)),
            Some("Couldn't run backup on Game: exit status 1"),
        ),
        (
            after(S::Running, failed("_stop", why)),
            Some("Couldn't stop Game: exit status 1"),
        ),
        (after(S::Running, failed("_execute", why)), None),
        (after(S::Ready, LastReturn::default()), None),
        (
            ArrowDetail {
                active_run: Some(run("backup")),
                ..after(S::Ready, failed("_execute", why))
            },
            None,
        ),
        (
            ArrowDetail {
                last_side_return: Some(failed("announce", why)),
                ..game(S::Running)
            },
            Some("Couldn't run announce on Game: exit status 1"),
        ),
        (
            ArrowDetail {
                last_side_return: Some(failed("announce", why)),
                side_run: Some(run("announce")),
                ..game(S::Running)
            },
            None,
        ),
    ] {
        assert_eq!(line_of(&detail).as_deref(), expected, "{detail:?}");
    }
}

#[test]
fn a_stop_that_failed_keeps_stop_as_the_main_button() {
    let detail = ArrowDetail {
        active_run: Some(run("_execute")),
        last_return: Some(failed("_stop", Some("it did not end"))),
        ..game(S::Running)
    };
    let page = page_of(&input(&detail, &HostDownloads::default()));
    let run = ClosedRun::of(detail.last_return.as_ref().unwrap());
    assert_eq!(page.row.main, Some(Action::Stop));
    assert_eq!(
        page.notice,
        Some(PageNotice {
            line: "Couldn't stop Game: it did not end".into(),
            short: "Couldn't stop: it did not end".into(),
            source: NoticeSource::Run(run),
            action: None,
        })
    );
}

#[test]
fn a_closed_run_stays_closed_and_the_next_one_shows() {
    let first = failed("_execute", Some("exit status 1"));
    let closed = BTreeSet::from([ClosedRun::of(&first)]);
    let second = LastReturn {
        execution_id: Some("run-2".into()),
        ..first.clone()
    };
    let downloads = HostDownloads::default();
    for (last, is_shown) in [(first, false), (second, true)] {
        let detail = ArrowDetail {
            last_return: Some(last),
            ..game(S::Ready)
        };
        let page = page_of(&PageInput {
            closed_runs: &closed,
            ..input(&detail, &downloads)
        });
        assert_eq!(page.notice.is_some(), is_shown);
    }
}

#[test]
fn a_try_that_failed_says_why_and_what_can_be_done() {
    let detail = game(S::Ready);
    let downloads = HostDownloads::default();
    let start = || Tried::Action(Action::Start);
    let install = || Tried::Action(Action::Install);
    let anyway = || NoticeAction::Anyway {
        action: Action::Install,
        arrow: GAME.into(),
    };
    for (tried, failure, line, action) in [
        (
            start(),
            TryFailure::Refused("a service cannot start".into()),
            "Couldn't start Game: a service cannot start",
            None,
        ),
        (
            install(),
            TryFailure::OtherPlatform(PLATFORM.into()),
            "Couldn't install Game: not made for Linux · x86_64",
            Some(anyway()),
        ),
        (
            Tried::Uninstall,
            TryFailure::ExtensionStays {
                extensions: vec!["Linear".into(), "Jira".into()],
                message: "exit status 1".into(),
            },
            "Couldn't uninstall Game: Linear, Jira couldn't be removed: exit status 1",
            None,
        ),
        (
            start(),
            TryFailure::FixValues(vec![("GAME_PORT".into(), FieldError::BelowMin(1.0))]),
            "Couldn't start Game: GAME_PORT: At least 1",
            Some(NoticeAction::Configure),
        ),
    ] {
        let failed = FailedTry {
            shown_on: GAME.into(),
            acts_on: GAME.into(),
            tried,
            failure,
        };
        let page = page_of(&PageInput {
            failed_try: Some(&failed),
            ..input(&detail, &downloads)
        });
        assert_eq!(
            page.notice,
            Some(PageNotice {
                line: line.into(),
                short: line.replacen(" Game", "", 1),
                source: NoticeSource::Try,
                action,
            })
        );
    }
    let label = anyway().label(&Translator::default());
    assert_eq!(label, "Install anyway");
}

#[test]
fn a_failed_job_says_what_core_says_and_the_step_that_broke_it() {
    let detail = ArrowDetail {
        last_return: Some(failed("_update", Some("of an older run"))),
        ..game(S::Outdated)
    };
    let mut downloads = job(DownloadVerb::Update, DownloadStage::Failed, None);
    let last = LastReturn {
        job_id: Some("j".into()),
        ..failed("_update", Some("exit status 1"))
    };
    let run = Some(ClosedRun::of(&last));
    let runs = [(GAME.to_string(), last)].into();
    downloads.last_returns.insert("j".into(), runs);
    let line = |downloads: &HostDownloads| page_of(&input(&detail, downloads)).notice;
    assert_eq!(
        line(&downloads),
        Some(PageNotice {
            line: "Couldn't update Game: exit status 1".into(),
            short: "Couldn't update: exit status 1".into(),
            source: NoticeSource::Job {
                id: "j".into(),
                run,
            },
            action: None,
        })
    );
    let failure = downloads.queue.jobs[0].failure.as_mut().unwrap();
    failure.code = "checksum_mismatch".into();
    failure.message = "a file is not the one the manifest names".into();
    assert_eq!(
        line(&downloads),
        Some(PageNotice {
            line: "Couldn't update Game: a file is not the one the manifest names".into(),
            short: "Couldn't update: a file is not the one the manifest names".into(),
            source: NoticeSource::Job {
                id: "j".into(),
                run: None,
            },
            action: None,
        })
    );
}

#[test]
fn both_of_two_failures_can_be_closed_one_after_the_other() {
    let detail = ArrowDetail {
        last_return: Some(failed("_execute", None)),
        last_side_return: Some(failed("backup", None)),
        ..game(S::Ready)
    };
    let downloads = HostDownloads::default();
    let mut closed = BTreeSet::new();
    for line in [
        Some("The last run of Game failed"),
        Some("Couldn't run backup on Game"),
        None,
    ] {
        let notice = page_of(&PageInput {
            closed_runs: &closed,
            ..input(&detail, &downloads)
        })
        .notice;
        assert_eq!(notice.as_ref().map(|notice| notice.line.as_str()), line);
        if let Some(NoticeSource::Run(run)) = notice.map(|notice| notice.source) {
            closed.insert(run);
        }
    }
}

#[test]
fn no_failure_from_before_shows_while_a_job_is_under_way() {
    let detail = ArrowDetail {
        last_return: Some(failed("_install", None)),
        last_side_return: Some(failed("backup", None)),
        ..game(S::Ready)
    };
    let mut downloads = job(DownloadVerb::Update, DownloadStage::Failed, None);
    let waiting = job(DownloadVerb::Update, DownloadStage::Queued, Some(0));
    downloads.queue.jobs.extend(waiting.queue.jobs);
    assert_eq!(page_of(&input(&detail, &downloads)).notice, None);
}

#[test]
fn a_core_that_is_away_is_said_first_and_cannot_be_closed_away() {
    let detail = ArrowDetail {
        last_return: Some(failed("_execute", None)),
        ..game(S::Ready)
    };
    let downloads = HostDownloads::default();
    for (status, is_away) in [
        (ConnectionStatus::Disconnected, true),
        (ConnectionStatus::Starting, false),
    ] {
        let notice = page_of(&PageInput {
            status,
            ..input(&detail, &downloads)
        })
        .notice
        .unwrap();
        assert_eq!(notice.source == NoticeSource::CoreAway, is_away);
        assert_eq!(notice.can_be_closed(), !is_away);
    }
}

#[test]
fn a_process_quiver_lost_is_said_and_cannot_be_closed_away() {
    let detail = game(S::Detached);
    let notice = page_of(&input(&detail, &HostDownloads::default()))
        .notice
        .unwrap();
    assert_eq!(notice.source, NoticeSource::LostTrack);
    assert!(!notice.can_be_closed());
}

#[test]
fn a_stop_core_could_not_carry_out_is_told_until_it_is_closed() {
    const NOT_SURE: &str = "the number of its program belongs to another one by now";
    let downloads = HostDownloads::default();
    for (state, afterwards) in [
        (S::Detached, Some(NoticeSource::LostTrack)),
        (S::Running, None),
    ] {
        let stop = LastReturn {
            execution_id: Some("stop-1".into()),
            ..failed("_stop", Some(NOT_SURE))
        };
        let detail = ArrowDetail {
            last_return: Some(stop.clone()),
            ..game(state)
        };
        let run = ClosedRun::of(&stop);
        let told = page_of(&input(&detail, &downloads)).notice;
        assert_eq!(
            told,
            Some(PageNotice {
                line: format!("Couldn't stop Game: {NOT_SURE}"),
                short: format!("Couldn't stop: {NOT_SURE}"),
                source: NoticeSource::Run(run.clone()),
                action: None,
            }),
            "{state:?}"
        );
        let closed = BTreeSet::from([run]);
        let left = page_of(&PageInput {
            closed_runs: &closed,
            ..input(&detail, &downloads)
        })
        .notice;
        assert_eq!(left.map(|notice| notice.source), afterwards, "{state:?}");
    }
}

#[test]
fn a_process_quiver_lost_goes_before_any_other_failure_than_a_stop() {
    let detail = ArrowDetail {
        last_return: Some(failed("_execute", None)),
        last_side_return: Some(failed("backup", None)),
        ..game(S::Detached)
    };
    let notice = page_of(&input(&detail, &HostDownloads::default())).notice;
    assert_eq!(notice.unwrap().source, NoticeSource::LostTrack);
}

#[test]
fn the_row_under_the_banner_has_only_what_applies() {
    let entries = [ArrowEntry {
        namespace: format!("{APP}@stable"),
        name: "Crowbar".into(),
        ..ArrowEntry::default()
    }];
    let extension = ArrowDetail {
        tags: vec!["theme".into()],
        origin: Some(ArrowOrigin::Inferred),
        extends: Some(Extends {
            namespace: APP.into(),
            extension_type: "theme".into(),
        }),
        ..game(S::Ready)
    };
    let downloads = HostDownloads::default();
    let row = |entries| {
        MetaRow::of(&PageInput {
            entries,
            ..input(&extension, &downloads)
        })
    };
    let parent = |name: &str| {
        Some(ParentLink {
            namespace: APP.into(),
            name: name.into(),
        })
    };
    let expected = MetaRow {
        is_auto_made: true,
        tags: vec!["theme".into()],
        parent: parent("Crowbar"),
        has_settings: true,
        variables: 2,
        can_inspect: true,
    };
    assert_eq!(row(&entries), expected);
    assert_eq!(row(&[]).parent, parent("crowbar"));
    let bare = ArrowDetail::default();
    assert_eq!(MetaRow::of(&input(&bare, &downloads)), MetaRow::default());
}

#[test]
fn requirements_are_told_only_when_they_are_written() {
    let mut detail = game(S::Ready);
    detail.targets[0].requirement = ArrowRequirement {
        cpu_cores: 2.0,
        memory_gb: 0.5,
        disk_gb: 10.25,
    };
    let read = |detail: &ArrowDetail, platform| {
        Requirement::all_of(detail, platform)
            .into_iter()
            .map(|r| (r.label, format!("{}{}", r.whole, r.fraction), r.unit))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        read(&detail, PLATFORM),
        [
            (page::CPU, "2.0".into(), page::CORES),
            (page::MEMORY, "0.5".into(), page::GIGABYTES),
            (page::DISK, "10.2".into(), page::GIGABYTES),
        ]
    );
    assert_eq!(read(&detail, "windows/amd64"), read(&detail, PLATFORM));
    assert_eq!(read(&game(S::Ready), PLATFORM), []);
    detail.origin = Some(ArrowOrigin::Inferred);
    assert_eq!(read(&detail, PLATFORM), []);
}

#[test]
fn requirements_are_large_only_before_the_arrow_is_installed() {
    for (state, is_large) in [
        (S::Absent, true),
        (S::Installing, true),
        (S::Ready, false),
        (S::Running, false),
    ] {
        let mut detail = game(state);
        detail.targets[0].requirement.cpu_cores = 2.0;
        let page = page_of(&input(&detail, &HostDownloads::default()));
        let beside = page.side.requirements.len();
        let large = page.requirements.len();
        assert_eq!((beside, large > 0), (3, is_large), "{state:?}");
    }
}

#[test]
fn the_pickers_are_only_for_an_arrow_that_is_not_kept_yet() {
    let channel = json!({"name": "stable", "kind": "ordered", "latest": "v2"});
    let browsed = ArrowDetail {
        user_installed: false,
        channels: vec![serde_json::from_value(channel).unwrap()],
        ..game(S::Absent)
    };
    let kept = ArrowDetail {
        user_installed: true,
        ..browsed.clone()
    };
    let own = ArrowDetail {
        namespace: "github.com/rabbytesoftware/quiver.desktop@stable".into(),
        ..browsed.clone()
    };
    for (detail, pickers, own_versions) in [
        (&browsed, true, false),
        (&kept, false, false),
        (&own, false, true),
    ] {
        let side = SideCard::of(detail, PLATFORM);
        assert_eq!(side.has_version_pickers, pickers);
        assert_eq!(side.has_own_versions, own_versions);
    }
    let labels = |detail: &ArrowDetail| {
        SideCard::of(detail, PLATFORM)
            .links
            .into_iter()
            .map(|link| link.label)
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&browsed), ["github.com/acme/game"]);
    assert_eq!(
        labels(&own),
        [
            "github.com/rabbytesoftware/quiver.desktop",
            "github.com/rabbytesoftware/quiver.core",
        ]
    );
    let with_site = ArrowDetail {
        url: "https://github.com/acme/game/".into(),
        ..browsed
    };
    assert_eq!(labels(&with_site), ["github.com/acme/game"]);
}

#[test]
fn the_banner_names_the_version_once() {
    let hero = Hero::of(&ArrowDetail {
        resolved_ref: "v1.4.2".into(),
        ..game(S::Ready)
    });
    assert_eq!(hero.address, "github.com/acme/game@v1.4.2");
    assert_eq!(Hero::of(&game(S::Ready)).address, GAME);
}

#[test]
fn an_empty_readme_is_none() {
    let detail = ArrowDetail {
        readme: Some(" \n".into()),
        accepts: vec![AcceptedType::default()],
        ..game(S::Ready)
    };
    assert_eq!(
        page_of(&input(&detail, &HostDownloads::default())).readme,
        None
    );
}
