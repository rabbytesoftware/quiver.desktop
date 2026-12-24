use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArrowState {
    #[default]
    Absent,
    Installing,
    Updating,
    Ready,
    Running,
    Stopping,
    Draining,
    Detached,
    Uninstalling,
    Removed,
    Outdated,
}

impl ArrowState {
    pub fn is_busy(self) -> bool {
        matches!(
            self,
            Self::Installing
                | Self::Updating
                | Self::Stopping
                | Self::Draining
                | Self::Uninstalling
        )
    }

    pub fn is_installed(self) -> bool {
        !matches!(self, Self::Absent | Self::Installing | Self::Removed)
    }

    pub fn is_nowhere(self) -> bool {
        matches!(self, Self::Absent | Self::Removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arrow_is_installed_from_the_end_of_its_install_until_it_is_removed() {
        for (state, is_installed, is_busy) in [
            (ArrowState::Absent, false, false),
            (ArrowState::Installing, false, true),
            (ArrowState::Ready, true, false),
            (ArrowState::Outdated, true, false),
            (ArrowState::Updating, true, true),
            (ArrowState::Running, true, false),
            (ArrowState::Stopping, true, true),
            (ArrowState::Draining, true, true),
            (ArrowState::Detached, true, false),
            (ArrowState::Uninstalling, true, true),
            (ArrowState::Removed, false, false),
        ] {
            let said = (state.is_installed(), state.is_busy());
            assert_eq!(said, (is_installed, is_busy), "{state:?}");
        }
    }
}
