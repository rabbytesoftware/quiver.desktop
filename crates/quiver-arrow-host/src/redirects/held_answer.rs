use std::time::Instant;

use super::expiry::Expiry;
use crate::message::ArrowResponse;

pub(super) struct HeldAnswer {
    pub address: String,
    pub answer: ArrowResponse,
    pub since: Instant,
    pub _expiry: Expiry,
}
