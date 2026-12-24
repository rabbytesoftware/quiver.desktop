use std::sync::Arc;

use futures_util::future::{BoxFuture, Shared};

use crate::transport::http::HttpTransport;
use crate::Result;

pub(super) type Attempt = Shared<BoxFuture<'static, Result<Arc<HttpTransport>>>>;

#[derive(Default)]
pub(super) struct Known {
    pub attempt: Option<Attempt>,
    pub has_moved: bool,
}
