use super::{MenuCommand, MenuItem, MenuLabel, MenuLine};
use crate::arrow_details::actions::ArrowAction;
use crate::arrow_details::{compute_actions, ArrowActionKind, ArrowFacts, RunState};
use crate::domain::is_quiver_own_component;
use crate::i18n::en::{arrow, sidebar as text};
use crate::library::tree::LibraryTree;
use crate::tile::Interface;

use ArrowActionKind as K;

#[derive(Clone, Copy, Debug)]
pub struct ArrowMenu<'a> {
    pub facts: &'a ArrowFacts,
    pub methods: &'a [String],
    pub interface: Interface,
}

impl ArrowMenu<'_> {
    pub fn of_row(
        &self,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        MenuLine::separated([
            self.actions(),
            self.extras(),
            self.placing(tree),
            self.dialogs(),
        ])
    }

    pub fn of_card(&self) -> Vec<MenuLine> {
        MenuLine::separated([
            vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)],
            self.actions(),
            self.extras(),
            self.dialogs(),
        ])
    }

    pub fn of_card_at_work() -> Vec<MenuLine> {
        vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)]
    }

    pub fn of_first_launch() -> Vec<MenuLine> {
        MenuLine::separated([
            vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)],
            vec![MenuLine::named(
                arrow::ACTION_INSTALL,
                MenuCommand::Run(K::Install),
            )],
        ])
    }

    pub fn of_found_card(can_add: bool) -> Vec<MenuLine> {
        let install = MenuLine::named(arrow::ACTION_INSTALL, MenuCommand::Run(K::Install));
        let add = MenuLine::named(
            arrow::ACTION_ADD_TO_LIBRARY,
            MenuCommand::Run(K::AddToLibrary),
        );
        MenuLine::separated([
            vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)],
            vec![install],
            can_add.then_some(add).into_iter().collect(),
        ])
    }

    fn actions(&self) -> Vec<MenuLine> {
        compute_actions(self.facts)
            .iter()
            .filter(|action| self.offers(action))
            .map(|action| MenuLine::named(action.label, MenuCommand::Run(action.kind)))
            .collect()
    }

    fn offers(
        &self,
        action: &ArrowAction,
    ) -> bool {
        if action.force_disabled || action.force_busy {
            return false;
        }
        match action.kind {
            K::AddToLibrary | K::RemoveFromLibrary | K::Uninstall => false,
            K::Install | K::Reinstall | K::Update => true,
            K::Execute | K::Stop | K::Restart => !self.is_quivers_own(),
        }
    }

    fn extras(&self) -> Vec<MenuLine> {
        let methods = self.methods.iter().map(|name| {
            MenuLine::labelled(
                MenuLabel::Own(name.clone()),
                MenuCommand::RunMethod(name.clone()),
            )
        });
        methods.chain(self.own_window()).collect()
    }

    fn own_window(&self) -> Option<MenuLine> {
        let is_showing =
            self.facts.state == RunState::Running && self.interface == Interface::Window;
        is_showing.then(|| MenuLine::named(text::MENU_OPEN_WINDOW, MenuCommand::OpenWindow))
    }

    fn placing(
        &self,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        if !tree.holds(&self.facts.namespace) {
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
            .folder_of(&self.facts.namespace)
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
            self.facts.name.clone(),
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
        let is_kept = self.facts.user_installed;
        let has_settings = is_kept || !self.facts.variable_names.is_empty();
        let library = (!is_kept && !self.is_quivers_own()).then(|| {
            MenuLine::named(
                arrow::ACTION_ADD_TO_LIBRARY,
                MenuCommand::Run(K::AddToLibrary),
            )
        });
        let settings =
            has_settings.then(|| MenuLine::named(text::MENU_SETTINGS, MenuCommand::ArrowSettings));
        let inspect = self
            .facts
            .lifecycle
            .as_ref()
            .map(|_| MenuLine::named(text::MENU_INSPECT, MenuCommand::Inspect));
        [library, settings, inspect].into_iter().flatten().collect()
    }

    fn is_quivers_own(&self) -> bool {
        is_quiver_own_component(&self.facts.namespace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::facts::fixtures::{discovered, installed};
    use crate::i18n::Key;
    use crate::library::tree::fixtures::{folder, tree};
    use crate::library::tree::TreeNode;

    const CADDY: &str = "github.com/rabbyte/caddy@stable";

    fn menu<'a>(
        facts: &'a ArrowFacts,
        methods: &'a [String],
    ) -> ArrowMenu<'a> {
        ArrowMenu {
            facts,
            methods,
            interface: Interface::None,
        }
    }

    fn run(
        label: Key,
        kind: ArrowActionKind,
    ) -> MenuLine {
        MenuLine::named(label, MenuCommand::Run(kind))
    }

    fn start() -> MenuLine {
        run(arrow::ACTION_START, K::Execute)
    }

    fn open_page() -> MenuLine {
        MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)
    }

    fn method(name: &str) -> MenuLine {
        MenuLine::labelled(
            MenuLabel::Own(name.into()),
            MenuCommand::RunMethod(name.into()),
        )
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
            MenuLine::Heading(MenuLabel::About(text::MENU_MOVE_NAME_TO, "Caddy".into())),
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

    fn inspect() -> MenuLine {
        MenuLine::named(text::MENU_INSPECT, MenuCommand::Inspect)
    }

    fn dialogs() -> Vec<MenuLine> {
        vec![
            MenuLine::named(text::MENU_SETTINGS, MenuCommand::ArrowSettings),
            inspect(),
        ]
    }

    #[test]
    fn a_card_of_something_found_offers_to_install_it_and_to_keep_it() {
        let install = run(arrow::ACTION_INSTALL, K::Install);
        let add = run(arrow::ACTION_ADD_TO_LIBRARY, K::AddToLibrary);
        let separator = || MenuLine::Separator;
        for (can_add, expected) in [
            (
                true,
                vec![open_page(), separator(), install.clone(), separator(), add],
            ),
            (false, vec![open_page(), separator(), install.clone()]),
        ] {
            assert_eq!(ArrowMenu::of_found_card(can_add), expected);
        }
    }

    #[test]
    fn a_row_offers_what_its_arrow_can_do_now() {
        let library = tree(vec![TreeNode::arrow(CADDY)]);
        let custom = ["zip".to_owned(), "add_service".to_owned()];
        for (state, methods, actions) in [
            (RunState::Ready, &[][..], vec![start()]),
            (RunState::Ready, &custom[..], vec![start()]),
            (
                RunState::Running,
                &[][..],
                vec![
                    run(arrow::ACTION_STOP, K::Stop),
                    run(arrow::ACTION_RESTART, K::Restart),
                ],
            ),
            (RunState::Installing, &[][..], vec![]),
        ] {
            let facts = installed(state);
            let expected = MenuLine::separated([
                actions,
                methods.iter().map(|name| method(name)).collect(),
                placing(&[], &MenuCommand::MoveToTopLevel),
                dialogs(),
            ]);
            assert_eq!(
                menu(&facts, methods).of_row(&library),
                expected,
                "{state:?} {methods:?}"
            );
        }
    }

    #[test]
    fn moving_marks_where_the_arrow_is() {
        let library = tree(vec![folder("web", &[CADDY]), folder("db", &[])]);
        let facts = installed(RunState::Installing);
        assert_eq!(
            menu(&facts, &[]).of_row(&library),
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
        let facts = installed(RunState::Ready);
        assert_eq!(
            menu(&facts, &[]).of_row(&tree(vec![])),
            MenuLine::separated([vec![start()], dialogs()])
        );
    }

    #[test]
    fn a_window_of_its_own_needs_a_running_interface() {
        let own_window = MenuLine::named(text::MENU_OPEN_WINDOW, MenuCommand::OpenWindow);
        let running = vec![
            run(arrow::ACTION_STOP, K::Stop),
            run(arrow::ACTION_RESTART, K::Restart),
        ];
        for (state, interface, actions, extras) in [
            (
                RunState::Running,
                Interface::Window,
                running.clone(),
                vec![own_window],
            ),
            (RunState::Running, Interface::None, running, vec![]),
            (RunState::Ready, Interface::Window, vec![start()], vec![]),
        ] {
            let facts = installed(state);
            let card = ArrowMenu {
                interface,
                ..menu(&facts, &[])
            };
            assert_eq!(
                card.of_card(),
                MenuLine::separated([vec![open_page()], actions, extras, dialogs()]),
                "{state:?} {interface:?}"
            );
        }
    }

    #[test]
    fn a_card_of_a_found_arrow_can_be_installed_or_added() {
        let add = run(arrow::ACTION_ADD_TO_LIBRARY, K::AddToLibrary);
        assert_eq!(
            menu(&discovered(), &[]).of_card(),
            [
                open_page(),
                MenuLine::Separator,
                run(arrow::ACTION_INSTALL, K::Install),
                MenuLine::Separator,
                add,
                inspect(),
            ]
        );
    }

    #[test]
    fn quivers_own_arrow_is_only_installed_and_updated() {
        let own = |state| ArrowFacts {
            namespace: "github.com/rabbytesoftware/quiver.desktop@stable".into(),
            ..installed(state)
        };
        for (state, actions) in [
            (RunState::Ready, vec![]),
            (
                RunState::Outdated,
                vec![run(arrow::ACTION_UPDATE, K::Update)],
            ),
            (RunState::Running, vec![]),
        ] {
            assert_eq!(
                menu(&own(state), &[]).of_card(),
                MenuLine::separated([vec![open_page()], actions, dialogs()]),
                "{state:?}"
            );
        }
    }

    #[test]
    fn the_first_launch_card_can_be_opened_and_installed() {
        assert_eq!(
            ArrowMenu::of_first_launch(),
            [
                open_page(),
                MenuLine::Separator,
                run(arrow::ACTION_INSTALL, K::Install),
            ]
        );
    }
}
