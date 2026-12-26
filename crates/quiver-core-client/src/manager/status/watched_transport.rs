use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use http::{Request, Response};

use super::latest_hints::LatestHints;
use super::status_keeper::StatusKeeper;
use crate::transport::{StreamResponse, Transport, WsStream};
use crate::types::CoreStatus;
use crate::Result;

pub(super) struct WatchedTransport {
    pub inner: Arc<dyn Transport>,
    pub keeper: Arc<StatusKeeper>,
    pub hints: Arc<LatestHints>,
}

impl WatchedTransport {
    fn compare<T>(
        &self,
        answer: Result<T>,
    ) -> Result<T> {
        let was_ready = self.keeper.status() == CoreStatus::Ready;
        if was_ready != answer.is_ok() {
            self.hints.get().doubt();
        }
        answer
    }
}

#[async_trait]
impl Transport for WatchedTransport {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        self.compare(self.inner.request(req).await)
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse> {
        self.compare(self.inner.request_stream(req, deadline).await)
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream> {
        self.compare(self.inner.open_ws(path).await)
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;

    use super::*;
    use crate::manager::testing::{RecordingEvents, Scripted};

    fn over(
        status: CoreStatus,
        answers: &[bool],
    ) -> WatchedTransport {
        let keeper = StatusKeeper::new(Arc::new(RecordingEvents::default()));
        keeper.say(keeper.next_turn(), status, None);
        WatchedTransport {
            inner: Arc::new(Scripted::answering(answers)),
            keeper: Arc::new(keeper),
            hints: Arc::default(),
        }
    }

    fn has_doubt(watched: &WatchedTransport) -> bool {
        watched.hints.get().come().now_or_never().is_some()
    }

    #[tokio::test]
    async fn only_an_answer_that_says_otherwise_than_the_status_is_a_hint() {
        use CoreStatus::{Disconnected, Ready};
        for (status, is_up, wanted) in [
            (Ready, true, false),
            (Ready, false, true),
            (Disconnected, true, true),
            (Disconnected, false, false),
        ] {
            let watched = over(status, &[is_up]);
            let answer = watched.request(Request::new(Vec::new())).await;
            assert_eq!((answer.is_ok(), has_doubt(&watched)), (is_up, wanted));
        }
    }

    #[tokio::test]
    async fn streams_and_websockets_are_compared_too() {
        let ready = over(CoreStatus::Ready, &[false]);
        let asked = ready.request_stream(Request::new(Vec::new()), Duration::MAX);
        assert!(asked.await.is_err() && has_doubt(&ready));
        assert!(ready.open_ws("/v0/ws").await.is_err() && has_doubt(&ready));
        let lost = over(CoreStatus::Disconnected, &[]);
        assert!(lost.open_ws("/v0/ws").await.is_err() && !has_doubt(&lost));
    }

    #[tokio::test]
    async fn a_transport_from_before_a_switch_still_gives_hints_to_the_watch_of_now() {
        let ready = over(CoreStatus::Ready, &[false]);
        ready.hints.renew();
        assert!(ready.request(Request::new(Vec::new())).await.is_err());
        assert!(has_doubt(&ready));
    }
}
