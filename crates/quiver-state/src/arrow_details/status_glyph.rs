use crate::domain::ArrowState;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusGlyph {
    Busy,
    Downloading,
    DownloadAtRest,
    Running,
    NeedsAttention,
    UpdateAvailable,
    Ready,
    Inactive,
}

impl StatusGlyph {
    pub fn of(state: ArrowState) -> Self {
        match state {
            ArrowState::Installing
            | ArrowState::Updating
            | ArrowState::Stopping
            | ArrowState::Draining
            | ArrowState::Uninstalling => Self::Busy,
            ArrowState::Running => Self::Running,
            ArrowState::Detached => Self::NeedsAttention,
            ArrowState::Outdated => Self::UpdateAvailable,
            ArrowState::Ready => Self::Ready,
            ArrowState::Absent | ArrowState::Removed => Self::Inactive,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_its_glyph() {
        for (state, glyph) in [
            (ArrowState::Absent, StatusGlyph::Inactive),
            (ArrowState::Removed, StatusGlyph::Inactive),
            (ArrowState::Installing, StatusGlyph::Busy),
            (ArrowState::Updating, StatusGlyph::Busy),
            (ArrowState::Stopping, StatusGlyph::Busy),
            (ArrowState::Draining, StatusGlyph::Busy),
            (ArrowState::Uninstalling, StatusGlyph::Busy),
            (ArrowState::Running, StatusGlyph::Running),
            (ArrowState::Detached, StatusGlyph::NeedsAttention),
            (ArrowState::Outdated, StatusGlyph::UpdateAvailable),
            (ArrowState::Ready, StatusGlyph::Ready),
        ] {
            assert_eq!(StatusGlyph::of(state), glyph, "{state:?}");
        }
    }
}
