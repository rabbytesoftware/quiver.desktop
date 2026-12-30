#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchPhase {
    Idle,
    Local,
    Discovering,
    Settling,
    Settled,
}

impl SearchPhase {
    pub(super) fn after_local(self) -> Self {
        match self {
            Self::Idle | Self::Local => Self::Local,
            Self::Discovering | Self::Settling | Self::Settled => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_library_answer_never_takes_the_phase_back() {
        for (phase, expected) in [
            (SearchPhase::Idle, SearchPhase::Local),
            (SearchPhase::Local, SearchPhase::Local),
            (SearchPhase::Discovering, SearchPhase::Discovering),
            (SearchPhase::Settling, SearchPhase::Settling),
            (SearchPhase::Settled, SearchPhase::Settled),
        ] {
            assert_eq!(phase.after_local(), expected, "{phase:?}");
        }
    }
}
