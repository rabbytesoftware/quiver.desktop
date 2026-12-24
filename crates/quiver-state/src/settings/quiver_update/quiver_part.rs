use crate::domain::{LOCAL_CONNECTION_ID, QUIVER_CORE_NAMESPACE, QUIVER_DESKTOP_NAMESPACE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuiverPart {
    Desktop,
    Core,
}

impl QuiverPart {
    pub const ALL: [Self; 2] = [Self::Desktop, Self::Core];

    pub fn namespace(self) -> &'static str {
        match self {
            Self::Desktop => QUIVER_DESKTOP_NAMESPACE,
            Self::Core => QUIVER_CORE_NAMESPACE,
        }
    }

    pub fn is_updated_by(
        self,
        host: &str,
    ) -> bool {
        match self {
            Self::Desktop => host == LOCAL_CONNECTION_ID,
            Self::Core => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_core_of_this_computer_updates_this_window() {
        let updated = |host| QuiverPart::ALL.map(|part| part.is_updated_by(host));
        assert_eq!(updated(LOCAL_CONNECTION_ID), [true, true]);
        assert_eq!(updated("lab"), [false, true]);
    }
}
