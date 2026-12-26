use super::{LaterClicks, Tried};

pub(super) struct Click {
    pub(super) sends: Tried,
    pub(super) later: LaterClicks,
}
