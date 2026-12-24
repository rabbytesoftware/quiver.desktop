use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::future::{BoxFuture, FutureExt as _, Shared};
use http::{Request, Response};

use super::address::{address_over_https, settled_address};
use super::refused_pages::RefusedPages;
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
    refused: Arc<RefusedPages>,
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
            refused: Arc::default(),
        }
    }

    async fn settled_for(
        &self,
        path: &str,
    ) -> Result<Arc<HttpTransport>> {
        let mut settled = self.settled().await?;
        if !self.may_get_the_token(&settled) {
            settled = self.settled().await?;
        }
        if !settled.is_secure() && self.refused.holds(path) {
            return Err(Error::PageMoved);
        }
        Ok(settled)
    }

    fn settled(&self) -> Attempt {
        let mut attempt = self.attempt.lock().unwrap_or_else(PoisonError::into_inner);
        let usable = attempt.take().filter(|attempt| self.is_usable(attempt));
        attempt
            .insert(usable.unwrap_or_else(|| self.settle()))
            .clone()
    }

    fn is_usable(
        &self,
        attempt: &Attempt,
    ) -> bool {
        match attempt.peek() {
            None => true,
            Some(Ok(settled)) => self.may_get_the_token(settled),
            Some(Err(_)) => false,
        }
    }

    fn may_get_the_token(
        &self,
        settled: &HttpTransport,
    ) -> bool {
        settled.is_secure() || !self.book.https_only().holds(&self.address)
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
        let path = req.uri().path().to_owned();
        let settled = self.settled_for(&path).await?;
        let answer = settled.request(req).await;
        self.look_at(&settled, &path, answer).await
    }

    async fn look_at<T>(
        &self,
        used: &Arc<HttpTransport>,
        path: &str,
        answer: Result<T>,
    ) -> Result<T> {
        let failed = answer.as_ref().err().filter(|_| !used.is_secure());
        match failed {
            None => {}
            Some(Error::PageMoved) => self.follow_the_page(path).await,
            Some(Error::Moved) => self.book.https_only().learn(&self.address),
            Some(_) => self.forget(used),
        }
        answer
    }

    async fn follow_the_page(
        &self,
        path: &str,
    ) {
        let (address, path) = (self.address.clone(), path.to_owned());
        let (book, refused) = (Arc::clone(&self.book), Arc::clone(&self.refused));
        let following = tokio::spawn(async move {
            match address_over_https(&address).await {
                Ok(_) => book.https_only().learn(&address),
                Err(_) => refused.add(&path),
            }
        });
        if let Err(error) = following.await {
            log::error!("[remote] the page that moved wasn't followed: {error}");
        }
    }

    fn forget(
        &self,
        gone: &Arc<HttpTransport>,
    ) {
        let mut attempt = self.attempt.lock().unwrap_or_else(PoisonError::into_inner);
        let settled = attempt.as_ref().and_then(Shared::peek);
        if matches!(settled, Some(Ok(settled)) if Arc::ptr_eq(settled, gone)) {
            *attempt = None;
        }
    }
}

async fn settle(
    address: String,
    token: String,
    book: Arc<dyn AddressBook>,
) -> Result<Arc<HttpTransport>> {
    let settled = settled_address(&address, book.https_only())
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
        let is_redirected = matches!(answer, Err(Error::Moved | Error::PageMoved));
        let Some(again) = again.filter(|_| is_redirected) else {
            return answer;
        };
        let settled = self.settled().await?;
        if !settled.is_secure() {
            return answer;
        }
        settled.request(again).await
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse> {
        let path = req.uri().path().to_owned();
        let settled = self.settled_for(&path).await?;
        let answer = settled.request_stream(req, deadline).await;
        self.look_at(&settled, &path, answer).await
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream> {
        let page = path.split('?').next().unwrap_or(path);
        let settled = self.settled_for(page).await?;
        let answer = settled.open_ws(path).await;
        self.look_at(&settled, page, answer).await
    }
}

#[cfg(test)]
#[path = "settling_transport_tests.rs"]
mod tests;
