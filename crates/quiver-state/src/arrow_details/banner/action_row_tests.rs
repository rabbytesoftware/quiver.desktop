use super::*;
use crate::arrow_details::banner::example_game::*;
use crate::arrow_details::steps::StepLine;
use crate::domain::{ArrowState, DownloadStage, DownloadVerb};
use crate::downloads::JobButton;
use ArrowState as S;

fn row_with(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
) -> ActionRow {
    action_row(
        detail,
        downloads,
        PLATFORM,
        str::to_owned,
        &Translator::default(),
    )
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
    let line = |title: &&str| StepLine {
        title: (*title).into(),
        line: Some("Runs a command.".into()),
    };
    Some(StepPreview {
        steps: steps.iter().map(line).collect(),
        variables: variables.iter().map(|name| (*name).into()).collect(),
    })
}

fn install_preview() -> Option<StepPreview> {
    preview(&["Unpack", "Accept"], &["TOKEN"])
}

fn running_block(verb: &str) -> Option<ProgressBlock> {
    Some(ProgressBlock {
        verb: verb.into(),
        line: "1/1 - Copying".into(),
        details: "1/1 - Copying".into(),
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
    let browsed = ArrowDetail {
        user_installed: false,
        ..game(S::Absent)
    };
    assert_eq!(
        row(&browsed),
        ActionRow {
            icons: vec![Action::AddToLibrary],
            ..expected
        }
    );
}

#[test]
fn an_arrow_that_came_with_another_is_not_offered_for_install() {
    for (state, main, icons) in [
        (S::Ready, Action::Start, vec![Action::AddToLibrary]),
        (
            S::Outdated,
            Action::Update,
            vec![Action::Start, Action::AddToLibrary],
        ),
    ] {
        let needed = ArrowDetail {
            user_installed: false,
            ..game(state)
        };
        let shown = row(&needed);
        assert_eq!((shown.main, shown.icons), (Some(main), icons), "{state:?}");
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
        beside_run: Some(run("backup")),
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
fn after_a_failed_job_the_main_button_asks_for_the_same_again() {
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
        assert_eq!((shown.main, shown.icons), (Some(main), icons));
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
fn a_switch_of_quivers_own_arrows_that_failed_is_offered_again() {
    for name in ["quiver.desktop", "quiver.core"] {
        let own = ArrowDetail {
            namespace: format!("github.com/rabbytesoftware/{name}@stable"),
            ..game(S::Ready)
        };
        let mut downloads = job(DownloadVerb::Switch, DownloadStage::Failed, None);
        downloads.queue.jobs[0].namespace = own.namespace.clone();
        let again = Action::Switch {
            to: "nightly".into(),
        };
        assert_eq!(
            row_with(&own, &downloads),
            ActionRow {
                main: Some(again),
                ..ActionRow::default()
            }
        );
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
