#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum DialogTurn {
    #[default]
    Free,
    Taken,
    Over,
}

impl DialogTurn {
    pub fn is_free(self) -> bool {
        self == Self::Free
    }

    pub fn given_back(self) -> Self {
        match self {
            Self::Free | Self::Taken => Self::Free,
            Self::Over => Self::Over,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_waits_for_no_other_and_none_comes_after_the_end() {
        assert!(DialogTurn::default().is_free());
        assert!(!DialogTurn::Taken.is_free());
        assert!(DialogTurn::Taken.given_back().is_free());
        assert!(!DialogTurn::Over.is_free());
        assert!(!DialogTurn::Over.given_back().is_free());
    }
}
