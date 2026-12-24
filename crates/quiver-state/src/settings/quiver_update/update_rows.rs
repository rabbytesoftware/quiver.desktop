use super::{UpdateNote, UpdateStep};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateRows {
    pub installed: Option<String>,
    pub available: Option<String>,
    pub note: UpdateNote,
    pub retry: Option<UpdateStep>,
    pub can_check: bool,
    pub can_update: bool,
}
