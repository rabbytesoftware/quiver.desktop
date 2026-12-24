use super::{MenuCommand, MenuItem, MenuLabel};
use crate::arrow_details::banner::Action;
use crate::i18n::Key;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuLine {
    Heading(MenuLabel),
    Item(MenuItem),
    Off(MenuLabel),
    Submenu(MenuLabel, Vec<MenuLine>),
    Separator,
}

impl MenuLine {
    pub(super) fn named(
        key: Key,
        command: MenuCommand,
    ) -> Self {
        Self::labelled(MenuLabel::Text(key), command)
    }

    pub(super) fn acting(action: Action) -> Self {
        Self::labelled(MenuLabel::Of(action.clone()), MenuCommand::Act(action))
    }

    pub(super) fn labelled(
        label: MenuLabel,
        command: MenuCommand,
    ) -> Self {
        Self::Item(MenuItem {
            label,
            command,
            is_checked: false,
        })
    }

    pub(crate) fn separated(groups: impl IntoIterator<Item = Vec<Self>>) -> Vec<Self> {
        let filled = groups.into_iter().filter(|group| !group.is_empty());
        filled
            .reduce(|mut lines, group| {
                lines.push(Self::Separator);
                lines.extend(group);
                lines
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> MenuLine {
        MenuLine::labelled(MenuLabel::Own(name.into()), MenuCommand::Settings)
    }

    #[test]
    fn separators_stand_only_between_groups_that_have_something() {
        for (groups, expected) in [
            (vec![], vec![]),
            (vec![vec![], vec![item("a")], vec![]], vec![item("a")]),
            (
                vec![vec![item("a"), item("b")], vec![], vec![item("c")]],
                vec![item("a"), item("b"), MenuLine::Separator, item("c")],
            ),
        ] {
            assert_eq!(MenuLine::separated(groups), expected);
        }
    }
}
