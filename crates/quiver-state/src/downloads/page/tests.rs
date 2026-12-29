mod version_that_is_gone;

use serde_json::json;

use super::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::arrow_details::job_failure::JobReason;
use crate::arrow_details::steps::StepTitle;
use crate::core_api::fake_examples::{DOWNLOAD_PROGRESS, DOWNLOAD_QUEUE};
use crate::domain::{
    example_step, ActiveRun, DownloadFailure, DownloadQueue, DownloadVerb, LastReturn, Outcome,
    StepProgress, StepStatus,
};
use crate::downloads::{
    CardJob, CardStage, DownloadStore, FinishedResult, JobButton, JobStep, PendingMove,
};
use crate::dto::download::{to_download_progress, to_download_queue};
use crate::i18n::Translator;
use crate::namespace::address_of;
use crate::tile::TileInput;

const CROWBAR: &str = "github.com/char2cs/crowbar@stable";
const BLENDER: &str = "github.com/acme/blender@stable";

fn row(namespace: &str) -> Option<ArrowEntry> {
    let name = match namespace {
        CROWBAR => "Crowbar",
        "installing@stable" => "Installing",
        _ => return None,
    };
    Some(ArrowEntry {
        namespace: namespace.into(),
        name: name.into(),
        icon: Some(format!("{name}.png")),
        active_run: Some(ActiveRun {
            method: "_install".into(),
            steps: vec![example_step(0, "Unpacking", StepStatus::Running)],
            ..ActiveRun::default()
        }),
        ..ArrowEntry::default()
    })
}

fn example() -> HostDownloads {
    let store = DownloadStore::default();
    let queue = serde_json::from_str(DOWNLOAD_QUEUE).unwrap();
    store.set_queue("local", to_download_queue(queue));
    let progress = serde_json::from_str(DOWNLOAD_PROGRESS).unwrap();
    store.set_progress("local", to_download_progress(progress));
    store.of("local")
}

fn with_jobs(jobs: Vec<DownloadJob>) -> HostDownloads {
    HostDownloads {
        queue: DownloadQueue {
            paused: false,
            jobs,
        },
        ..HostDownloads::default()
    }
}

fn job(
    id: &str,
    stage: DownloadStage,
    position: Option<u32>,
) -> DownloadJob {
    DownloadJob {
        id: id.into(),
        namespace: format!("{id}@stable"),
        stage,
        position,
        ..DownloadJob::default()
    }
}

fn ids(page: &DownloadsPage) -> (Option<&str>, Vec<&str>) {
    (
        page.current.as_ref().map(|card| card.job_id.as_str()),
        page.waiting
            .iter()
            .map(|card| card.job_id.as_str())
            .collect(),
    )
}

#[test]
fn the_page_shows_the_download_and_what_waits_after_it() {
    let page = downloads_page(&example(), row);
    assert_eq!(
        page,
        DownloadsPage {
            state: PageState::Shown,
            current: Some(DownloadCard {
                job_id: "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913".into(),
                namespace: CROWBAR.into(),
                address: address_of(CROWBAR, &row(CROWBAR).unwrap().version),
                tile: TileInput {
                    version: "v1.5.0".into(),
                    ..TileInput::from_arrow_entry(&row(CROWBAR).unwrap())
                },
                version: "v1.5.0".into(),
                job: CardJob {
                    stage: CardStage::Downloading,
                    verb: DownloadVerb::Update,
                    waits_for: None,
                },
                facts: DownloadFacts {
                    received: 47_185_920,
                    total: Some(176_160_768),
                    rate: Some(3_355_443),
                    eta_seconds: Some(39),
                },
                step: None,
                buttons: vec![JobButton::Pause, JobButton::Cancel],
                is_moving: false,
            }),
            waiting: vec![DownloadCard {
                job_id: "77af2c19-e05b-4d86-8f3a-61b9c4d20e7f".into(),
                namespace: BLENDER.into(),
                address: BLENDER.into(),
                tile: TileInput {
                    opens: BLENDER.into(),
                    version: "v5.1.0".into(),
                    ..TileInput::arrow(BLENDER, "blender")
                },
                version: "v5.1.0".into(),
                job: CardJob {
                    stage: CardStage::Waiting,
                    verb: DownloadVerb::Install,
                    waits_for: None,
                },
                facts: DownloadFacts::default(),
                step: None,
                buttons: vec![JobButton::DownloadNow, JobButton::Cancel],
                is_moving: false,
            }],
            finished: vec![],
        }
    );
    assert_eq!(
        current_share(&example()),
        share_of(47_185_920, Some(176_160_768))
    );
}

#[test]
fn the_share_stands_at_nothing_before_the_size_is_known_and_is_gone_while_paused() {
    let mut downloads = with_jobs(vec![job("next", DownloadStage::Downloading, Some(0))]);
    assert_eq!(current_share(&downloads), Some(0.0));
    downloads.queue.paused = true;
    assert_eq!(current_share(&downloads), None);
    assert_eq!(current_share(&with_jobs(vec![])), None);
}

#[test]
fn a_paused_queue_pauses_the_card_at_the_front() {
    let mut paused = example();
    paused.queue.paused = true;
    let current = downloads_page(&paused, row).current.unwrap();
    assert_eq!(current.job.stage, CardStage::Paused);
    assert_eq!(current.buttons, [JobButton::Resume, JobButton::Cancel]);
    assert_eq!(
        (current.facts.rate, current.facts.eta_seconds),
        (None, None)
    );
}

#[test]
fn an_installing_job_stays_large_until_the_next_one_downloads() {
    let installing = job("installing", DownloadStage::Installing, None);
    let waits = with_jobs(vec![
        installing.clone(),
        job("next", DownloadStage::Queued, Some(0)),
    ]);
    let page = downloads_page(&waits, row);
    assert_eq!(ids(&page), (Some("installing"), vec!["next"]));
    let current = page.current.unwrap();
    assert_eq!(current.buttons, []);
    assert_eq!(
        current.step,
        Some(JobStep {
            number: 1,
            total: 1,
            title: StepTitle::Own("Unpacking".into()),
        })
    );

    let downloads = with_jobs(vec![
        job("later", DownloadStage::Queued, Some(1)),
        installing,
        job("next", DownloadStage::Downloading, Some(0)),
    ]);
    let page = downloads_page(&downloads, row);
    assert_eq!(ids(&page), (Some("next"), vec!["installing", "later"]));
    let still_unpacking = JobStep {
        number: 1,
        total: 1,
        title: StepTitle::Own("Unpacking".into()),
    };
    assert_eq!(page.waiting[0].step, Some(still_unpacking));
}

#[test]
fn a_dropped_card_is_marked_where_it_was_dropped() {
    let mut downloads = with_jobs(vec![
        job("a", DownloadStage::Downloading, Some(0)),
        job("b", DownloadStage::Queued, Some(1)),
        job("c", DownloadStage::Queued, Some(2)),
    ]);
    downloads.moving = Some(PendingMove {
        job_id: "c".into(),
        position: 0,
    });
    let page = downloads_page(&downloads, row);
    assert_eq!(ids(&page), (Some("a"), vec!["c", "b"]));
    let moving: Vec<bool> = page.waiting.iter().map(|card| card.is_moving).collect();
    assert_eq!(moving, [true, false]);
}

#[test]
fn finished_jobs_say_what_they_did_and_cancelled_ones_are_left_out() {
    let done = |id: &str, verb| DownloadJob {
        verb,
        ..job(id, DownloadStage::Done, None)
    };
    let failed = DownloadJob {
        failure: Some(DownloadFailure {
            code: "step_failed".into(),
            message: "a step of the arrow failed".into(),
            detail: None,
        }),
        ..job("failed", DownloadStage::Failed, None)
    };
    let page = downloads_page(
        &with_jobs(vec![
            done("i", DownloadVerb::Install),
            done("u", DownloadVerb::Update),
            done("s", DownloadVerb::Switch),
            failed,
            job("c", DownloadStage::Cancelled, None),
        ]),
        row,
    );
    let results: Vec<(FinishedResult, Option<StartRequest>)> = page
        .finished
        .iter()
        .map(|finished| (finished.result.clone(), finished.try_again("local")))
        .collect();
    let again = StartRequest::new("local", "failed@stable", Action::Install);
    assert_eq!(
        results,
        [
            (FinishedResult::Installed, None),
            (FinishedResult::Updated, None),
            (FinishedResult::Switched, None),
            (
                FinishedResult::Failed(JobReason::Said("a step of the arrow failed".into())),
                Some(again)
            ),
        ]
    );
    assert_eq!(ids(&page), (None, vec![]));
}

#[test]
fn a_failed_job_gives_the_reason_of_the_run_that_names_it_also_after_another() {
    let failed = |id: &str, code: &str, finished_at: &str| DownloadJob {
        id: id.into(),
        verb: DownloadVerb::Update,
        failure: Some(DownloadFailure {
            code: code.into(),
            message: "what Core says".into(),
            detail: None,
        }),
        finished_at: Some(finished_at.into()),
        ..job("game", DownloadStage::Failed, None)
    };
    let last = |job_id: Option<&str>| LastReturn {
        job_id: job_id.map(Into::into),
        method: "_update".into(),
        outcome: Outcome::Failed,
        steps: vec![StepProgress {
            error: Some("exit status 1".into()),
            output: Some("Unpacking\n\u{1b}[31mNo space left\u{1b}[0m\n".into()),
            ..example_step(0, "Unpacking", StepStatus::Failed)
        }],
        ..LastReturn::default()
    };
    let reasons = |code: &str, runs: [Option<&str>; 2]| -> Vec<String> {
        let jobs = vec![
            failed("1", "step_failed", "2026-12-23T10:00:00Z"),
            failed("2", code, "2026-12-23T11:00:00Z"),
        ];
        let mut downloads = with_jobs(jobs);
        for (id, run) in ["1", "2"].into_iter().zip(runs) {
            let runs = [("game".to_string(), last(run))].into();
            downloads.last_returns.insert(id.into(), runs);
        }
        let finished = downloads_page(&downloads, |_| None).finished;
        let words = finished.into_iter().map(|finished| match finished.result {
            FinishedResult::Failed(reason) => reason.text(&Translator::default()),
            other => format!("{other:?}"),
        });
        words.collect()
    };
    let (core, program) = ("what Core says", "No space left");
    for (code, runs, expected) in [
        ("step_failed", [Some("1"), Some("2")], [program, program]),
        ("step_failed", [Some("2"), Some("2")], [core, program]),
        ("step_failed", [None, None], [core, core]),
        ("checksum_mismatch", [Some("1"), Some("2")], [program, core]),
    ] {
        assert_eq!(reasons(code, runs), expected, "{code} {runs:?}");
    }
}

#[test]
fn trying_again_asks_for_the_same_thing() {
    let failed = |verb| DownloadJob {
        verb,
        switch_to: Some("game@nightly".into()),
        ..job("game", DownloadStage::Failed, None)
    };
    let jobs = [DownloadVerb::Update, DownloadVerb::Switch].map(failed);
    let requests: Vec<Option<StartRequest>> = downloads_page(&with_jobs(jobs.to_vec()), row)
        .finished
        .iter()
        .map(|finished| finished.try_again("local"))
        .collect();
    let to = "nightly".to_string();
    assert_eq!(
        requests,
        [Action::Update, Action::Switch { to }].map(|action| Some(StartRequest::new(
            "local",
            "game@stable",
            action
        )))
    );
}

#[test]
fn the_cards_that_wait_are_numbered_after_the_one_that_installs() {
    let mut jobs = vec![
        job("downloading", DownloadStage::Downloading, Some(0)),
        job("installing", DownloadStage::Installing, None),
    ];
    let queued = |place| job(&format!("job-{place}"), DownloadStage::Queued, Some(place));
    jobs.extend((1..=3).map(queued));
    let page = downloads_page(&with_jobs(jobs), row);
    let places = page.places(&crate::i18n::Translator::default());
    assert_eq!(places, ["Installing", "Next", "2nd", "3rd"]);
}

#[test]
fn the_page_takes_its_colours_from_the_download_at_the_front() {
    let queued = vec![job("next", DownloadStage::Queued, Some(0))];
    let page = downloads_page(&with_jobs(queued), row);
    let art = PageArt {
        namespace: "next@stable".into(),
        banner: None,
        icon: None,
    };
    assert_eq!(page.art(), NamedArt::Shown(art));
    let nothing = DownloadsPage::default();
    assert_eq!(nothing.art(), NamedArt::Nothing);
}

#[test]
fn a_page_says_how_far_its_queue_was_read() {
    let store = DownloadStore::default();
    let state = || downloads_page(&store.of("local"), row).state;
    let queued = with_jobs(vec![job("next", DownloadStage::Queued, Some(0))]).queue;
    assert_eq!(state(), PageState::Loading);
    store.read_failed("local");
    assert_eq!(state(), PageState::Failed);
    store.try_again("local");
    assert_eq!(state(), PageState::Loading);
    store.read_failed("local");
    store.set_queue("local", DownloadQueue::default());
    assert_eq!(state(), PageState::Empty);
    store.set_queue("local", queued);
    store.read_failed("local");
    assert_eq!(state(), PageState::Shown);
}

#[test]
fn a_finished_switch_opens_the_version_it_went_to() {
    let switched = DownloadJob {
        verb: DownloadVerb::Switch,
        namespace: "left@stable".into(),
        switch_to: Some(CROWBAR.into()),
        ..job("left", DownloadStage::Done, None)
    };
    let page = downloads_page(&with_jobs(vec![switched]), row);
    assert_eq!(page.finished[0].tile.opens, CROWBAR);
}

#[test]
fn a_job_that_waits_for_an_app_to_close_says_so_wherever_it_stands() {
    let job = |id: &str, waiting_for: Option<&str>| DownloadJob {
        namespace: CROWBAR.into(),
        verb: DownloadVerb::Switch,
        waiting_for: waiting_for.map(Into::into),
        ..job(id, DownloadStage::Installing, None)
    };
    let words = Translator::default();
    for (waiting_for, stage, place, reach) in [
        (
            Some(CROWBAR),
            "Waiting for Crowbar to close",
            "Waiting",
            Some(1.0),
        ),
        (
            Some(BLENDER),
            "Waiting for blender to close",
            "Waiting",
            Some(1.0),
        ),
        (None, "Switching", "Switching", None),
    ] {
        let jobs = vec![job("now", waiting_for), job("then", waiting_for)];
        let page = downloads_page(&with_jobs(jobs), row);
        let current = page.current.as_ref().unwrap();
        assert_eq!(current.facts_text(&words).stage, stage);
        assert_eq!(current.reach(), reach);
        assert_eq!(page.places(&words), [place]);
        let under_the_card = page.waiting[0].waiting_text(&words);
        assert_eq!(under_the_card == stage, waiting_for.is_some());
    }
}

#[test]
fn a_finished_job_that_an_extension_stopped_names_it_or_its_parent() {
    const THEME: &str = "github.com/acme/plain-theme@stable";
    const PARENT: &str = "github.com/acme/parent@stable";
    let library = |namespace: &str| {
        let (name, parent) = match namespace {
            THEME => ("Plain Theme", Some(PARENT.to_owned())),
            PARENT => ("Parent", None),
            _ => return None,
        };
        Some(ArrowEntry {
            namespace: namespace.into(),
            name: name.into(),
            parent,
            ..ArrowEntry::default()
        })
    };
    for (namespace, said) in [
        (PARENT, "the arrow this extends does not accept it"),
        (
            THEME,
            "Parent doesn't accept it: a step isn't allowed (install)",
        ),
    ] {
        let failed = DownloadJob {
            namespace: namespace.into(),
            failure: Some(DownloadFailure {
                code: "extension_not_accepted".into(),
                message: "the arrow this extends does not accept it".into(),
                detail: Some(json!({
                    "namespaces": [THEME],
                    "problems": [{"rule": "step_not_allowed", "field": "targets[linux/amd64].lifecycle.install[0].url"}],
                })),
            }),
            ..job("1", DownloadStage::Failed, None)
        };
        let page = downloads_page(&with_jobs(vec![failed]), library);
        let FinishedResult::Failed(reason) = &page.finished[0].result else {
            panic!("{namespace}: no failure");
        };
        assert_eq!(reason.text(&Translator::default()), said);
    }
}
