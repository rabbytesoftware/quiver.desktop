use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::future::{BoxFuture, FutureExt as _, Shared};
use http::{Request, Response};

use super::address::settled_address;
use super::AddressBook;
use crate::transport::http::HttpTransport;
use crate::transport::{StreamResponse, Transport, WsStream};
use crate::{Error, Result};

type Attempt = Shared<BoxFuture<'static, Result<Arc<HttpTransport>>>>;

pub(super) struct SettlingTransport {
    address: String,
    token: String,
    book: Arc<dyn AddressBook>,
    attempt: Mutex<Option<Attempt>>,
}

impl SettlingTransport {
    pub fn new(
        address: String,
        token: String,
        book: Arc<dyn AddressBook>,
    ) -> Self {
        Self {
            address: address.trim_end_matches('/').to_owned(),
            token,
            book,
            attempt: Mutex::default(),
        }
    }

    fn settled(&self) -> Attempt {
        let mut known = self.attempt.lock().unwrap_or_else(PoisonError::into_inner);
        let usable = known
            .take()
            .filter(|attempt| !matches!(attempt.peek(), Some(Err(_))));
        let attempt = usable.unwrap_or_else(|| self.settle());
        known.insert(attempt).clone()
    }

    fn settle(&self) -> Attempt {
        let (address, token) = (self.address.clone(), self.token.clone());
        let settling = tokio::spawn(settle(address, token, Arc::clone(&self.book)));
        let settled = async {
            let ended = settling.await;
            ended.unwrap_or_else(|error| Err(Error::Protocol(error.to_string())))
        };
        settled.boxed().shared()
    }

    async fn ask(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        let settled = self.settled().await?;
        self.look_at(&settled, settled.request(req).await)
    }

    fn look_at<T>(
        &self,
        used: &Arc<HttpTransport>,
        answer: Result<T>,
    ) -> Result<T> {
        if answer.is_err() && !used.is_secure() {
            self.forget(used);
        }
        answer
    }

    fn forget(
        &self,
        gone: &Arc<HttpTransport>,
    ) {
        let mut known = self.attempt.lock().unwrap_or_else(PoisonError::into_inner);
        let settled = known.as_ref().and_then(Shared::peek);
        if matches!(settled, Some(Ok(settled)) if Arc::ptr_eq(settled, gone)) {
            *known = None;
        }
    }
}

async fn settle(
    address: String,
    token: String,
    book: Arc<dyn AddressBook>,
) -> Result<Arc<HttpTransport>> {
    let settled = settled_address(&address).await?;
    if settled != address {
        book.moved_to(&settled)?;
    }
    Ok(Arc::new(HttpTransport::new(settled, Some(token))))
}

#[async_trait]
impl Transport for SettlingTransport {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        let again = req.method().is_safe().then(|| req.clone());
        let answer = self.ask(req).await;
        match (&answer, again) {
            (Err(Error::Moved(_)), Some(again)) => self.ask(again).await,
            _ => answer,
        }
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse> {
        let settled = self.settled().await?;
        self.look_at(&settled, settled.request_stream(req, deadline).await)
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream> {
        let settled = self.settled().await?;
        self.look_at(&settled, settled.open_ws(path).await)
    }
}

#[cfg(test)]
#[path = "settling_transport_tests.rs"]
mod tests;
