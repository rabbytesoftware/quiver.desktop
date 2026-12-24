use quiver_state::arrow_details::removal::Removal;
use quiver_state::domain::ArrowDetail;
use tokio::sync::OwnedSemaphorePermit;

use super::AskedFrom;

pub struct RemovalAsked {
    pub detail: ArrowDetail,
    pub kind: Removal,
    pub from: AskedFrom,
    pub turn: OwnedSemaphorePermit,
}
