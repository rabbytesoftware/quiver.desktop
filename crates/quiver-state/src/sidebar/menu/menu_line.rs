use super::{MenuCommand, MenuItem, MenuLabel};
use crate::i18n::Key;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuLine {
    Heading(MenuLabel),
    Item(MenuItem),
    Submenu(MenuLabel, Vec<MenuLine>),
    Separator,
}

impl MenuLine {
    pub fn command(&self) -> Option<&MenuCommand> {
        match self {
            Self::Item(item) => Some(&item.command),
            Self::Heading(_) | Self::Submenu(..) | Self::Separator => None,
        }
    }

    pub(super) fn named(
        key: Key,
        command: MenuCommand,
    ) -> Self {
        Self::labelled(MenuLabel::Text(key), command)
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

    pub(super) fn separated(groups: impl IntoIterator<Item = Vec<Self>>) -> Vec<Self> {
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
pub(super) mod fixtures {
    use super::*;
    use crate::i18n::{Locale, Translator};

    pub(in crate::sidebar::menu) fn written(lines: &[MenuLine]) -> String {
        let lines: Vec<String> = lines.iter().map(written_line).collect();
        lines.join("|")
    }

    fn written_line(line: &MenuLine) -> String {
        let translator = Translator::new(Locale::En);
        match line {
            MenuLine::Heading(label) => format!("[{}]", label.read(&translator)),
            MenuLine::Item(item) if item.is_checked => {
                format!("✓{}", item.label.read(&translator))
            }
            MenuLine::Item(item) => item.label.read(&translator),
            MenuLine::Submenu(label, lines) => {
                format!("{}({})", label.read(&translator), written(lines))
            }
            MenuLine::Separator => "-".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::written;
    use super::*;

    #[test]
    fn separators_stand_only_between_groups_that_have_something() {
        let item =
            |name: &str| MenuLine::labelled(MenuLabel::Own(name.into()), MenuCommand::Settings);
        for (groups, expected) in [
            (vec![], ""),
            (vec![vec![], vec![item("a")], vec![]], "a"),
            (
                vec![vec![item("a"), item("b")], vec![], vec![item("c")]],
                "a|b|-|c",
            ),
        ] {
            assert_eq!(written(&MenuLine::separated(groups)), expected);
        }
    }
}
