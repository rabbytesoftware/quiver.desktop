mod version_that_is_gone;

use super::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::arrow_details::steps::StepTitle;
use crate::domain::{
    example_step, ActiveRun, DownloadVerb, LastReturn, Outcome, StepProgress, StepStatus,
};
use crate::downloads::{
    CardJob, CardStage, DownloadFacts, DownloadStore, FinishedResult, JobButton, JobStep,
    PendingMove,
};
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
    let crowbar = DownloadJob {
        id: CROWBAR.into(),
        namespace: CROWBAR.into(),
        verb: DownloadVerb::Update,
        target_ref: "v1.5.0".into(),
        stage: DownloadStage::Downloading,
        position: Some(0),
        received: 47_185_920,
        total: Some(176_160_768),
        rate: Some(3_355_443),
        seconds_left: Some(39),
        ..DownloadJob::default()
    };
    let blender = DownloadJob {
        id: BLENDER.into(),
        namespace: BLENDER.into(),
        target_ref: "v5.1.0".into(),
        position: Some(1),
        ..DownloadJob::default()
    };
    HostDownloads {
        is_known: true,
        ..with_jobs(vec![crowbar, blender])
    }
}

fn with_jobs(jobs: Vec<DownloadJob>) -> HostDownloads {
    HostDownloads {
        jobs,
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
                job_id: CROWBAR.into(),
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
                },
                facts: DownloadFacts {
                    received: 47_185_920,
                    total: Some(176_160_768),
                    rate: Some(3_355_443),
                    seconds_left: Some(39),
                },
                step: None,
                buttons: vec![JobButton::Pause, JobButton::Cancel],
                is_moving: false,
            }),
            waiting: vec![DownloadCard {
                job_id: BLENDER.into(),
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
    downloads.jobs[0].stage = DownloadStage::Paused;
    assert_eq!(current_share(&downloads), None);
    assert_eq!(current_share(&with_jobs(vec![])), None);
}

#[test]
fn an_installing_job_stays_large_until_the_next_one_downloads() {
    let installing = job("installing", DownloadStage::Installing, None);
    let waits = with_jobs(vec![
        installing.clone(),
        job("next", DownloadStage::Waiting, Some(0)),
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
        job("later", DownloadStage::Waiting, Some(1)),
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
fn a_paused_download_stays_large_until_the_next_one_loads() {
    let paused = job("paused", DownloadStage::Paused, Some(0));
    let installing = job("installing", DownloadStage::Installing, None);
    let alone = with_jobs(vec![paused.clone(), installing.clone()]);
    let page = downloads_page(&alone, row);
    assert_eq!(ids(&page), (Some("paused"), vec!["installing"]));
    let next = job("next", DownloadStage::Downloading, Some(1));
    let page = downloads_page(&with_jobs(vec![paused, next, installing]), row);
    assert_eq!(ids(&page), (Some("next"), vec!["installing", "paused"]));
}

#[test]
fn a_dropped_card_is_marked_where_it_was_dropped() {
    let mut downloads = with_jobs(vec![
        job("a", DownloadStage::Downloading, Some(0)),
        job("b", DownloadStage::Waiting, Some(1)),
        job("c", DownloadStage::Waiting, Some(2)),
    ]);
    downloads.moving = Some(PendingMove {
        job_id: "c".into(),
        position: 0,
        is_accepted: false,
    });
    let page = downloads_page(&downloads, row);
    assert_eq!(ids(&page), (Some("a"), vec!["c", "b"]));
    let moving: Vec<bool> = page.waiting.iter().map(|card| card.is_moving).collect();
    assert_eq!(moving, [true, false]);
}

#[test]
fn finished_jobs_say_what_they_did() {
    let done = |id: &str, verb| DownloadJob {
        verb,
        ..job(id, DownloadStage::Done, None)
    };
    let failed = DownloadJob {
        last: Some(LastReturn {
            outcome: Outcome::Failed,
            steps: vec![StepProgress {
                error: Some("exit status 1".into()),
                ..example_step(0, "Unpacking", StepStatus::Failed)
            }],
            ..LastReturn::default()
        }),
        ..job("failed", DownloadStage::Failed, None)
    };
    let page = downloads_page(
        &with_jobs(vec![
            done("i", DownloadVerb::Install),
            done("u", DownloadVerb::Update),
            done("s", DownloadVerb::Switch),
            failed,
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
                FinishedResult::Failed(Some("exit status 1".into())),
                Some(again)
            ),
        ]
    );
    assert_eq!(ids(&page), (None, vec![]));
}

#[test]
fn trying_again_asks_for_the_same_thing() {
    let failed = |verb| DownloadJob {
        verb,
        ..job("game", DownloadStage::Failed, None)
    };
    let jobs = [DownloadVerb::Update, DownloadVerb::Switch].map(failed);
    let requests: Vec<Option<StartRequest>> = downloads_page(&with_jobs(jobs.to_vec()), row)
        .finished
        .iter()
        .map(|finished| finished.try_again("local"))
        .collect();
    let to = "stable".to_string();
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
    let queued = |place| job(&format!("job-{place}"), DownloadStage::Waiting, Some(place));
    jobs.extend((1..=3).map(queued));
    let page = downloads_page(&with_jobs(jobs), row);
    let places = page.places(&crate::i18n::Translator::default());
    assert_eq!(places, ["Installing", "Next", "2nd", "3rd"]);
}

#[test]
fn the_page_takes_its_colours_from_the_download_at_the_front() {
    let queued = vec![job("next", DownloadStage::Waiting, Some(0))];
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
fn a_page_says_how_far_it_was_read() {
    let store = DownloadStore::default();
    let state = || downloads_page(&store.of("local"), row).state;
    let queued = vec![job("next", DownloadStage::Waiting, Some(0))];
    assert_eq!(state(), PageState::Loading);
    store.read_failed("local");
    assert_eq!(state(), PageState::Failed);
    store.try_again("local");
    assert_eq!(state(), PageState::Loading);
    store.read_failed("local");
    store.show("local", vec![]);
    assert_eq!(state(), PageState::Empty);
    store.show("local", queued);
    store.read_failed("local");
    assert_eq!(state(), PageState::Shown);
}
