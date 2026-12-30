use crate::domain::ArrowState;
use crate::i18n::en::{arrow, design};
use crate::i18n::Key;

pub fn state_label(state: ArrowState) -> Key {
    match state {
        ArrowState::Absent => arrow::STATE_ABSENT,
        ArrowState::Installing => arrow::STATE_INSTALLING,
        ArrowState::Ready => arrow::STATE_READY,
        ArrowState::Outdated => arrow::STATE_OUTDATED,
        ArrowState::Updating => arrow::STATE_UPDATING,
        ArrowState::Running => arrow::STATE_RUNNING,
        ArrowState::Stopping => arrow::STATE_STOPPING,
        ArrowState::Draining => arrow::STATE_DRAINING,
        ArrowState::Detached => design::STATUS_NEEDS_ATTENTION,
        ArrowState::Uninstalling => arrow::STATE_UNINSTALLING,
        ArrowState::Removed => arrow::STATE_REMOVED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Translator;

    #[test]
    fn every_state_has_its_words() {
        for (state, words) in [
            (ArrowState::Absent, "Not installed"),
            (ArrowState::Installing, "Installing…"),
            (ArrowState::Ready, "Ready"),
            (ArrowState::Outdated, "Update available"),
            (ArrowState::Updating, "Updating…"),
            (ArrowState::Running, "Running"),
            (ArrowState::Stopping, "Stopping…"),
            (ArrowState::Draining, "Draining…"),
            (ArrowState::Detached, "Needs attention"),
            (ArrowState::Uninstalling, "Uninstalling…"),
            (ArrowState::Removed, "Removed"),
        ] {
            assert_eq!(Translator::default().t(state_label(state)), words);
        }
    }
}
