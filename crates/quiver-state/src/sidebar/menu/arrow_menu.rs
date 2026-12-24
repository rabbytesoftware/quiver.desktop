use super::{ArrowNow, MenuCommand, MenuItem, MenuLabel, MenuLine};
use crate::arrow_details::banner::Action;
use crate::domain::{target_for_platform, ArrowDetail};
use crate::i18n::en::{arrow, sidebar as text};
use crate::library::tree::LibraryTree;
use crate::tile::Interface;

#[derive(Clone, Debug)]
pub struct ArrowMenu {
    arrow: ArrowDetail,
    actions: Vec<Action>,
    interface: Interface,
    has_definition: bool,
}

impl ArrowMenu {
    pub fn of(
        arrow: ArrowDetail,
        now: &ArrowNow<'_>,
    ) -> Self {
        Self {
            actions: now.offer(&arrow).into_actions(),
            interface: now.interface(),
            has_definition: target_for_platform(&arrow.targets, now.platform).is_some(),
            arrow,
        }
    }

    pub(super) fn without_actions(self) -> Self {
        Self {
            actions: Vec::new(),
            ..self
        }
    }

    pub fn of_row(
        &self,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        MenuLine::separated([
            self.actions(),
            self.extras(),
            self.placing(tree),
            [self.adding(), self.dialogs()].concat(),
        ])
    }

    pub fn of_card(&self) -> Vec<MenuLine> {
        MenuLine::separated([
            Self::only_open(),
            self.actions(),
            self.extras(),
            [self.adding(), self.dialogs()].concat(),
        ])
    }

    pub fn only_open() -> Vec<MenuLine> {
        vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)]
    }

    pub fn of_first_launch() -> Vec<MenuLine> {
        MenuLine::separated([Self::only_open(), vec![MenuLine::acting(Action::Install)]])
    }

    fn actions(&self) -> Vec<MenuLine> {
        self.acting(|action| !matches!(action, Action::Run(_) | Action::AddToLibrary))
    }

    fn extras(&self) -> Vec<MenuLine> {
        let mut extras = self.acting(|action| matches!(action, Action::Run(_)));
        extras.extend(self.own_window());
        extras
    }

    fn adding(&self) -> Vec<MenuLine> {
        self.acting(|action| *action == Action::AddToLibrary)
    }

    fn acting(
        &self,
        is_wanted: impl Fn(&Action) -> bool,
    ) -> Vec<MenuLine> {
        let wanted = self.actions.iter().filter(|action| is_wanted(action));
        wanted.cloned().map(MenuLine::acting).collect()
    }

    fn own_window(&self) -> Option<MenuLine> {
        let is_showing = self.interface == Interface::Window;
        is_showing.then(|| MenuLine::named(text::MENU_OPEN_WINDOW, MenuCommand::OpenWindow))
    }

    fn placing(
        &self,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        if !tree.holds(&self.arrow.namespace) {
            return Vec::new();
        }
        vec![
            MenuLine::named(text::MENU_NEW_FOLDER, MenuCommand::NewFolder),
            MenuLine::Submenu(MenuLabel::Text(text::MENU_MOVE_TO), self.places(tree)),
        ]
    }

    fn places(
        &self,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        let current = tree
            .folder_of(&self.arrow.namespace)
            .map(|folder| folder.id.as_str());
        let top_level = MenuLine::Item(MenuItem {
            label: MenuLabel::Text(text::MENU_TOP_LEVEL),
            command: MenuCommand::MoveToTopLevel,
            is_checked: current.is_none(),
        });
        let folders = tree.folders().map(|folder| {
            MenuLine::Item(MenuItem {
                label: MenuLabel::Own(folder.name.clone()),
                command: MenuCommand::MoveToFolder(folder.id.clone()),
                is_checked: current == Some(folder.id.as_str()),
            })
        });
        let heading = MenuLine::Heading(MenuLabel::About(
            text::MENU_MOVE_NAME_TO,
            self.arrow.name.clone(),
        ));
        MenuLine::separated([
            [heading, top_level].into_iter().chain(folders).collect(),
            vec![MenuLine::named(
                text::MENU_NEW_FOLDER_MORE,
                MenuCommand::MoveToNewFolder,
            )],
        ])
    }

    fn dialogs(&self) -> Vec<MenuLine> {
        let settings = MenuLine::named(text::MENU_SETTINGS, MenuCommand::ArrowSettings);
        let inspect = MenuLine::named(text::MENU_INSPECT, MenuCommand::Inspect);
        let has_settings = self.arrow.user_installed || !self.arrow.variables.is_empty();
        let settings = has_settings.then_some(settings);
        let inspect = self.has_definition.then_some(inspect);
        [settings, inspect].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, job, run, with_update, GAME, PLATFORM};
    use crate::domain::{
        ActiveRun, ArrowEntry, ArrowState, ArrowSurface, DownloadStage, DownloadVerb, SurfaceMode,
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
            downloads,
            platform: PLATFORM,
        };
        ArrowMenu::of(arrow.clone(), &now)
    }

    fn menu(arrow: ArrowDetail) -> ArrowMenu {
        menu_with(arrow, &plain(GAME), &HostDownloads::default())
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
            side_run: Some(run("backup")),
            ..game(ArrowState::Running)
        };
        for (arrow, actions, own) in [
            (game(ArrowState::Absent), vec![Action::Install], &[][..]),
            (game(ArrowState::Ready), vec![Action::Start], &at_rest),
            (
                with_update(ArrowState::Ready),
                vec![Action::Update, Action::Start],
                &at_rest,
            ),
            (
                game(ArrowState::Outdated),
                vec![Action::Update, Action::Start],
                &at_rest,
            ),
            (
                game(ArrowState::Running),
                vec![Action::Stop, Action::Restart],
                &["backup", "announce", "map"],
            ),
            (game(ArrowState::Detached), vec![Action::Stop], &[]),
            (game(ArrowState::Removed), vec![Action::Reinstall], &[]),
            (game(ArrowState::Installing), vec![], &[]),
            (game(ArrowState::Updating), vec![], &[]),
            (game(ArrowState::Stopping), vec![], &[]),
            (game(ArrowState::Draining), vec![], &[]),
            (game(ArrowState::Uninstalling), vec![], &[]),
            (wiping, vec![], &[]),
            (beside, vec![Action::Stop], &[]),
        ] {
            let case = format!("{:?} {:?}", arrow.state, arrow.active_run);
            let menu = menu(arrow);
            let (actions, own) = (acting(&actions), methods(own));
            let row = MenuLine::separated([
                actions.clone(),
                own.clone(),
                placing(&[], &MenuCommand::MoveToTopLevel),
                dialogs(),
            ]);
            let card = MenuLine::separated([ArrowMenu::only_open(), actions, own, dialogs()]);
            assert_eq!(menu.of_row(&library), row, "{case}");
            assert_eq!(menu.of_card(), card, "{case}");
        }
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
            side_run: Some(run("backup")),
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
        let own = |arrow| ArrowDetail {
            namespace: "github.com/rabbytesoftware/quiver.desktop@stable".into(),
            ..arrow
        };
        for (arrow, actions) in [
            (game(ArrowState::Ready), &[][..]),
            (with_update(ArrowState::Ready), &[Action::Update]),
            (game(ArrowState::Running), &[]),
        ] {
            assert_eq!(
                menu(own(arrow)).of_card(),
                MenuLine::separated([ArrowMenu::only_open(), acting(actions), dialogs()])
            );
        }
    }

    #[test]
    fn the_first_launch_card_can_be_opened_and_installed() {
        assert_eq!(
            ArrowMenu::of_first_launch(),
            MenuLine::separated([ArrowMenu::only_open(), acting(&[Action::Install])])
        );
    }
}
