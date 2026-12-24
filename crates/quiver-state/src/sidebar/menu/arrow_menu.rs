use super::{MenuCommand, MenuItem, MenuLabel, MenuLine};
use crate::arrow_details::{compute_actions, ArrowAction, ArrowActionKind, ArrowFacts, RunState};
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

    pub fn of_first_launch() -> Vec<MenuLine> {
        MenuLine::separated([
            vec![MenuLine::named(arrow::ACTION_OPEN, MenuCommand::OpenPage)],
            vec![MenuLine::named(
                arrow::ACTION_INSTALL,
                MenuCommand::Run(K::Install),
            )],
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
    use super::super::menu_line::fixtures::written;
    use super::*;
    use crate::arrow_details::facts::fixtures::{discovered, installed};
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

    #[test]
    fn a_row_offers_what_its_arrow_can_do_now() {
        let library = tree(vec![TreeNode::arrow(CADDY)]);
        let placing = "New folder|Move to([Move Caddy to]|✓Library|-|New folder…)";
        for (state, methods, expected) in [
            (RunState::Ready, vec![], "Start|-|"),
            (
                RunState::Ready,
                vec!["zip".to_owned(), "add_service".to_owned()],
                "Start|-|zip|add_service|-|",
            ),
            (RunState::Running, vec![], "Stop|Restart|-|"),
            (RunState::Installing, vec![], ""),
        ] {
            let facts = installed(state);
            assert_eq!(
                written(&menu(&facts, &methods).of_row(&library)),
                format!("{expected}{placing}|-|Settings…|Inspect…"),
                "{state:?}"
            );
        }
    }

    #[test]
    fn moving_marks_where_the_arrow_is() {
        let library = tree(vec![folder("web", &[CADDY]), folder("db", &[])]);
        let facts = installed(RunState::Installing);
        let lines = menu(&facts, &[]).of_row(&library);
        assert_eq!(
            written(&lines),
            "New folder|Move to([Move Caddy to]|Library|✓WEB|DB|-|New folder…)|-|Settings…|Inspect…"
        );
    }

    #[test]
    fn an_extension_stays_under_its_app() {
        let facts = installed(RunState::Ready);
        let lines = menu(&facts, &[]).of_row(&LibraryTree::default());
        assert_eq!(written(&lines), "Start|-|Settings…|Inspect…");
    }

    #[test]
    fn a_window_of_its_own_needs_a_running_interface() {
        for (state, interface, expected) in [
            (RunState::Running, Interface::Window, true),
            (RunState::Running, Interface::None, false),
            (RunState::Ready, Interface::Window, false),
        ] {
            let facts = installed(state);
            let lines = ArrowMenu {
                interface,
                ..menu(&facts, &[])
            }
            .of_card();
            let has_window = lines
                .iter()
                .any(|line| line.command() == Some(&MenuCommand::OpenWindow));
            assert_eq!(has_window, expected, "{state:?} {interface:?}");
        }
    }

    #[test]
    fn a_card_opens_its_page_first() {
        let known = installed(RunState::Ready);
        let found = discovered();
        for (facts, expected) in [
            (&known, "Open|-|Start|-|Settings…|Inspect…"),
            (&found, "Open|-|Install|-|Add to Library|Inspect…"),
        ] {
            assert_eq!(written(&menu(facts, &[]).of_card()), expected);
        }
    }

    #[test]
    fn quivers_own_arrow_is_only_installed_and_updated() {
        let own = |state| ArrowFacts {
            namespace: "github.com/rabbytesoftware/quiver.desktop@stable".into(),
            ..installed(state)
        };
        for (state, expected) in [
            (RunState::Ready, "Open|-|Settings…|Inspect…"),
            (RunState::Outdated, "Open|-|Update|-|Settings…|Inspect…"),
            (RunState::Running, "Open|-|Settings…|Inspect…"),
        ] {
            assert_eq!(written(&menu(&own(state), &[]).of_card()), expected);
        }
    }

    #[test]
    fn the_first_launch_card_can_be_opened_and_installed() {
        assert_eq!(written(&ArrowMenu::of_first_launch()), "Open|-|Install");
    }
}
