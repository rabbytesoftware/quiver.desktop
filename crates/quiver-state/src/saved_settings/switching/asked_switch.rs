#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::saved_settings) enum AskedSwitch {
    Sent,
    GoesOn,
    Refused,
}

impl AskedSwitch {
    pub fn may_replace(self) -> bool {
        self != Self::Refused
    }
}
