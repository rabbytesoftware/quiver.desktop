use super::{ActiveRun, LastReturn};
use crate::domain::arrow_state::ArrowState;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuntimeUpdate {
    pub namespace: String,
    pub state: ArrowState,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub beside_run: Option<ActiveRun>,
    pub last_beside_return: Option<LastReturn>,
}
