use crate::transport::http_status::{BAD_GATEWAY, GATEWAY_TIMEOUT};
use std::fmt;

use crate::hidden::Hidden;

#[derive(Clone)]
pub struct RawResponse {
    pub status: u16,
    pub status_text: String,
    pub unanswered: bool,
    pub body: String,
}

impl fmt::Debug for RawResponse {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            status,
            status_text,
            unanswered,
            body: _,
        } = self;
        f.debug_struct("RawResponse")
            .field("status", status)
            .field("status_text", status_text)
            .field("unanswered", unanswered)
            .field("body", &Hidden)
            .finish()
    }
}

impl RawResponse {
    pub(super) fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub(super) fn may_be_tried_again(&self) -> bool {
        matches!(self.status, BAD_GATEWAY | GATEWAY_TIMEOUT) && self.unanswered
    }
}
