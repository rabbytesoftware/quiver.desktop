use super::{ArrowMenu, ArrowNow, MenuLine};
use crate::arrow_details::live::known_by_row;
use crate::domain::ArrowDetail;
use crate::library::tree::LibraryTree;
use crate::sidebar::ArrowRow;

impl ArrowRow {
    pub fn menu(
        &self,
        now: &ArrowNow<'_>,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        let is_known = now.read.is_some() || self.has_state;
        let arrow = ArrowDetail {
            namespace: self.entry.namespace.clone(),
            name: self.entry.name.clone(),
            user_installed: true,
            ..now.detail().unwrap_or_else(|| known_by_row(&self.entry))
        };
        let menu = ArrowMenu::of(arrow, now);
        match is_known {
            true => menu.of_row(tree),
            false => menu.without_actions().of_row(tree),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{GAME, PLATFORM};
    use crate::arrow_details::banner::Action;
    use crate::arrow_details::removal::Removal;
    use crate::domain::{ArrowEntry, ArrowState};
    use crate::downloads::HostDownloads;
    use crate::library::fixtures::plain;
    use crate::library::tree::fixtures::tree;
    use crate::library::tree::TreeNode;
    use crate::sidebar::menu::MenuCommand;

    fn offered(
        state: ArrowState,
        has_state: bool,
    ) -> Vec<MenuCommand> {
        let entry = ArrowEntry {
            state,
            ..plain(GAME)
        };
        let row = ArrowRow {
            folder: None,
            app: None,
            type_label: None,
            extensions: Vec::new(),
            is_folded: false,
            has_state,
            job: None,
            entry,
        };
        let now = ArrowNow {
            read: None,
            row: Some(&row.entry),
            entries: &[],
            is_leaving: false,
            downloads: &HostDownloads::default(),
            platform: PLATFORM,
        };
        let lines = row.menu(&now, &tree(vec![TreeNode::arrow(GAME)]));
        let acts = lines.into_iter().filter_map(|line| match line {
            MenuLine::Item(item) => match item.command {
                command @ (MenuCommand::Act(_) | MenuCommand::Remove(_)) => Some(command),
                _ => None,
            },
            _ => None,
        });
        acts.collect()
    }

    #[test]
    fn a_row_whose_state_is_not_known_offers_nothing_that_depends_on_it() {
        let known = [
            MenuCommand::Act(Action::Install),
            MenuCommand::Remove(Removal::RemoveFromLibrary),
        ];
        assert_eq!(offered(ArrowState::Absent, true), known);
        assert_eq!(offered(ArrowState::Absent, false), []);
    }
}
