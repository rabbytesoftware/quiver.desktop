#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum PointerSeen {
    #[default]
    Beside,
    Over,
    OutOfTheWindow,
}

impl PointerSeen {
    pub(super) fn moved(is_over: bool) -> Self {
        match is_over {
            true => Self::Over,
            false => Self::Beside,
        }
    }

    pub(super) fn when_painted(
        self,
        is_over: bool,
    ) -> Self {
        match self {
            Self::OutOfTheWindow => self,
            Self::Beside | Self::Over => Self::moved(is_over),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pointer_that_left_is_over_nothing_until_it_moves_again() {
        let gone = PointerSeen::OutOfTheWindow;
        assert_eq!(gone.when_painted(true), gone);
        assert_eq!(PointerSeen::moved(true), PointerSeen::Over);
        assert_eq!(PointerSeen::Beside.when_painted(true), PointerSeen::Over);
        assert_eq!(PointerSeen::Over.when_painted(false), PointerSeen::Beside);
    }
}
