#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    AtNewest,
    Settling,
    WhereItWasLeft,
}
