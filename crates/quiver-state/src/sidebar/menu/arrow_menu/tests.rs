use super::*;
use crate::arrow_details::banner::example_game::{game, job, run, with_update, GAME, PLATFORM};
use crate::domain::{
    ActiveRun, ArrowEntry, ArrowState, ArrowSurface, DownloadStage, DownloadVerb, LastReturn,
    Outcome, SurfaceMode,
};
use crate::downloads::HostDownloads;
use crate::library::fixtures::plain;
use crate::library::tree::fixtures::{folder, tree};
use crate::library::tree::TreeNode;

fn menu_with(
    arrow: ArrowDetail,
    row: &ArrowEntry,
    downloads: &HostDownloads,
) -> ArrowMenu {
    let now = ArrowNow {
        read: Some(&arrow),
        row: Some(row),
        entries: &[],
        is_leaving: false,
        downloads,
        platform: PLATFORM,
    };
    ArrowMenu::of(arrow.clone(), &now)
}

fn row_of(arrow: &ArrowDetail) -> ArrowEntry {
    ArrowEntry {
        state: arrow.state,
        active_run: arrow.active_run.clone(),
        beside_run: arrow.beside_run.clone(),
        ..plain(GAME)
    }
}

fn menu(arrow: ArrowDetail) -> ArrowMenu {
    let row = row_of(&arrow);
    menu_with(arrow, &row, &HostDownloads::default())
}

fn methods(names: &[&str]) -> Vec<MenuLine> {
    let methods = names.iter().map(|name| Action::Run((*name).into()));
    methods.map(MenuLine::acting).collect()
}

fn acting(actions: &[Action]) -> Vec<MenuLine> {
    actions.iter().cloned().map(MenuLine::acting).collect()
}

fn own_window() -> MenuLine {
    MenuLine::named(text::MENU_OPEN_WINDOW, MenuCommand::OpenWindow)
}

fn place(
    label: MenuLabel,
    command: MenuCommand,
    current: &MenuCommand,
) -> MenuLine {
    MenuLine::Item(MenuItem {
        is_checked: command == *current,
        label,
        command,
    })
}

fn placing(
    folders: &[(&str, &str)],
    current: &MenuCommand,
) -> Vec<MenuLine> {
    let mut places = vec![
        MenuLine::Heading(MenuLabel::About(text::MENU_MOVE_NAME_TO, "Game".into())),
        place(
            MenuLabel::Text(text::MENU_TOP_LEVEL),
            MenuCommand::MoveToTopLevel,
            current,
        ),
    ];
    places.extend(folders.iter().map(|(id, name)| {
        place(
            MenuLabel::Own((*name).into()),
            MenuCommand::MoveToFolder((*id).into()),
            current,
        )
    }));
    places.push(MenuLine::Separator);
    places.push(MenuLine::named(
        text::MENU_NEW_FOLDER_MORE,
        MenuCommand::MoveToNewFolder,
    ));
    vec![
        MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
        MenuLine::Submenu(MenuLabel::Text(text::MENU_MOVE_TO), places),
    ]
}

fn dialogs() -> Vec<MenuLine> {
    vec![
        MenuLine::named(text::MENU_SETTINGS, MenuCommand::ArrowSettings),
        MenuLine::named(text::MENU_INSPECT, MenuCommand::Inspect),
    ]
}

fn removing(removals: &[Removal]) -> Vec<MenuLine> {
    let line = |removal: &Removal| {
        let label = match removal {
            Removal::Uninstall => arrow_settings::UNINSTALL,
            Removal::RemoveFromLibrary => arrow::ACTION_REMOVE_FROM_LIBRARY,
        };
        MenuLine::named(label, MenuCommand::Remove(*removal))
    };
    removals.iter().map(line).collect()
}

#[test]
fn a_row_and_a_card_offer_the_same_in_every_state() {
    let library = tree(vec![TreeNode::arrow(GAME)]);
    let at_rest = ["wipe", "restore", "map"];
    let wiping = ArrowDetail {
        active_run: Some(run("wipe")),
        ..game(ArrowState::Ready)
    };
    let beside = ArrowDetail {
        active_run: Some(run("_execute")),
        beside_run: Some(run("backup")),
        ..game(ArrowState::Running)
    };
    let (leave, uninstall) = ([Removal::RemoveFromLibrary], [Removal::Uninstall]);
    for (arrow, actions, own, removals) in [
        (
            game(ArrowState::Absent),
            vec![Action::Install],
            &[][..],
            &leave[..],
        ),
        (
            game(ArrowState::Ready),
            vec![Action::Start],
            &at_rest,
            &uninstall,
        ),
        (
            with_update(ArrowState::Ready),
            vec![Action::Update, Action::Start],
            &at_rest,
            &uninstall,
        ),
        (
            game(ArrowState::Outdated),
            vec![Action::Update, Action::Start],
            &at_rest,
            &uninstall,
        ),
        (
            game(ArrowState::Running),
            vec![Action::Stop, Action::Restart],
            &["backup", "announce", "map"],
            &[],
        ),
        (game(ArrowState::Detached), vec![Action::Stop], &[], &[]),
        (
            game(ArrowState::Removed),
            vec![Action::Reinstall],
            &[],
            &leave,
        ),
        (game(ArrowState::Installing), vec![], &[], &[]),
        (game(ArrowState::Updating), vec![], &[], &[]),
        (game(ArrowState::Stopping), vec![], &[], &[]),
        (game(ArrowState::Draining), vec![], &[], &[]),
        (game(ArrowState::Uninstalling), vec![], &[], &[]),
        (wiping, vec![], &[], &[]),
        (beside, vec![Action::Stop], &[], &[]),
    ] {
        let case = format!("{:?} {:?}", arrow.state, arrow.active_run);
        let menu = menu(arrow);
        let (actions, own) = (acting(&actions), methods(own));
        let removals = removing(removals);
        let row = MenuLine::separated([
            actions.clone(),
            own.clone(),
            placing(&[], &MenuCommand::MoveToTopLevel),
            dialogs(),
            removals.clone(),
        ]);
        let card = MenuLine::separated([ArrowMenu::only_open(), actions, own, dialogs(), removals]);
        assert_eq!(menu.of_row(&library), row, "{case}");
        assert_eq!(menu.of_card(), card, "{case}");
    }
}

#[test]
fn a_menu_offers_the_removals_the_settings_offer() {
    let failed = ArrowDetail {
        last_return: Some(LastReturn {
            method: "uninstall".into(),
            outcome: Outcome::Failed,
            ..LastReturn::default()
        }),
        ..game(ArrowState::Ready)
    };
    let menu = menu(failed);
    assert_eq!(
        menu.of_card(),
        MenuLine::separated([
            ArrowMenu::only_open(),
            acting(&[Action::Start]),
            methods(&["wipe", "restore", "map"]),
            dialogs(),
            removing(&[Removal::Uninstall, Removal::RemoveFromLibrary]),
        ])
    );
}

#[test]
fn what_another_arrow_needs_or_is_leaving_already_cannot_be_uninstalled() {
    const NEEDS_IT: &str = "github.com/acme/maps@stable";
    let needed = ArrowDetail {
        dependents: vec![NEEDS_IT.into()],
        ..game(ArrowState::Ready)
    };
    let off = MenuLine::Off(MenuLabel::Text(arrow_settings::UNINSTALL));
    for (is_leaving, removals) in [(false, vec![off]), (true, vec![])] {
        let now = ArrowNow {
            read: Some(&needed),
            row: Some(&plain(GAME)),
            entries: &[plain(NEEDS_IT)],
            is_leaving,
            downloads: &HostDownloads::default(),
            platform: PLATFORM,
        };
        assert_eq!(
            ArrowMenu::of(needed.clone(), &now).of_card(),
            MenuLine::separated([
                ArrowMenu::only_open(),
                acting(&[Action::Start]),
                methods(&["wipe", "restore", "map"]),
                dialogs(),
                removals,
            ])
        );
    }
}

#[test]
fn a_card_of_what_is_not_in_the_library_has_nothing_to_remove() {
    let found = ArrowDetail {
        user_installed: false,
        variables: Vec::new(),
        ..game(ArrowState::Absent)
    };
    let add = MenuLine::acting(Action::AddToLibrary);
    let inspect = MenuLine::named(text::MENU_INSPECT, MenuCommand::Inspect);
    assert_eq!(
        menu(found).of_card(),
        MenuLine::separated([
            ArrowMenu::only_open(),
            acting(&[Action::Install]),
            vec![add, inspect],
        ])
    );
}

#[test]
fn a_job_leaves_out_what_it_already_does() {
    use DownloadStage::{Downloading, Installing, Queued};
    use DownloadVerb::{Install, Switch, Update};
    let at_rest = ["wipe", "restore", "map"].map(|name| Action::Run(name.into()));
    let mut starts = vec![Action::Start];
    starts.extend(at_rest);
    for (arrow, verb, stage, expected) in [
        (game(ArrowState::Absent), Install, Queued, vec![]),
        (with_update(ArrowState::Ready), Update, Downloading, starts),
        (with_update(ArrowState::Ready), Update, Installing, vec![]),
        (game(ArrowState::Ready), Switch, Queued, vec![]),
        (
            game(ArrowState::Detached),
            Switch,
            Queued,
            vec![Action::Stop],
        ),
    ] {
        let case = format!("{:?} {verb:?} {stage:?}", arrow.state);
        let menu = menu_with(arrow, &plain(GAME), &job(verb, stage, Some(0)));
        assert_eq!(menu.actions, expected, "{case}");
    }
}

#[test]
fn moving_marks_where_the_arrow_is() {
    let library = tree(vec![folder("web", &[GAME]), folder("db", &[])]);
    assert_eq!(
        menu(game(ArrowState::Installing)).of_row(&library),
        MenuLine::separated([
            placing(
                &[("web", "WEB"), ("db", "DB")],
                &MenuCommand::MoveToFolder("web".into())
            ),
            dialogs(),
        ])
    );
}

#[test]
fn an_extension_stays_under_its_app() {
    assert_eq!(
        menu(game(ArrowState::Detached)).of_row(&tree(vec![])),
        MenuLine::separated([acting(&[Action::Stop]), dialogs()])
    );
}

#[test]
fn an_interface_that_answers_has_its_own_window_also_beside_a_method() {
    let row = |ready| ArrowEntry {
        state: ArrowState::Running,
        active_run: Some(ActiveRun {
            surface: Some(ArrowSurface {
                mode: SurfaceMode::Listen,
                path: "/".into(),
                ready,
            }),
            ..run("_execute")
        }),
        ..plain(GAME)
    };
    let running = ["backup", "announce", "map"];
    let beside = ArrowDetail {
        beside_run: Some(run("backup")),
        ..game(ArrowState::Running)
    };
    let with_window = [methods(&running), vec![own_window()]].concat();
    let both = [Action::Stop, Action::Restart];
    for (arrow, row, actions, extras) in [
        (game(ArrowState::Running), row(true), &both[..], with_window),
        (
            game(ArrowState::Running),
            row(false),
            &both,
            methods(&running),
        ),
        (beside, row(true), &both[..1], vec![own_window()]),
    ] {
        let menu = menu_with(arrow, &row, &HostDownloads::default());
        assert_eq!(
            menu.of_card(),
            MenuLine::separated([ArrowMenu::only_open(), acting(actions), extras, dialogs(),])
        );
    }
}

#[test]
fn quivers_own_arrow_is_only_installed_and_updated() {
    for (arrow, actions) in [
        (game(ArrowState::Absent), &[Action::Install][..]),
        (game(ArrowState::Ready), &[]),
        (with_update(ArrowState::Ready), &[Action::Update]),
        (game(ArrowState::Running), &[]),
    ] {
        for own in ["quiver.desktop", "quiver.core"] {
            let arrow = ArrowDetail {
                namespace: format!("github.com/rabbytesoftware/{own}@stable"),
                ..arrow.clone()
            };
            assert_eq!(
                menu(arrow).of_card(),
                MenuLine::separated([ArrowMenu::only_open(), acting(actions), dialogs()]),
                "{own}"
            );
        }
    }
}

#[test]
fn the_first_launch_card_can_be_opened_and_installed() {
    assert_eq!(
        ArrowMenu::of_first_launch(),
        MenuLine::separated([ArrowMenu::only_open(), acting(&[Action::Install])])
    );
}

#[test]
fn a_row_not_made_for_the_host_has_its_install_switched_off() {
    let library = tree(vec![TreeNode::arrow(GAME)]);
    let row = ArrowEntry {
        compatible_os: vec!["linux/amd64".into()],
        ..row_of(&game(ArrowState::Absent))
    };
    for (platform, install) in [
        (
            "darwin/arm64",
            MenuLine::Off(MenuLabel::Of(Action::Install)),
        ),
        ("linux/amd64", MenuLine::acting(Action::Install)),
        ("", MenuLine::acting(Action::Install)),
    ] {
        let now = ArrowNow {
            read: None,
            row: Some(&row),
            entries: &[],
            is_leaving: false,
            downloads: &HostDownloads::default(),
            platform,
        };
        let menu = ArrowMenu::of(now.detail().unwrap(), &now).of_row(&library);
        assert_eq!(menu.first(), Some(&install), "{platform}");
    }
}
