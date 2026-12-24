use std::time::Instant;

use crate::message::ArrowResponse;

pub(super) struct HeldAnswer {
    pub address: String,
    pub answer: ArrowResponse,
    pub since: Instant,
}
