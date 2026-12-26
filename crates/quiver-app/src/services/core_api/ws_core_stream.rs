use std::time::Duration;

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use quiver_core_client::transport::WsStream;
use quiver_state::core_api::{CloseInfo, CoreStream, StreamEvent};
use tokio::time::{timeout_at, Instant};
use tokio_tungstenite::tungstenite::Message;

const ASK_AFTER_SILENCE: Duration = Duration::from_secs(30);
const LOST_AFTER_SILENCE: Duration = Duration::from_secs(60);

pub(super) struct WsCoreStream {
    socket: Option<WsStream>,
    heard_at: Instant,
    ask_at: Instant,
}

impl WsCoreStream {
    pub(super) fn new(socket: WsStream) -> Self {
        let now = Instant::now();
        Self {
            socket: Some(socket),
            heard_at: now,
            ask_at: now + ASK_AFTER_SILENCE,
        }
    }

    fn lost_at(&self) -> Instant {
        self.heard_at + LOST_AFTER_SILENCE
    }

    fn was_heard(&mut self) {
        self.heard_at = Instant::now();
        self.ask_at = self.heard_at + ASK_AFTER_SILENCE;
    }

    async fn ask_whether_it_is_there(&mut self) {
        let lost_at = self.lost_at();
        let Some(socket) = self.socket.as_mut() else {
            return;
        };
        let asked = timeout_at(lost_at, socket.send(Message::Ping(Vec::new()))).await;
        self.ask_at = Instant::now() + ASK_AFTER_SILENCE;
        let is_lost = Instant::now() >= lost_at || !matches!(asked, Ok(Ok(())));
        if is_lost {
            log::info!("a stream of the core was silent for too long and counts as lost");
            self.socket = None;
        }
    }
}

#[async_trait]
impl CoreStream for WsCoreStream {
    async fn next(&mut self) -> StreamEvent {
        let mut close_info = None;
        let mut wake_at = self.ask_at.min(self.lost_at());
        while let Some(socket) = self.socket.as_mut() {
            let Ok(heard) = timeout_at(wake_at, socket.next()).await else {
                self.ask_whether_it_is_there().await;
                wake_at = self.ask_at.min(self.lost_at());
                continue;
            };
            self.was_heard();
            wake_at = self.ask_at;
            match heard {
                Some(Ok(Message::Text(text))) => return StreamEvent::Message(text),
                Some(Ok(Message::Close(frame))) => {
                    close_info = frame.map(|frame| CloseInfo {
                        code: u16::from(frame.code),
                        reason: frame.reason.to_string(),
                    });
                }
                Some(Ok(_)) => {}
                Some(Err(_)) | None => self.socket = None,
            }
        }
        StreamEvent::Closed(close_info)
    }
}

#[cfg(test)]
mod tests {
    use quiver_core_client::transport::AsyncReadWrite;
    use tokio::io::{duplex, DuplexStream};
    use tokio::time::timeout;
    use tokio_tungstenite::tungstenite::protocol::Role;
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

    use super::*;

    const ROOM: usize = 1024;
    const LESS_THAN_A_PING: usize = 1;
    const LONG: Duration = Duration::from_secs(600);

    async fn connected() -> (WsCoreStream, WebSocketStream<DuplexStream>) {
        connected_with(ROOM).await
    }

    async fn connected_with(room: usize) -> (WsCoreStream, WebSocketStream<DuplexStream>) {
        let (here, there) = duplex(room);
        let here = MaybeTlsStream::Plain(Box::new(here) as Box<dyn AsyncReadWrite>);
        let here = WebSocketStream::from_raw_socket(here, Role::Client, None).await;
        let there = WebSocketStream::from_raw_socket(there, Role::Server, None).await;
        (WsCoreStream::new(here), there)
    }

    #[tokio::test(start_paused = true)]
    async fn a_host_that_vanished_without_a_word_is_lost_after_a_minute() {
        let (mut stream, _there) = connected().await;
        let before = Instant::now();
        assert_eq!(stream.next().await, StreamEvent::Closed(None));
        assert_eq!(before.elapsed(), LOST_AFTER_SILENCE);
    }

    #[tokio::test(start_paused = true)]
    async fn a_host_that_only_answers_is_still_there() {
        let (mut stream, mut there) = connected().await;
        tokio::spawn(async move {
            let answering = async { while there.next().await.is_some() {} };
            timeout(LONG, answering).await.unwrap_err();
            there.send(Message::Text("late".into())).await.unwrap();
            there.next().await
        });
        let before = Instant::now();
        assert_eq!(stream.next().await, StreamEvent::Message("late".into()));
        assert_eq!(before.elapsed(), LONG);
    }

    #[tokio::test(start_paused = true)]
    async fn a_host_that_goes_silent_after_a_word_has_a_minute_from_then() {
        let (mut stream, mut there) = connected().await;
        tokio::time::advance(ASK_AFTER_SILENCE / 2).await;
        there.send(Message::Text("word".into())).await.unwrap();
        assert_eq!(stream.next().await, StreamEvent::Message("word".into()));
        let before = Instant::now();
        assert_eq!(stream.next().await, StreamEvent::Closed(None));
        assert_eq!(before.elapsed(), LOST_AFTER_SILENCE);
    }

    #[tokio::test(start_paused = true)]
    async fn a_host_that_takes_no_more_is_lost_after_a_minute() {
        let (mut stream, _there) = connected_with(LESS_THAN_A_PING).await;
        let before = Instant::now();
        let ended = timeout(LONG, stream.next()).await;
        assert_eq!(ended, Ok(StreamEvent::Closed(None)));
        assert_eq!(before.elapsed(), LOST_AFTER_SILENCE);
    }
}
