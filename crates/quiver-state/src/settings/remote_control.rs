use crate::domain::LOCAL_CONNECTION_ID;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteControl {
    #[default]
    Off,
    On,
}

impl RemoteControl {
    pub fn from_stored(value: Option<bool>) -> Self {
        match value {
            Some(true) => Self::On,
            _ => Self::Off,
        }
    }

    pub fn is_on(self) -> bool {
        self == Self::On
    }

    pub fn host_in_use(
        self,
        active_id: &str,
    ) -> &str {
        match self {
            Self::On => active_id,
            Self::Off => LOCAL_CONNECTION_ID,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_off_until_it_was_turned_on() {
        for (stored, expected) in [
            (None, RemoteControl::Off),
            (Some(false), RemoteControl::Off),
            (Some(true), RemoteControl::On),
        ] {
            assert_eq!(RemoteControl::from_stored(stored), expected, "{stored:?}");
        }
    }

    #[test]
    fn while_it_is_off_quiver_uses_this_computer() {
        assert_eq!(RemoteControl::On.host_in_use("lab"), "lab");
        assert_eq!(RemoteControl::Off.host_in_use("lab"), "local");
    }
}
