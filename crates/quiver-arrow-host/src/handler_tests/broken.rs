use async_trait::async_trait;

use crate::upstream::{ArrowUpstream, WsRelay};
use crate::{ArrowRequest, ArrowResponse, Error, Result};

pub(super) enum Broken {
    MustNotBeAsked,
    Hangs,
    Refuses,
}

#[async_trait]
impl ArrowUpstream for Broken {
    async fn request(
        &self,
        _: ArrowRequest,
    ) -> Result<ArrowResponse> {
        match self {
            Self::MustNotBeAsked => panic!("upstream must not be used"),
            Self::Hangs => std::future::pending().await,
            Self::Refuses => Err(Error::Upstream("refused".into())),
        }
    }
    async fn open_ws(
        &self,
        _: &str,
    ) -> Result<Box<dyn WsRelay>> {
        panic!("upstream must not be used")
    }
}
