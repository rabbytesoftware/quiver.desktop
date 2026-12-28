use super::{ArrowNow, MenuCommand, MenuItem, MenuLabel, MenuLine};
use crate::arrow_details::banner::Action;
use crate::arrow_details::removal::Removal;
use crate::arrow_details::settings_dialog::Management;
use crate::arrow_details::unfit::is_unfit;
use crate::domain::{target_for_platform, ArrowDetail};
use crate::i18n::en::arrow_page::arrow_settings;
use crate::i18n::en::{arrow, sidebar as text};
use crate::i18n::Key;
use crate::library::tree::LibraryTree;
use crate::tile::Interface;

#[derive(Clone, Debug)]
pub struct ArrowMenu {
    arrow: ArrowDetail,
    actions: Vec<Action>,
    interface: Interface,
    has_definition: bool,
    is_unfit: bool,
    removals: Vec<Management>,
}

fn removal_label(removal: Removal) -> Key {
    match removal {
        Removal::Uninstall => arrow_settings::UNINSTALL,
        Removal::RemoveFromLibrary => arrow::ACTION_REMOVE_FROM_LIBRARY,
    }
}

impl ArrowMenu {
    pub fn of(
        arrow: ArrowDetail,
        now: &ArrowNow<'_>,
    ) -> Self {
        Self {
            actions: now.offer(&arrow).into_actions(),
            interface: now.interface(),
            is_unfit: now.is_unfit(&arrow),
            removals: now.removals(&arrow),
            has_definition: target_for_platform(&arrow.targets, now.platform).is_some(),
            arrow,
        }
    }

    pub fn listed_for(
        self,
        platforms: &[String],
        host: &str,
    ) -> Self {
        let is_unread = self.arrow.targets.is_empty();
        Self {
            is_unfit: self.is_unfit || (is_unread && is_unfit(platforms, host)),
            ..self
        }
    }

    pub(super) fn without_actions(self) -> Self {
        Self {
            actions: Vec::new(),
            removals: Vec::new(),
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
            self.removing(),
        ])
    }

    pub fn of_card(&self) -> Vec<MenuLine> {
        MenuLine::separated([
            Self::only_open(),
            self.actions(),
            self.extras(),
            [self.adding(), self.dialogs()].concat(),
            self.removing(),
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

    fn removing(&self) -> Vec<MenuLine> {
        let line = |management: &Management| {
            let key = removal_label(management.removal);
            match management.is_possible() {
                true => MenuLine::named(key, MenuCommand::Remove(management.removal)),
                false => MenuLine::Off(MenuLabel::Text(key)),
            }
        };
        self.removals.iter().map(line).collect()
    }

    fn acting(
        &self,
        is_wanted: impl Fn(&Action) -> bool,
    ) -> Vec<MenuLine> {
        let wanted = self.actions.iter().filter(|action| is_wanted(action));
        let line = |action: Action| match self.is_unfit && action.installs() {
            true => MenuLine::Off(MenuLabel::Of(action)),
            false => MenuLine::acting(action),
        };
        wanted.cloned().map(line).collect()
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
mod tests;
