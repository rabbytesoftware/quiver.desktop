use super::AutoRegisterNote;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AutoRegisterRow {
    pub is_on: bool,
    pub can_reset: bool,
    pub note: AutoRegisterNote,
}
