#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::saved_settings) enum AskedSwitch {
    Sent,
    GoesOn,
    Refused,
}
