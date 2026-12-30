use futures_util::SinkExt as _;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;

use super::replay::Replay;
use super::{Recorded, Reply};

const END_OF_HEAD: &[u8] = b"\r\n\r\n";
const LENGTH: &str = "content-length:";
const PIECE: usize = 4096;

pub(super) struct Asked {
    written: Vec<u8>,
    head: usize,
    stream: UnixStream,
}

impl Asked {
    pub(super) async fn read_from(mut stream: UnixStream) -> Option<Self> {
        let mut written = Vec::new();
        while end_of_head(&written).is_none() {
            read_a_piece(&mut stream, &mut written).await?;
        }
        let head = end_of_head(&written)?;
        let body = length_of_the_body(&written[..head]);
        while written.len() < head + body {
            read_a_piece(&mut stream, &mut written).await?;
        }
        Some(Self {
            written,
            head,
            stream,
        })
    }

    pub(super) fn recorded(&self) -> Recorded {
        let head = String::from_utf8_lossy(&self.written[..self.head]);
        let mut first_line = head.lines().next().unwrap_or_default().split(' ');
        Recorded {
            method: first_line.next().unwrap_or_default().to_string(),
            path: first_line.next().unwrap_or_default().to_string(),
        }
    }

    pub(super) async fn answer(
        self,
        reply: Reply,
    ) {
        match reply {
            Reply::Json(status, body) => self.answer_with(status, &body).await,
            Reply::Stall => std::future::pending().await,
            Reply::WebSocket(frames) => self.stream_frames(frames).await,
        }
    }

    async fn answer_with(
        mut self,
        status: u16,
        body: &str,
    ) {
        let length = body.len();
        let answer = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\n\
             content-length: {length}\r\nconnection: close\r\n\r\n{body}"
        );
        let _ = self.stream.write_all(answer.as_bytes()).await;
        let _ = self.stream.shutdown().await;
    }

    async fn stream_frames(
        self,
        frames: Vec<String>,
    ) {
        let replay = Replay::of(self.written, self.stream);
        let Ok(mut socket) = tokio_tungstenite::accept_async(replay).await else {
            return;
        };
        for frame in frames {
            let _ = socket.send(Message::Text(frame)).await;
        }
        let completed = CloseFrame {
            code: CloseCode::Normal,
            reason: "completed".into(),
        };
        let _ = socket.close(Some(completed)).await;
    }
}

async fn read_a_piece(
    stream: &mut UnixStream,
    written: &mut Vec<u8>,
) -> Option<()> {
    let mut piece = [0; PIECE];
    let read = stream.read(&mut piece).await.ok()?;
    written.extend_from_slice(&piece[..read]);
    (read > 0).then_some(())
}

fn end_of_head(written: &[u8]) -> Option<usize> {
    let mut places = written.windows(END_OF_HEAD.len());
    let at = places.position(|place| place == END_OF_HEAD)?;
    Some(at + END_OF_HEAD.len())
}

fn length_of_the_body(head: &[u8]) -> usize {
    let head = String::from_utf8_lossy(head).to_lowercase();
    let length = head.lines().find_map(|line| line.strip_prefix(LENGTH));
    length
        .and_then(|length| length.trim().parse().ok())
        .unwrap_or_default()
}
