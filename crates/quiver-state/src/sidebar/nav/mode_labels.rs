use super::Mode;

const SELECTED_FROM: f64 = 296.0;
const ALL_FROM: f64 = 436.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModeLabels {
    None,
    Selected,
    All,
}

impl ModeLabels {
    pub fn for_width(sidebar_width: f64) -> Self {
        if sidebar_width < SELECTED_FROM {
            return Self::None;
        }
        if sidebar_width < ALL_FROM {
            return Self::Selected;
        }
        Self::All
    }

    pub fn shows(
        self,
        mode: Mode,
        lit: Option<Mode>,
    ) -> bool {
        match self {
            Self::None => false,
            Self::Selected => lit == Some(mode),
            Self::All => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wider_sidebar_names_more_tabs() {
        for (width, lit, expected) in [
            (294.0, Some(Mode::Library), vec![]),
            (295.9, Some(Mode::Library), vec![]),
            (296.0, Some(Mode::Library), vec![Mode::Library]),
            (435.9, Some(Mode::Library), vec![Mode::Library]),
            (435.9, None, vec![]),
            (436.0, Some(Mode::Library), Mode::ALL.to_vec()),
            (436.0, None, Mode::ALL.to_vec()),
        ] {
            let labels = ModeLabels::for_width(width);
            let named: Vec<Mode> = Mode::ALL
                .into_iter()
                .filter(|mode| labels.shows(*mode, lit))
                .collect();
            assert_eq!(named, expected, "{width} {lit:?}");
        }
    }
}
