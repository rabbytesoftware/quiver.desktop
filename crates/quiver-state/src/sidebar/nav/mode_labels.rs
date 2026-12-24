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
        selected: bool,
    ) -> bool {
        match self {
            Self::None => false,
            Self::Selected => selected,
            Self::All => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wider_sidebar_names_more_tabs() {
        for (width, selected, other) in [
            (294.0, false, false),
            (295.9, false, false),
            (296.0, true, false),
            (435.9, true, false),
            (436.0, true, true),
        ] {
            let labels = ModeLabels::for_width(width);
            assert_eq!(
                (labels.shows(true), labels.shows(false)),
                (selected, other),
                "{width}"
            );
        }
    }
}
