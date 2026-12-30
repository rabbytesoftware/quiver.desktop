use super::seen::Seen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    OldRun,
    Asked,
    Running,
    Open,
    Closed,
}

impl Phase {
    pub fn after(
        self,
        seen: Seen,
    ) -> Option<Self> {
        match (self, seen) {
            (_, Seen::Ended) => None,
            (Self::OldRun | Self::Asked, Seen::Stopped) => Some(Self::Asked),
            (Self::Running | Self::Open | Self::Closed, Seen::Stopped) => None,
            (Self::OldRun | Self::Closed, Seen::Running | Seen::Answering) => Some(self),
            (Self::Asked | Self::Running, Seen::Running) => Some(Self::Running),
            (Self::Open, Seen::Running) => Some(Self::Open),
            (Self::Asked | Self::Running | Self::Open, Seen::Answering) => Some(Self::Open),
        }
    }

    pub fn is_starting(self) -> bool {
        matches!(self, Self::OldRun | Self::Asked | Self::Running)
    }
}
