use super::*;
use crate::domain::{
    ActiveRun, ArrowLifecycle, ArrowRequirement, ArrowState, ArrowStepDefinition, ArrowTarget,
    AvailableVersion, DownloadFailure, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb,
    MethodKind, OfferedMethod, StepProgress, StepStatus,
};
use crate::downloads::JobButton;
use ArrowState as S;

const GAME: &str = "github.com/acme/game@stable";
const PLATFORM: &str = "linux/amd64";

fn offered(
    name: &str,
    kind: MethodKind,
    available_in: &[ArrowState],
) -> OfferedMethod {
    OfferedMethod {
        name: name.into(),
        kind,
        available_in: available_in.to_vec(),
        ..OfferedMethod::default()
    }
}

fn methods() -> Vec<OfferedMethod> {
    let lifecycle = ["install", "update", "execute", "stop", "uninstall"]
        .map(|name| offered(name, MethodKind::Lifecycle, &[]));
    let custom = [
        ("wipe", &[S::Ready][..]),
        ("backup", &[S::Running]),
        ("restore", &[S::Ready]),
        ("announce", &[S::Running]),
        ("map", &[S::Ready, S::Running]),
    ]
    .map(|(name, states)| offered(name, MethodKind::Custom, states));
    lifecycle.into_iter().chain(custom).collect()
}

fn step(
    title: &str,
    command: &str,
) -> ArrowStepDefinition {
    serde_json::from_value(serde_json::json!({
        "type": "run", "title": title, "command": command,
        "elevated": false, "timeout": ""
    }))
    .unwrap()
}

fn game(state: ArrowState) -> ArrowDetail {
    let lifecycle = ArrowLifecycle {
        install: vec![step("Unpack", "tar"), step("Accept", "accept ${TOKEN}")],
        update: vec![step("Unpack", "tar")],
        execute: vec![step("Serve", "serve --port ${GAME_PORT}")],
        stop: vec![],
        uninstall: vec![],
    };
    let variable = |name: &str| {
        serde_json::from_value(serde_json::json!({
            "name": name, "description": "", "type": "string"
        }))
        .unwrap()
    };
    ArrowDetail {
        namespace: GAME.into(),
        name: "Game".into(),
        user_installed: true,
        state,
        methods: Some(methods()),
        variables: vec![variable("GAME_PORT"), variable("TOKEN")],
        targets: vec![ArrowTarget {
            platform: PLATFORM.into(),
            requirement: ArrowRequirement::default(),
            lifecycle,
            methods: vec![],
        }],
        ..ArrowDetail::default()
    }
}

fn with_update(state: ArrowState) -> ArrowDetail {
    ArrowDetail {
        available: Some(AvailableVersion {
            reference: "v2".into(),
            commit: String::new(),
        }),
        ..game(state)
    }
}

fn run(method: &str) -> ActiveRun {
    ActiveRun {
        method: method.into(),
        steps: vec![StepProgress {
            index: 0,
            title: "Copying".into(),
            status: StepStatus::Running,
            step_type: "run".into(),
            error: None,
            note: None,
            output: None,
        }],
        ..ActiveRun::default()
    }
}

fn job(
    verb: DownloadVerb,
    stage: DownloadStage,
    position: Option<u32>,
) -> HostDownloads {
    let failed = stage == DownloadStage::Failed;
    let is_switch = verb == DownloadVerb::Switch;
    HostDownloads {
        queue: DownloadQueue {
            paused: false,
            jobs: vec![DownloadJob {
                id: "j".into(),
                namespace: GAME.into(),
                verb,
                stage,
                position,
                switch_to: is_switch.then(|| "github.com/acme/game@nightly".into()),
                failure: failed.then(|| DownloadFailure {
                    code: "step_failed".into(),
                    message: "a step of the arrow failed".into(),
                    detail: None,
                }),
                ..DownloadJob::default()
            }],
        },
        ..HostDownloads::default()
    }
}

fn row_with(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
) -> ActionRow {
    action_row(detail, downloads, PLATFORM, &Translator::default())
}

fn row(detail: &ArrowDetail) -> ActionRow {
    row_with(detail, &HostDownloads::default())
}

fn runs(names: &[&str]) -> Vec<Action> {
    names
        .iter()
        .map(|name| Action::Run((*name).into()))
        .collect()
}

fn preview(
    steps: &[&str],
    variables: &[&str],
) -> Option<StepPreview> {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_string()).collect();
    Some(StepPreview {
        steps: owned(steps),
        variables: owned(variables),
    })
}

fn install_preview() -> Option<StepPreview> {
    preview(&["Unpack", "Accept"], &["TOKEN"])
}

fn running_block(verb: &str) -> Option<ProgressBlock> {
    Some(ProgressBlock {
        verb: verb.into(),
        line: "1/1 - Copying".into(),
        share: Some(0.5),
        ..ProgressBlock::default()
    })
}

#[test]
fn an_arrow_that_is_not_installed_can_be_installed_or_added() {
    let expected = ActionRow {
        main: Some(Action::Install),
        info: install_preview(),
        ..ActionRow::default()
    };
    assert_eq!(row(&game(S::Absent)), expected);
    for state in [S::Absent, S::Ready] {
        let browsed = ArrowDetail {
            user_installed: false,
            ..game(state)
        };
        assert_eq!(
            row(&browsed),
            ActionRow {
                icons: vec![Action::AddToLibrary],
                ..expected.clone()
            }
        );
    }
}

#[test]
fn an_installed_arrow_starts_and_lists_its_methods_in_the_manifests_order() {
    assert_eq!(
        row(&game(S::Ready)),
        ActionRow {
            main: Some(Action::Start),
            info: preview(&["Serve"], &["GAME_PORT"]),
            menu: runs(&["wipe", "restore", "map"]),
            ..ActionRow::default()
        }
    );
}

#[test]
fn an_update_takes_the_main_button_and_start_becomes_an_icon() {
    for detail in [with_update(S::Ready), game(S::Outdated)] {
        assert_eq!(
            row(&detail),
            ActionRow {
                main: Some(Action::Update),
                info: preview(&["Unpack"], &[]),
                icons: vec![Action::Start],
                menu: runs(&["wipe", "restore", "map"]),
                ..ActionRow::default()
            }
        );
    }
}

#[test]
fn a_running_arrow_stops_and_its_menu_has_restart_then_what_runs_beside_it() {
    let mut menu = vec![Action::Restart];
    menu.extend(runs(&["backup", "announce", "map"]));
    let running = ActionRow {
        main: Some(Action::Stop),
        menu,
        ..ActionRow::default()
    };
    let up = ArrowDetail {
        active_run: Some(run("_execute")),
        ..game(S::Running)
    };
    assert_eq!(row(&up), running);
    assert_eq!(row(&with_update(S::Running)), running);
}

#[test]
fn a_method_beside_a_running_arrow_shows_its_progress_beside_stop() {
    let beside = ArrowDetail {
        active_run: Some(run("_execute")),
        side_run: Some(run("backup")),
        ..game(S::Running)
    };
    assert_eq!(
        row(&beside),
        ActionRow {
            main: Some(Action::Stop),
            block: running_block("backup"),
            ..ActionRow::default()
        }
    );
}

#[test]
fn an_arrow_that_needs_attention_only_stops() {
    assert_eq!(
        row(&game(S::Detached)),
        ActionRow {
            main: Some(Action::Stop),
            ..ActionRow::default()
        }
    );
}

#[test]
fn an_arrow_just_uninstalled_can_be_installed_again() {
    assert_eq!(
        row(&game(S::Removed)),
        ActionRow {
            main: Some(Action::Reinstall),
            info: install_preview(),
            ..ActionRow::default()
        }
    );
}

#[test]
fn any_other_method_that_runs_takes_the_place_of_every_button() {
    for (state, method, verb) in [
        (S::Installing, "_install", "Installing"),
        (S::Updating, "_update", "Updating"),
        (S::Stopping, "_stop", "Stopping"),
        (S::Draining, "_execute", "Draining"),
        (S::Uninstalling, "_uninstall", "Uninstalling"),
        (S::Running, "wipe", "wipe"),
    ] {
        let working = ArrowDetail {
            active_run: Some(run(method)),
            ..game(state)
        };
        assert_eq!(
            row(&working),
            ActionRow {
                block: running_block(verb),
                ..ActionRow::default()
            }
        );
    }
}

fn job_buttons_of(row: &ActionRow) -> Vec<JobButton> {
    row.block.clone().unwrap().buttons
}

#[test]
fn an_arrow_that_is_not_installed_has_only_the_block_of_its_job() {
    let waiting = job(DownloadVerb::Install, DownloadStage::Queued, Some(1));
    let shown = row_with(&game(S::Absent), &waiting);
    assert_eq!(
        job_buttons_of(&shown),
        [JobButton::DownloadNow, JobButton::Cancel]
    );
    assert_eq!(
        ActionRow {
            block: None,
            ..shown
        },
        ActionRow::default()
    );
}

#[test]
fn an_update_that_downloads_leaves_start_and_stop_where_they_were() {
    let downloading = job(DownloadVerb::Update, DownloadStage::Downloading, Some(0));
    let ready = row_with(&with_update(S::Ready), &downloading);
    assert_eq!(ready.main, Some(Action::Start));
    assert_eq!(ready.icons, []);
    assert_eq!(ready.menu, runs(&["wipe", "restore", "map"]));
    assert_eq!(
        job_buttons_of(&ready),
        [JobButton::Pause, JobButton::Cancel]
    );
    let running = row_with(&with_update(S::Running), &downloading);
    assert_eq!(running.main, Some(Action::Stop));
    assert_eq!(running.block, ready.block);
}

#[test]
fn nothing_starts_while_a_switch_waits() {
    let waiting = job(DownloadVerb::Switch, DownloadStage::Queued, Some(1));
    let shown = row_with(&with_update(S::Ready), &waiting);
    assert!(shown.block.is_some());
    assert_eq!(
        ActionRow {
            block: None,
            ..shown
        },
        ActionRow::default()
    );
}

#[test]
fn once_the_steps_start_the_job_takes_the_place_of_every_button() {
    let installing = job(DownloadVerb::Update, DownloadStage::Installing, None);
    let detail = ArrowDetail {
        active_run: Some(run("_update")),
        ..with_update(S::Updating)
    };
    assert_eq!(
        row_with(&detail, &installing),
        ActionRow {
            block: running_block("Updating").map(|block| ProgressBlock {
                job_id: Some("j".into()),
                ..block
            }),
            ..ActionRow::default()
        }
    );
}

#[test]
fn a_failed_job_says_why_and_the_main_button_asks_for_the_same_again() {
    let failure = Some(JobFailure {
        job_id: "j".into(),
        message: "a step of the arrow failed".into(),
    });
    let switch = Action::Switch {
        to: "nightly".into(),
    };
    for (detail, verb, main, icons) in [
        (
            game(S::Absent),
            DownloadVerb::Install,
            Action::Install,
            vec![],
        ),
        (
            with_update(S::Ready),
            DownloadVerb::Update,
            Action::Update,
            vec![Action::Start],
        ),
        (
            game(S::Ready),
            DownloadVerb::Switch,
            switch,
            vec![Action::Start],
        ),
    ] {
        let mut downloads = job(verb, DownloadStage::Failed, None);
        let shown = row_with(&detail, &downloads);
        assert_eq!(
            (&shown.main, &shown.icons, &shown.failure),
            (&Some(main), &icons, &failure)
        );
        downloads.closed_failures.insert("j".into());
        assert_eq!(row_with(&detail, &downloads), row(&detail));
    }
}

#[test]
fn an_arrow_without_execute_has_only_its_menu() {
    let tool = ArrowDetail {
        methods: Some(
            methods()
                .into_iter()
                .filter(|method| method.name != "execute")
                .collect(),
        ),
        ..game(S::Ready)
    };
    assert_eq!(
        row(&tool),
        ActionRow {
            menu: runs(&["wipe", "restore", "map"]),
            ..ActionRow::default()
        }
    );
    let updated = ArrowDetail {
        state: S::Outdated,
        ..tool
    };
    assert_eq!(row(&updated).icons, []);
}

#[test]
fn quivers_own_arrows_only_install_and_update() {
    for name in ["quiver.desktop", "quiver.core"] {
        let own = |detail: ArrowDetail| ArrowDetail {
            namespace: format!("github.com/rabbytesoftware/{name}@stable"),
            ..detail
        };
        for state in [S::Ready, S::Running, S::Detached] {
            assert_eq!(row(&own(game(state))), ActionRow::default());
        }
        for (detail, main, info) in [
            (
                with_update(S::Ready),
                Action::Update,
                preview(&["Unpack"], &[]),
            ),
            (game(S::Absent), Action::Install, install_preview()),
            (game(S::Removed), Action::Install, install_preview()),
        ] {
            assert_eq!(
                row(&own(detail)),
                ActionRow {
                    main: Some(main),
                    info,
                    ..ActionRow::default()
                }
            );
        }
    }
}

#[test]
fn an_older_host_offers_the_manifests_methods_by_name() {
    let mut older = ArrowDetail {
        methods: None,
        ..game(S::Ready)
    };
    older.targets[0].methods = ["wipe", "map", "restore"]
        .map(|name| crate::domain::ArrowMethod {
            name: name.into(),
            description: String::new(),
            available_in: vec![S::Ready],
            steps: vec![],
        })
        .to_vec();
    let shown = row(&older);
    assert_eq!(shown.main, Some(Action::Start));
    assert_eq!(shown.menu, runs(&["map", "restore", "wipe"]));
}

#[test]
fn inspect_lists_every_method_in_the_contracts_order() {
    let names: Vec<String> = super::super::inspected_methods(&game(S::Ready), PLATFORM)
        .into_iter()
        .map(|method| method.name)
        .collect();
    assert_eq!(
        names,
        [
            "install",
            "update",
            "start",
            "stop",
            "uninstall",
            "wipe",
            "backup",
            "restore",
            "announce",
            "map"
        ]
    );
}
