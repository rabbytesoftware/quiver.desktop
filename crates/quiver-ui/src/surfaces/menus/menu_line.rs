use gpui::SharedString;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuLine {
    Heading(SharedString),
    Item(SharedString),
    Off(SharedString),
    Checked(SharedString),
    Submenu(SharedString, Vec<MenuLine>),
    Separator,
}

impl MenuLine {
    pub fn item(label: impl Into<SharedString>) -> Self {
        Self::Item(label.into())
    }

    pub fn choice(
        label: impl Into<SharedString>,
        is_current: bool,
    ) -> Self {
        if is_current {
            return Self::Checked(label.into());
        }
        Self::Item(label.into())
    }

    pub fn read_down(lines: &[Self]) -> Vec<&Self> {
        lines.iter().flat_map(Self::with_its_own).collect()
    }

    fn with_its_own(&self) -> Vec<&Self> {
        match self {
            Self::Submenu(_, inside) => {
                let mut lines = vec![self];
                lines.extend(Self::read_down(inside));
                lines
            }
            Self::Heading(_)
            | Self::Item(_)
            | Self::Off(_)
            | Self::Checked(_)
            | Self::Separator => vec![self],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_submenu_is_read_before_its_own_lines_and_those_before_what_follows() {
        let inside = vec![MenuLine::item("b"), MenuLine::Separator];
        let submenu = MenuLine::Submenu("a".into(), inside.clone());
        let lines = [submenu.clone(), MenuLine::item("c")];
        assert_eq!(
            MenuLine::read_down(&lines),
            [&submenu, &inside[0], &inside[1], &lines[1]]
        );
    }
}
