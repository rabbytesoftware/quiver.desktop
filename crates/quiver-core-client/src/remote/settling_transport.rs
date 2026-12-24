use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::future::{BoxFuture, FutureExt as _, Shared};
use http::{Request, Response};

use super::address::{address_over_https, settled_address};
use super::AddressBook;
use crate::transport::http::HttpTransport;
use crate::transport::{StreamResponse, Transport, WsStream};
use crate::{Error, Result};

type Attempt = Shared<BoxFuture<'static, Result<Arc<HttpTransport>>>>;

#[derive(Default)]
struct Known {
    attempt: Option<Attempt>,
    has_moved: bool,
}

pub(super) struct SettlingTransport {
    address: String,
    token: String,
    book: Arc<dyn AddressBook>,
    known: Mutex<Known>,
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
            known: Mutex::default(),
        }
    }

    fn settled(&self) -> Attempt {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let usable = known
            .attempt
            .take()
            .filter(|attempt| !matches!(attempt.peek(), Some(Err(_))));
        let attempt = usable.unwrap_or_else(|| self.settle(&known));
        known.attempt.insert(attempt).clone()
    }

    fn find(
        &self,
        known: &Known,
    ) -> BoxFuture<'static, Result<String>> {
        let address = self.address.clone();
        if known.has_moved {
            return async move { address_over_https(&address).await }.boxed();
        }
        async move { settled_address(&address).await }.boxed()
    }

    fn settle(
        &self,
        known: &Known,
    ) -> Attempt {
        let (address, token) = (self.address.clone(), self.token.clone());
        let finding = self.find(known);
        let settling = tokio::spawn(settle(address, finding, token, Arc::clone(&self.book)));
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
        let failed = answer.as_ref().err().filter(|_| !used.is_secure());
        if let Some(error) = failed {
            self.forget(used, error);
        }
        answer
    }

    fn forget(
        &self,
        gone: &Arc<HttpTransport>,
        error: &Error,
    ) {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.has_moved |= matches!(error, Error::Moved);
        let settled = known.attempt.as_ref().and_then(Shared::peek);
        if matches!(settled, Some(Ok(settled)) if Arc::ptr_eq(settled, gone)) {
            known.attempt = None;
        }
    }
}

async fn settle(
    address: String,
    finding: BoxFuture<'static, Result<String>>,
    token: String,
    book: Arc<dyn AddressBook>,
) -> Result<Arc<HttpTransport>> {
    let settled = finding
        .await
        .inspect_err(|error| log::warn!("[remote] the address isn't settled: {error}"))?;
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
        let is_redirected = matches!(answer, Err(Error::Moved | Error::MayHaveMoved));
        let Some(again) = again.filter(|_| is_redirected) else {
            return answer;
        };
        let settled = self.settled().await?;
        if !settled.is_secure() {
            return answer;
        }
        self.look_at(&settled, settled.request(again).await)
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
